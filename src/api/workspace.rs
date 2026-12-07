use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use crate::api::agents::public_base_url;
use crate::auth::{random_token, token_hash, token_prefix, AuthUser};
use crate::error::{AppError, AppResult};
use crate::models::{AgentPermissions, WorkspaceAgent, WorkspaceAgentRow};
use crate::plugin::render_workspace_plugin;
use crate::state::AppState;
use crate::util::{now_iso, short_id};

const WORKSPACE_SELECT: &str = r#"SELECT id, user_id, name, token_prefix, permissions,
       created_at, last_used_at, revoked
FROM workspace_agents"#;

#[derive(Debug, Deserialize)]
pub struct CreateWorkspaceAgentRequest {
    pub name: String,
    pub permissions: Option<AgentPermissions>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateWorkspaceAgentRequest {
    pub name: Option<String>,
    pub permissions: Option<AgentPermissions>,
}

pub async fn list_workspace_agents(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let rows = sqlx::query_as::<_, WorkspaceAgentRow>(&format!(
        "{WORKSPACE_SELECT} WHERE user_id = ? ORDER BY created_at DESC"
    ))
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await?;
    let agents: Vec<WorkspaceAgent> = rows.into_iter().map(WorkspaceAgent::from).collect();
    Ok(Json(json!({ "agents": agents })))
}

pub async fn create_workspace_agent(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    headers: HeaderMap,
    Json(body): Json<CreateWorkspaceAgentRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("Token name is required"));
    }

    let token = random_token();
    let id = short_id("wka");
    let permissions = body.permissions.unwrap_or_default();

    sqlx::query(
        "INSERT INTO workspace_agents(id, user_id, name, token_hash, token_prefix, permissions, created_at)
         VALUES(?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&user.id)
    .bind(name)
    .bind(token_hash(&token))
    .bind(token_prefix(&token))
    .bind(serde_json::to_string(&permissions).unwrap_or_else(|_| "{}".into()))
    .bind(now_iso())
    .execute(&state.pool)
    .await?;

    let agent = workspace_agent(&state.pool, &id, &user.id).await?;
    let plugin = render_workspace_plugin(&public_base_url(&headers), &token);

    Ok(Json(json!({
        "agent": agent,
        "token": token,
        "plugin": plugin.source,
        "plugin_server": plugin.server,
        "plugin_command": plugin.command,
        "plugin_install_path": plugin.install_path,
    })))
}

pub async fn update_workspace_agent(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<UpdateWorkspaceAgentRequest>,
) -> AppResult<Json<serde_json::Value>> {
    workspace_agent(&state.pool, &id, &user.id).await?;

    if let Some(name) = &body.name {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::bad_request("Token name cannot be empty"));
        }
        sqlx::query("UPDATE workspace_agents SET name = ? WHERE id = ? AND user_id = ?")
            .bind(name)
            .bind(&id)
            .bind(&user.id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(permissions) = &body.permissions {
        sqlx::query("UPDATE workspace_agents SET permissions = ? WHERE id = ? AND user_id = ?")
            .bind(serde_json::to_string(permissions).unwrap_or_else(|_| "{}".into()))
            .bind(&id)
            .bind(&user.id)
            .execute(&state.pool)
            .await?;
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn revoke_workspace_agent(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    workspace_agent(&state.pool, &id, &user.id).await?;
    sqlx::query("UPDATE workspace_agents SET revoked = 1 WHERE id = ? AND user_id = ?")
        .bind(&id)
        .bind(&user.id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn rotate_workspace_agent(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> AppResult<Json<serde_json::Value>> {
    workspace_agent(&state.pool, &id, &user.id).await?;

    let token = random_token();
    sqlx::query(
        "UPDATE workspace_agents SET token_hash = ?, token_prefix = ?, revoked = 0 WHERE id = ? AND user_id = ?",
    )
    .bind(token_hash(&token))
    .bind(token_prefix(&token))
    .bind(&id)
    .bind(&user.id)
    .execute(&state.pool)
    .await?;

    let plugin = render_workspace_plugin(&public_base_url(&headers), &token);
    Ok(Json(json!({
        "token": token,
        "plugin": plugin.source,
        "plugin_server": plugin.server,
        "plugin_command": plugin.command,
        "plugin_install_path": plugin.install_path,
    })))
}

async fn workspace_agent(
    pool: &sqlx::SqlitePool,
    id: &str,
    user_id: &str,
) -> AppResult<WorkspaceAgent> {
    let row = sqlx::query_as::<_, WorkspaceAgentRow>(&format!(
        "{WORKSPACE_SELECT} WHERE id = ? AND user_id = ?"
    ))
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found("Workspace token not found"))?;
    Ok(WorkspaceAgent::from(row))
}
