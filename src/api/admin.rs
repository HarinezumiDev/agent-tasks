use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::Serialize;
use serde_json::json;

use crate::api::agents::{create_agent_for, public_base_url, AGENT_SELECT};
use crate::auth::{check_password, hash_password, AdminUser};
use crate::db::{get_setting, set_setting};
use crate::error::{AppError, AppResult};
use crate::models::{
    Activity, AdminCreateAgentRequest, AdminSettingsRequest, Agent, AgentRow, CreateUserRequest,
    UpdateUserRequest, User,
};
use crate::state::AppState;
use crate::util::{now_iso, short_id};

#[derive(Debug, Serialize, sqlx::FromRow)]
struct AdminUserRow {
    id: String,
    username: String,
    display_name: String,
    role: String,
    is_active: bool,
    created_at: String,
    project_count: i64,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
struct AdminProjectRow {
    id: String,
    name: String,
    description: String,
    owner_name: String,
    created_at: String,
    member_count: i64,
    task_count: i64,
    open_questions: i64,
}

pub async fn overview(
    State(state): State<AppState>,
    AdminUser(_admin): AdminUser,
) -> AppResult<Json<serde_json::Value>> {
    let users_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&state.pool)
        .await?;
    let active_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE is_active = 1")
        .fetch_one(&state.pool)
        .await?;
    let projects_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM projects")
        .fetch_one(&state.pool)
        .await?;
    let tasks_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tasks")
        .fetch_one(&state.pool)
        .await?;
    let blocked_tasks: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM tasks t JOIN lists l ON l.id = t.list_id WHERE l.kind = 'blocked'",
    )
    .fetch_one(&state.pool)
    .await?;
    let done_tasks: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM tasks t JOIN lists l ON l.id = t.list_id WHERE l.kind = 'done'",
    )
    .fetch_one(&state.pool)
    .await?;
    let open_questions: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM questions WHERE status = 'open'")
            .fetch_one(&state.pool)
            .await?;
    let agents_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM agents WHERE revoked = 0")
        .fetch_one(&state.pool)
        .await?;

    let users = sqlx::query_as::<_, AdminUserRow>(
        r#"SELECT u.id, u.username, u.display_name, u.role, u.is_active, u.created_at,
                  (SELECT COUNT(*) FROM projects p WHERE p.owner_id = u.id)
                  + (SELECT COUNT(*) FROM project_members pm WHERE pm.user_id = u.id) AS project_count
           FROM users u ORDER BY u.created_at"#,
    )
    .fetch_all(&state.pool)
    .await?;

    let projects = sqlx::query_as::<_, AdminProjectRow>(
        r#"SELECT p.id, p.name, p.description, u.display_name AS owner_name, p.created_at,
                  (SELECT COUNT(*) FROM project_members m WHERE m.project_id = p.id) + 1 AS member_count,
                  (SELECT COUNT(*) FROM tasks t WHERE t.project_id = p.id) AS task_count,
                  (SELECT COUNT(*) FROM questions q WHERE q.project_id = p.id AND q.status = 'open') AS open_questions
           FROM projects p JOIN users u ON u.id = p.owner_id
           ORDER BY p.updated_at DESC"#,
    )
    .fetch_all(&state.pool)
    .await?;

    let agent_rows =
        sqlx::query_as::<_, AgentRow>(&format!("{AGENT_SELECT} ORDER BY a.created_at DESC"))
            .fetch_all(&state.pool)
            .await?;
    let agents: Vec<Agent> = agent_rows.into_iter().map(Agent::from).collect();

    let activities = sqlx::query_as::<_, Activity>(
        "SELECT id, project_id, task_id, actor_type, actor_id, actor_name, action, detail, created_at
         FROM activities ORDER BY created_at DESC LIMIT 50",
    )
    .fetch_all(&state.pool)
    .await?;

    let instance_name = get_setting(&state.pool, "instance_name")
        .await
        .unwrap_or_else(|| "Agent Tasks".to_string());
    let allow_agent_task_creation = get_setting(&state.pool, "allow_agent_task_creation")
        .await
        .as_deref()
        != Some("false");

    Ok(Json(json!({
        "stats": {
            "users": users_count,
            "active_users": active_users,
            "projects": projects_count,
            "tasks": tasks_count,
            "blocked_tasks": blocked_tasks,
            "done_tasks": done_tasks,
            "open_questions": open_questions,
            "agents": agents_count,
        },
        "users": users,
        "projects": projects,
        "agents": agents,
        "activities": activities,
        "settings": {
            "instance_name": instance_name,
            "allow_agent_task_creation": allow_agent_task_creation,
        },
    })))
}

pub async fn create_user(
    State(state): State<AppState>,
    AdminUser(_admin): AdminUser,
    Json(body): Json<CreateUserRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let username = body.username.trim();
    if username.len() < 2 || username.chars().any(|c| c.is_whitespace()) {
        return Err(AppError::bad_request(
            "Username must be at least 2 characters and contain no spaces",
        ));
    }
    let display_name = body.display_name.trim();
    if display_name.is_empty() {
        return Err(AppError::bad_request("Display name is required"));
    }
    check_password(&body.password)?;
    let role = body.role.as_deref().unwrap_or("user");
    if !["user", "admin"].contains(&role) {
        return Err(AppError::bad_request("Invalid role"));
    }

    let existing: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE lower(username) = lower(?)")
            .bind(username)
            .fetch_one(&state.pool)
            .await?;
    if existing > 0 {
        return Err(AppError::conflict("That username is already taken"));
    }

    let id = short_id("usr");
    sqlx::query(
        "INSERT INTO users(id, username, display_name, password_hash, role, is_active, created_at)
         VALUES(?, ?, ?, ?, ?, 1, ?)",
    )
    .bind(&id)
    .bind(username)
    .bind(display_name)
    .bind(hash_password(&body.password)?)
    .bind(role)
    .bind(now_iso())
    .execute(&state.pool)
    .await?;

    Ok(Json(json!({ "id": id })))
}

pub async fn update_user(
    State(state): State<AppState>,
    AdminUser(admin): AdminUser,
    Path(id): Path<String>,
    Json(body): Json<UpdateUserRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let target = sqlx::query_as::<_, User>(
        "SELECT id, username, display_name, role, is_active, notify_task_updates, notify_questions, notify_browser, created_at FROM users WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("User not found"))?;

    let next_role = body.role.as_deref().unwrap_or(&target.role);
    if !["user", "admin"].contains(&next_role) {
        return Err(AppError::bad_request("Invalid role"));
    }
    let next_active = body.is_active.unwrap_or(target.is_active);

    if target.id == admin.id && (next_role != "admin" || !next_active) {
        return Err(AppError::bad_request(
            "You cannot deactivate or demote yourself",
        ));
    }

    if target.role == "admin" && (next_role != "admin" || !next_active) {
        let admins: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM users WHERE role = 'admin' AND is_active = 1 AND id <> ?",
        )
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;
        if admins == 0 {
            return Err(AppError::conflict(
                "At least one active administrator is required",
            ));
        }
    }

    if let Some(name) = &body.display_name {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::bad_request("Display name cannot be empty"));
        }
        sqlx::query("UPDATE users SET display_name = ? WHERE id = ?")
            .bind(name)
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(password) = &body.password {
        if !password.is_empty() {
            check_password(password)?;
            sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
                .bind(hash_password(password)?)
                .bind(&id)
                .execute(&state.pool)
                .await?;
            sqlx::query("DELETE FROM sessions WHERE user_id = ?")
                .bind(&id)
                .execute(&state.pool)
                .await?;
        }
    }
    sqlx::query("UPDATE users SET role = ?, is_active = ? WHERE id = ?")
        .bind(next_role)
        .bind(next_active)
        .bind(&id)
        .execute(&state.pool)
        .await?;

    if !next_active {
        sqlx::query("DELETE FROM sessions WHERE user_id = ?")
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }

    Ok(Json(json!({ "ok": true })))
}

pub async fn update_settings(
    State(state): State<AppState>,
    AdminUser(_admin): AdminUser,
    Json(body): Json<AdminSettingsRequest>,
) -> AppResult<Json<serde_json::Value>> {
    if let Some(name) = &body.instance_name {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::bad_request("Instance name cannot be empty"));
        }
        set_setting(&state.pool, "instance_name", name).await?;
    }
    if let Some(value) = body.allow_agent_task_creation {
        set_setting(
            &state.pool,
            "allow_agent_task_creation",
            if value { "true" } else { "false" },
        )
        .await?;
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn create_agent(
    State(state): State<AppState>,
    AdminUser(_admin): AdminUser,
    headers: HeaderMap,
    Json(body): Json<AdminCreateAgentRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("Agent name is required"));
    }
    let project: Option<String> = sqlx::query_scalar("SELECT id FROM projects WHERE id = ?")
        .bind(&body.project_id)
        .fetch_optional(&state.pool)
        .await?;
    if project.is_none() {
        return Err(AppError::not_found("Project not found"));
    }
    let owner: Option<String> =
        sqlx::query_scalar("SELECT id FROM users WHERE id = ? AND is_active = 1")
            .bind(&body.owner_id)
            .fetch_optional(&state.pool)
            .await?;
    if owner.is_none() {
        return Err(AppError::not_found("Owner user not found"));
    }

    let (agent, token, plugin) = create_agent_for(
        &state.pool,
        &body.project_id,
        &body.owner_id,
        name,
        body.permissions.unwrap_or_default(),
        &public_base_url(&headers),
    )
    .await?;

    Ok(Json(json!({
        "agent": agent,
        "token": token,
        "plugin": plugin.source,
        "plugin_server": plugin.server,
        "plugin_command": plugin.command,
        "plugin_install_path": plugin.install_path,
    })))
}
