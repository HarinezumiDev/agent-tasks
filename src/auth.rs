use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::cookie::CookieJar;
use chrono::{Duration, Utc};
use sqlx::SqlitePool;

use crate::error::{AppError, AppResult};
use crate::models::User;
use crate::state::AppState;

pub const SESSION_COOKIE: &str = "at_session";

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserWithPassword {
    pub id: String,
    pub password_hash: String,
    pub is_active: bool,
}

pub fn hash_password(password: &str) -> AppResult<String> {
    use argon2::password_hash::{rand_core::OsRng, SaltString};
    use argon2::{Argon2, PasswordHasher};

    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|_| AppError::internal("Failed to hash password"))
}

pub fn verify_password(hash: &str, password: &str) -> bool {
    use argon2::password_hash::PasswordHash;
    use argon2::{Argon2, PasswordVerifier};

    PasswordHash::new(hash)
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

pub fn random_token() -> String {
    use rand::RngCore;
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

pub fn token_hash(token: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn token_prefix(token: &str) -> String {
    let visible: String = token.chars().take(10).collect();
    format!("{visible}...")
}

pub async fn authenticate(pool: &SqlitePool, username: &str, password: &str) -> AppResult<User> {
    let row = sqlx::query_as::<_, UserWithPassword>(
        "SELECT id, password_hash, is_active FROM users WHERE lower(username) = lower(?)",
    )
    .bind(username.trim())
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::unauthorized("Invalid username or password"))?;

    if !row.is_active {
        return Err(AppError::forbidden("This account is disabled"));
    }
    if !verify_password(&row.password_hash, password) {
        return Err(AppError::unauthorized("Invalid username or password"));
    }

    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, display_name, role, is_active, notify_task_updates, notify_questions, notify_browser, created_at FROM users WHERE id = ?",
    )
    .bind(&row.id)
    .fetch_one(pool)
    .await?;

    Ok(user)
}

pub async fn create_session(pool: &SqlitePool, user_id: &str) -> AppResult<String> {
    let token = random_token();
    let now = Utc::now();
    let expires = now + Duration::days(30);

    sqlx::query("DELETE FROM sessions WHERE expires_at < ?")
        .bind(now.to_rfc3339())
        .execute(pool)
        .await?;

    sqlx::query("INSERT INTO sessions(token, user_id, created_at, expires_at) VALUES(?, ?, ?, ?)")
        .bind(&token)
        .bind(user_id)
        .bind(now.to_rfc3339())
        .bind(expires.to_rfc3339())
        .execute(pool)
        .await?;

    Ok(token)
}

pub async fn delete_session(pool: &SqlitePool, token: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM sessions WHERE token = ?")
        .bind(token)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn session_user(pool: &SqlitePool, token: &str) -> Option<User> {
    let now = Utc::now().to_rfc3339();
    sqlx::query_as::<_, User>(
        r#"SELECT u.id, u.username, u.display_name, u.role, u.is_active,
                  u.notify_task_updates, u.notify_questions, u.notify_browser, u.created_at
           FROM sessions s JOIN users u ON u.id = s.user_id
           WHERE s.token = ? AND s.expires_at > ? AND u.is_active = 1"#,
    )
    .bind(token)
    .bind(now)
    .fetch_optional(pool)
    .await
    .ok()
    .flatten()
}

#[derive(Debug, Clone)]
pub struct AuthUser(pub User);

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let jar = CookieJar::from_headers(&parts.headers);
        let token = jar
            .get(SESSION_COOKIE)
            .map(|c| c.value().to_string())
            .ok_or_else(|| AppError::unauthorized("Not signed in"))?;

        let user = session_user(&state.pool, &token)
            .await
            .ok_or_else(|| AppError::unauthorized("Session expired"))?;

        Ok(AuthUser(user))
    }
}

#[derive(Debug, Clone)]
pub struct AdminUser(pub User);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let AuthUser(user) = AuthUser::from_request_parts(parts, state).await?;
        if user.role != "admin" {
            return Err(AppError::forbidden("Administrator access required"));
        }
        Ok(AdminUser(user))
    }
}

/// Returns the user's role in the project: "owner", "member", or "admin" (site admin).
/// `None` when the user has no access.
pub async fn project_role(
    pool: &SqlitePool,
    project_id: &str,
    user: &User,
) -> AppResult<Option<String>> {
    if user.role == "admin" {
        let owner: Option<String> =
            sqlx::query_scalar("SELECT owner_id FROM projects WHERE id = ?")
                .bind(project_id)
                .fetch_optional(pool)
                .await?;
        return Ok(owner.map(|_| "admin".to_string()));
    }

    let owner: Option<String> = sqlx::query_scalar("SELECT owner_id FROM projects WHERE id = ?")
        .bind(project_id)
        .fetch_optional(pool)
        .await?;

    if owner.as_deref() == Some(user.id.as_str()) {
        return Ok(Some("owner".to_string()));
    }

    let member: Option<String> =
        sqlx::query_scalar("SELECT role FROM project_members WHERE project_id = ? AND user_id = ?")
            .bind(project_id)
            .bind(&user.id)
            .fetch_optional(pool)
            .await?;

    Ok(member)
}

pub async fn require_project_access(
    pool: &SqlitePool,
    project_id: &str,
    user: &User,
) -> AppResult<String> {
    project_role(pool, project_id, user)
        .await?
        .ok_or_else(|| AppError::not_found("Project not found"))
}

pub async fn require_project_manage(
    pool: &SqlitePool,
    project_id: &str,
    user: &User,
) -> AppResult<String> {
    let role = require_project_access(pool, project_id, user).await?;
    if role == "member" {
        return Err(AppError::forbidden(
            "Only project owners and admins can do that",
        ));
    }
    Ok(role)
}

pub fn cookie_for_session(
    token: &str,
    secure: bool,
) -> axum_extra::extract::cookie::Cookie<'static> {
    use axum_extra::extract::cookie::{Cookie, SameSite};
    let mut cookie = Cookie::build((SESSION_COOKIE, token.to_owned()))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .max_age(time::Duration::days(30))
        .build();
    cookie.set_secure(secure);
    cookie
}

pub fn check_password(password: &str) -> AppResult<()> {
    if password.len() < 8 {
        return Err(AppError::bad_request(
            "Password must be at least 8 characters",
        ));
    }
    Ok(())
}
