use axum::extract::State;
use axum::Json;
use serde_json::json;

use crate::auth::AuthUser;
use crate::error::AppResult;
use crate::models::{Notification, NotificationReadRequest, UpdateMeRequest, User};
use crate::state::AppState;

pub async fn list_notifications(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let notifications = sqlx::query_as::<_, Notification>(
        "SELECT id, kind, title, body, link, is_read, created_at FROM notifications WHERE user_id = ? ORDER BY created_at DESC LIMIT 100",
    )
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await?;
    let unread: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM notifications WHERE user_id = ? AND is_read = 0")
            .bind(&user.id)
            .fetch_one(&state.pool)
            .await
            .unwrap_or(0);
    Ok(Json(
        json!({ "notifications": notifications, "unread": unread }),
    ))
}

pub async fn mark_read(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<NotificationReadRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if body.all.unwrap_or(false) {
        sqlx::query("UPDATE notifications SET is_read = 1 WHERE user_id = ?")
            .bind(&user.id)
            .execute(&state.pool)
            .await?;
    } else if let Some(id) = body.id {
        sqlx::query("UPDATE notifications SET is_read = 1 WHERE id = ? AND user_id = ?")
            .bind(id)
            .bind(&user.id)
            .execute(&state.pool)
            .await?;
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn update_settings(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<UpdateMeRequest>,
) -> AppResult<Json<serde_json::Value>> {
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
