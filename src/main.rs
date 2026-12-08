mod api;
mod auth;
mod db;
mod error;
mod mcp;
mod models;
mod notify;
mod plugin;
mod state;
mod util;

use axum::extract::Request;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use rust_embed::RustEmbed;
use sha2::Digest;
use sqlx::SqlitePool;
use tower_http::compression::CompressionLayer;
use tower_http::trace::TraceLayer;

use crate::auth::hash_password;
use crate::state::AppState;
use crate::util::now_iso;

#[derive(RustEmbed)]
#[folder = "assets/"]
struct Assets;

async fn static_handler(request: Request) -> Response {
    let uri = request.uri();
    let headers = request.headers();

    // Force HTTPS: Cloudflare tells us the original scheme via X-Forwarded-Proto.
    let scheme = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if scheme == "http" {
        let host = headers
            .get("host")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("tasks.h-net.work");
        let path = uri.path_and_query().map(|p| p.as_str()).unwrap_or("/");
        let location = format!("https://{}{}", host, path);
        return Response::builder()
            .status(StatusCode::MOVED_PERMANENTLY)
            .header(header::LOCATION, location)
            .body(axum::body::Body::empty())
            .unwrap();
    }

    let path = uri.path().trim_start_matches('/');
    let path = if path.is_empty() { "index.html" } else { path };

    if path == "index.html" {
        return index_response_with_scheme(scheme);
    }

    if let Some(asset) = Assets::get(path) {
        let mime = mime_guess::from_path(path).first_or_octet_stream();
        let mut response = (
            [
                (header::CONTENT_TYPE, mime.as_ref()),
                (header::CACHE_CONTROL, "public, max-age=3600"),
            ],
            asset.data,
        )
            .into_response();
        if scheme == "https" {
            response.headers_mut().insert(
                header::STRICT_TRANSPORT_SECURITY,
                header::HeaderValue::from_static("max-age=31536000; includeSubDomains"),
            );
        }
        return response;
    }

    // Client-side routes (hash routing) and unknown non-asset paths get the app.
    if !path.contains('.') {
        return index_response_with_scheme(scheme);
    }

    (StatusCode::NOT_FOUND, "Not found").into_response()
}

fn index_response_with_scheme(scheme: &str) -> Response {
    let Some(index) = Assets::get("index.html") else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };

    // Content-hash query strings keep CDN and browser caches fresh after a deploy.
    let mut html = String::from_utf8_lossy(&index.data).into_owned();
    for name in ["app.js", "styles.css"] {
        if let Some(asset) = Assets::get(name) {
            let digest = sha2::Sha256::digest(&asset.data);
            let version = hex::encode(&digest[..6]);
            html = html.replace(&format!("/{name}"), &format!("/{name}?v={version}"));
        }
    }

    let mut response = (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        html,
    )
        .into_response();
    if scheme == "https" {
        response.headers_mut().insert(
            header::STRICT_TRANSPORT_SECURITY,
            header::HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }
    response
}

async fn health() -> &'static str {
    "ok"
}

async fn seed_admin(pool: &SqlitePool) -> anyhow::Result<()> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    if count > 0 {
        return Ok(());
    }

    let username = std::env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string());
    let password = std::env::var("ADMIN_PASSWORD").unwrap_or_else(|_| "admin".to_string());
    if password == "admin" {
        tracing::warn!(
            "Created the initial administrator with the default password 'admin'. Change it in Settings immediately."
        );
    }
    sqlx::query(
        "INSERT INTO users(id, username, display_name, password_hash, role, is_active, created_at)
         VALUES(?, ?, 'Administrator', ?, 'admin', 1, ?)",
    )
    .bind(crate::util::short_id("usr"))
    .bind(&username)
    .bind(hash_password(&password).map_err(|e| anyhow::anyhow!(e.message))?)
    .bind(now_iso())
    .execute(pool)
    .await?;

    tracing::info!(%username, "created initial administrator account");
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=warn".into()),
        )
        .init();

    std::fs::create_dir_all("storage").ok();

    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://storage/agent-tasks.db".into());
    let pool = db::connect(&database_url).await?;
    seed_admin(&pool).await?;

    if db::get_setting(&pool, "instance_name").await.is_none() {
        db::set_setting(&pool, "instance_name", "Agent Tasks").await?;
    }
    if db::get_setting(&pool, "allow_agent_task_creation")
        .await
        .is_none()
    {
        db::set_setting(&pool, "allow_agent_task_creation", "true").await?;
    }

    let secure_cookies = std::env::var("COOKIE_SECURE")
        .map(|v| v == "true" || v == "1")
        .unwrap_or(false);
    let state = AppState::new(pool, secure_cookies);

    let app = Router::new()
        .nest("/api", api::router())
        .route("/mcp", post(mcp::handle).get(mcp::handle_get))
        .route("/health", get(health))
        .fallback(static_handler)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let bind = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:3000".into());
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    tracing::info!("Agent Tasks listening on http://{bind}");
    axum::serve(listener, app).await?;
    Ok(())
}
