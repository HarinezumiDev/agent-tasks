use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;
use serde_json::json;

use crate::auth::{
    random_token, require_project_access, require_project_manage, token_hash, token_prefix,
    AuthUser,
};
use crate::error::{AppError, AppResult};
use crate::models::{
    Agent, AgentPermissions, AgentRow, CreateAgentRequest, UpdateAgentRequest, WorkspaceAgentRow,
};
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
       a.token_prefix, a.permissions, a.created_by, a.created_at, a.last_used_at, a.revoked,
       (SELECT MAX(s.updated_at) FROM agent_sessions s
          WHERE s.agent_kind = 'project' AND s.agent_id = a.id) AS session_at
FROM agents a JOIN projects p ON p.id = a.project_id"#;

pub async fn agents_for_project(
    pool: &sqlx::SqlitePool,
    project_id: &str,
    viewer_id: &str,
) -> AppResult<Vec<Agent>> {
    // Show agents that belong to this board plus the viewer's own account-wide
    // agents, which can be used and bound to this board from the same client.
    let sql = format!(
        "{AGENT_SELECT} WHERE a.project_id = ? OR a.created_by = ? ORDER BY a.created_at DESC"
    );
    let rows = sqlx::query_as::<_, AgentRow>(&sql)
        .bind(project_id)
        .bind(viewer_id)
        .fetch_all(pool)
        .await?;
    let mut agents: Vec<Agent> = rows.into_iter().map(Agent::from).collect();
    // Only show Start for a session that is actually bound to this board.
    for agent in &mut agents {
        let session_project: Option<String> = sqlx::query_scalar(
            "SELECT project_id FROM agent_sessions
             WHERE agent_kind = 'project' AND agent_id = ?
             ORDER BY updated_at DESC LIMIT 1",
        )
        .bind(&agent.id)
        .fetch_optional(pool)
        .await?;
        if session_project.as_deref() != Some(project_id) {
            agent.session_status = None;
        }
    }
    Ok(agents)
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
    let agents = agents_for_project(&state.pool, &project_id, &user.id).await?;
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

pub async fn start_agent_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let project_id = agent_project(&state.pool, &id).await?;
    require_project_manage(&state.pool, &project_id, &user).await?;

    let agent_row = sqlx::query_as::<_, AgentRow>(&format!("{AGENT_SELECT} WHERE a.id = ?"))
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::not_found("Agent not found"))?;

    if agent_row.revoked {
        return Err(AppError::bad_request("This agent token is revoked"));
    }

    let now = now_iso();
    let signaled = sqlx::query(
        "UPDATE agent_sessions SET pending_start = 1, updated_at = ? WHERE agent_id = ?",
    )
    .bind(&now)
    .bind(&id)
    .execute(&state.pool)
    .await?
    .rows_affected();

    if signaled == 0 {
        let assign_command = Agent::from(agent_row.clone()).assign_command;
        return Ok(Json(json!({
            "started": false,
            "signaled": 0,
            "message": format!(
                "No OpenCode session is assigned to this agent. Run /{} in the OpenCode project you want to control.",
                assign_command
            ),
        })));
    }

    Ok(Json(json!({
        "started": true,
        "signaled": signaled,
        "agent": agent_row.name,
        "project_id": project_id,
    })))
}

pub async fn get_agent_plugin(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> AppResult<Json<serde_json::Value>> {
    let project_id = agent_project(&state.pool, &id).await?;
    require_project_manage(&state.pool, &project_id, &user).await?;

    let agent = sqlx::query_as::<_, AgentRow>(&format!("{AGENT_SELECT} WHERE a.id = ?"))
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::not_found("Agent not found"))?;

    let token_prefix = agent.token_prefix;
    let plugin = crate::plugin::render_plugin(
        &public_base_url(&headers),
        &format!("{}...", token_prefix),
        &project_id,
        &agent.project_name,
    );

    Ok(Json(json!({
        "plugin": plugin.source,
        "plugin_server": plugin.server,
        "plugin_command": plugin.command,
        "plugin_install_path": plugin.install_path,
    })))
}

pub async fn get_plugin_by_token(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Json<serde_json::Value>> {
    let header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::unauthorized("Missing Authorization header"))?;
    let token = header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| AppError::unauthorized("Expected a Bearer token"))?;

    let hash = token_hash(token);

    if let Some(agent) =
        sqlx::query_as::<_, AgentRow>(&format!("{AGENT_SELECT} WHERE a.token_hash = ?"))
            .bind(&hash)
            .fetch_optional(&state.pool)
            .await?
    {
        let plugin = crate::plugin::render_plugin(
            &public_base_url(&headers),
            &format!("{}...", agent.token_prefix),
            &agent.project_id,
            &agent.project_name,
        );
        return Ok(Json(json!({
            "plugin": plugin.source,
            "plugin_server": plugin.server,
            "plugin_command": plugin.command,
            "plugin_install_path": plugin.install_path,
        })));
    }

    if let Some(agent) = sqlx::query_as::<_, WorkspaceAgentRow>(
        "SELECT w.id, w.user_id, w.name, w.token_prefix, w.permissions, w.created_at, w.last_used_at, w.revoked, u.role FROM workspace_agents w JOIN users u ON u.id = w.user_id WHERE w.token_hash = ?"
    )
    .bind(&hash)
    .fetch_optional(&state.pool)
    .await?
    {
        let plugin = crate::plugin::render_workspace_plugin(
            &public_base_url(&headers),
            &format!("{}...", agent.token_prefix),
        );
        return Ok(Json(json!({
            "plugin": plugin.source,
            "plugin_server": plugin.server,
            "plugin_command": plugin.command,
            "plugin_install_path": plugin.install_path,
        })));
    }

    Err(AppError::unauthorized("Invalid token"))
}

pub async fn get_plugin_config(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<Json<serde_json::Value>> {
    let header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::unauthorized("Missing Authorization header"))?;
    let token = header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| AppError::unauthorized("Expected a Bearer token"))?;

    let hash = token_hash(token);

    let is_valid = sqlx::query_scalar::<_, i64>(
        "SELECT 1 FROM agents WHERE token_hash = ? AND revoked = 0
         UNION SELECT 1 FROM workspace_agents WHERE token_hash = ? AND revoked = 0",
    )
    .bind(&hash)
    .bind(&hash)
    .fetch_optional(&state.pool)
    .await?
    .is_some();

    if !is_valid {
        return Err(AppError::unauthorized("Invalid token"));
    }

    let work_prompt = r#"
Work autonomously from the Agent Tasks board. Do not ask the user for a prompt.
Use the MCP tools:
1. Call `list_projects` to see every project this token can access.
2. Call `next_task` with a project_id, or without one to pick the next task across all projects.
3. Read the task, then do the work in this project.
4. Add a comment with a concise progress update before large changes. You can attach screenshots to prove completion or show your work by passing a `screenshots` array (base64-encoded images with filename and content_type).
5. If you need a decision, use OpenCode's native `question` tool — it will appear in the board automatically.
6. When finished, call `complete_task` and add a final summary comment.
"#.trim().to_string();

    Ok(Json(json!({ "work_prompt": work_prompt })))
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
