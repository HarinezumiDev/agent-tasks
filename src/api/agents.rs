use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;
use serde_json::json;

use crate::auth::{
    random_token, require_project_access, require_project_manage, token_hash, token_prefix,
    AuthUser,
};
use crate::error::{AppError, AppResult};
use crate::models::{Agent, AgentPermissions, AgentRow, CreateAgentRequest, UpdateAgentRequest};
use crate::state::AppState;
use crate::util::{now_iso, short_id};

pub fn public_base_url(headers: &HeaderMap) -> String {
    if let Ok(value) = std::env::var("PUBLIC_URL") {
        if !value.trim().is_empty() {
            return value.trim().trim_end_matches('/').to_string();
        }
    }
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("http");
    let host = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get("host"))
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost:3000");
    format!("{proto}://{host}")
}

pub const AGENT_SELECT: &str = r#"SELECT a.id, a.project_id, p.name AS project_name, a.name,
       a.token_prefix, a.permissions, a.created_by, a.created_at, a.last_used_at, a.revoked
FROM agents a JOIN projects p ON p.id = a.project_id"#;

pub async fn agents_for_project(
    pool: &sqlx::SqlitePool,
    project_id: &str,
) -> AppResult<Vec<Agent>> {
    let sql = format!("{AGENT_SELECT} WHERE a.project_id = ? ORDER BY a.created_at DESC");
    let rows = sqlx::query_as::<_, AgentRow>(&sql)
        .bind(project_id)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(Agent::from).collect())
}

async fn agent_project(pool: &sqlx::SqlitePool, agent_id: &str) -> AppResult<String> {
    sqlx::query_scalar::<_, String>("SELECT project_id FROM agents WHERE id = ?")
        .bind(agent_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::not_found("Agent not found"))
}

pub async fn list_agents(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(project_id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_access(&state.pool, &project_id, &user).await?;
    let agents = agents_for_project(&state.pool, &project_id).await?;
    Ok(Json(json!({ "agents": agents })))
}

pub async fn create_agent(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(project_id): Path<String>,
    headers: HeaderMap,
    Json(body): Json<CreateAgentRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_manage(&state.pool, &project_id, &user).await?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("Agent name is required"));
    }
    let permissions = body.permissions.unwrap_or_default();
    let token = random_token();
    let id = short_id("agt");

    sqlx::query(
        "INSERT INTO agents(id, project_id, name, token_hash, token_prefix, permissions, created_by, created_at)
         VALUES(?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&project_id)
    .bind(name)
    .bind(token_hash(&token))
    .bind(token_prefix(&token))
    .bind(serde_json::to_string(&permissions).unwrap_or_else(|_| "{}".into()))
    .bind(&user.id)
    .bind(now_iso())
    .execute(&state.pool)
    .await?;

    let agent = sqlx::query_as::<_, AgentRow>(&format!("{AGENT_SELECT} WHERE a.id = ?"))
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;
    let plugin = crate::plugin::render_plugin(
        &public_base_url(&headers),
        &token,
        &agent.project_id,
        &agent.project_name,
    );

    Ok(Json(json!({
        "agent": Agent::from(agent),
        "token": token,
        "plugin": plugin.source,
        "plugin_server": plugin.server,
        "plugin_command": plugin.command,
        "plugin_install_path": plugin.install_path,
    })))
}

pub async fn update_agent(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<UpdateAgentRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let project_id = agent_project(&state.pool, &id).await?;
    require_project_manage(&state.pool, &project_id, &user).await?;

    if let Some(name) = &body.name {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::bad_request("Agent name cannot be empty"));
        }
        sqlx::query("UPDATE agents SET name = ? WHERE id = ?")
            .bind(name)
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(permissions) = &body.permissions {
        sqlx::query("UPDATE agents SET permissions = ? WHERE id = ?")
            .bind(serde_json::to_string(permissions).unwrap_or_else(|_| "{}".into()))
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn revoke_agent(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let project_id = agent_project(&state.pool, &id).await?;
    require_project_manage(&state.pool, &project_id, &user).await?;
    sqlx::query("UPDATE agents SET revoked = 1 WHERE id = ?")
        .bind(&id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn rotate_agent(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> AppResult<Json<serde_json::Value>> {
    let project_id = agent_project(&state.pool, &id).await?;
    require_project_manage(&state.pool, &project_id, &user).await?;
    let project_name: String = sqlx::query_scalar("SELECT name FROM projects WHERE id = ?")
        .bind(&project_id)
        .fetch_one(&state.pool)
        .await?;
    let token = random_token();
    sqlx::query("UPDATE agents SET token_hash = ?, token_prefix = ?, revoked = 0 WHERE id = ?")
        .bind(token_hash(&token))
        .bind(token_prefix(&token))
        .bind(&id)
        .execute(&state.pool)
        .await?;
    let plugin = crate::plugin::render_plugin(
        &public_base_url(&headers),
        &token,
        &project_id,
        &project_name,
    );
    Ok(Json(json!({
        "token": token,
        "plugin": plugin.source,
        "plugin_server": plugin.server,
        "plugin_command": plugin.command,
        "plugin_install_path": plugin.install_path,
    })))
}

pub async fn create_agent_for(
    pool: &sqlx::SqlitePool,
    project_id: &str,
    user_id: &str,
    name: &str,
    permissions: AgentPermissions,
    base_url: &str,
) -> AppResult<(Agent, String, crate::plugin::GeneratedPlugin)> {
    let token = random_token();
    let id = short_id("agt");
    sqlx::query(
        "INSERT INTO agents(id, project_id, name, token_hash, token_prefix, permissions, created_by, created_at)
         VALUES(?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(project_id)
    .bind(name)
    .bind(token_hash(&token))
    .bind(token_prefix(&token))
    .bind(serde_json::to_string(&permissions).unwrap_or_else(|_| "{}".into()))
    .bind(user_id)
    .bind(now_iso())
    .execute(pool)
    .await?;

    let agent = sqlx::query_as::<_, AgentRow>(&format!("{AGENT_SELECT} WHERE a.id = ?"))
        .bind(&id)
        .fetch_one(pool)
        .await?;
    let plugin =
        crate::plugin::render_plugin(base_url, &token, &agent.project_id, &agent.project_name);
    Ok((Agent::from(agent), token, plugin))
}
