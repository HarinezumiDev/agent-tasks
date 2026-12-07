use axum::extract::State;
use axum::response::IntoResponse;
use axum::Json;
use axum_extra::extract::cookie::{Cookie, CookieJar};
use serde_json::json;

use crate::auth::{
    authenticate, check_password, cookie_for_session, create_session, delete_session,
    hash_password, AuthUser, SESSION_COOKIE,
};
use crate::db::get_setting;
use crate::error::{AppError, AppResult};
use crate::models::{LoginRequest, UpdateMeRequest, User};
use crate::state::AppState;

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(body): Json<LoginRequest>,
) -> AppResult<impl IntoResponse> {
    let user = authenticate(&state.pool, &body.username, &body.password).await?;
    let token = create_session(&state.pool, &user.id).await?;
    let cookie = cookie_for_session(&token, state.secure_cookies);

    Ok((jar.add(cookie), Json(json!({ "user": user }))))
}

pub async fn logout(State(state): State<AppState>, jar: CookieJar) -> AppResult<impl IntoResponse> {
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        delete_session(&state.pool, cookie.value()).await?;
    }
    let removal = Cookie::build((SESSION_COOKIE, ""))
        .path("/")
        .http_only(true)
        .build();
    Ok((jar.remove(removal), Json(json!({ "ok": true }))))
}

pub async fn me(AuthUser(user): AuthUser) -> Json<serde_json::Value> {
    Json(json!({ "user": user }))
}

pub async fn update_me(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<UpdateMeRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if let Some(name) = &body.display_name {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::bad_request("Display name cannot be empty"));
        }
        sqlx::query("UPDATE users SET display_name = ? WHERE id = ?")
            .bind(name)
            .bind(&user.id)
            .execute(&state.pool)
            .await?;
    }

    if let Some(password) = &body.password {
        if !password.is_empty() {
            check_password(password)?;
            let hash = hash_password(password)?;
            sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
                .bind(hash)
                .bind(&user.id)
                .execute(&state.pool)
                .await?;
        }
    }

    if let Some(value) = body.notify_task_updates {
        sqlx::query("UPDATE users SET notify_task_updates = ? WHERE id = ?")
            .bind(value)
            .bind(&user.id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(value) = body.notify_questions {
        sqlx::query("UPDATE users SET notify_questions = ? WHERE id = ?")
            .bind(value)
            .bind(&user.id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(value) = body.notify_browser {
        sqlx::query("UPDATE users SET notify_browser = ? WHERE id = ?")
            .bind(value)
            .bind(&user.id)
            .execute(&state.pool)
            .await?;
    }

    let updated = sqlx::query_as::<_, User>(
        "SELECT id, username, display_name, role, is_active, notify_task_updates, notify_questions, notify_browser, created_at FROM users WHERE id = ?",
    )
    .bind(&user.id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({ "user": updated })))
}

pub async fn bootstrap(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let projects = crate::api::projects::summaries_for(&state.pool, &user).await?;

    let unread: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM notifications WHERE user_id = ? AND is_read = 0")
            .bind(&user.id)
            .fetch_one(&state.pool)
            .await
            .unwrap_or(0);

    let open_questions: i64 = sqlx::query_scalar(
        r#"SELECT COUNT(*) FROM questions q JOIN projects p ON p.id = q.project_id
           WHERE q.status = 'open' AND (
             ? = 'admin' OR p.owner_id = ?
             OR EXISTS(SELECT 1 FROM project_members pm WHERE pm.project_id = p.id AND pm.user_id = ?)
           )"#,
    )
    .bind(&user.role)
    .bind(&user.id)
    .bind(&user.id)
    .fetch_one(&state.pool)
    .await
    .unwrap_or(0);

    let instance_name = get_setting(&state.pool, "instance_name")
        .await
        .unwrap_or_else(|| "Agent Tasks".to_string());
    let allow_agent_task_creation = get_setting(&state.pool, "allow_agent_task_creation")
        .await
        .as_deref()
        != Some("false");

    Ok(Json(json!({
        "user": user,
        "projects": projects,
        "unread_notifications": unread,
        "open_questions": open_questions,
        "instance_name": instance_name,
        "allow_agent_task_creation": allow_agent_task_creation,
        "is_admin": user.role == "admin",
    })))
}
