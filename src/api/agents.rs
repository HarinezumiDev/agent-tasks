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
    Agent, AgentPermissions, AgentRow, CreateAgentRequest, Task, UpdateAgentRequest,
    WorkspaceAgentRow,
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

pub async fn start_agent_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let project_id = agent_project(&state.pool, &id).await?;
    require_project_manage(&state.pool, &project_id, &user).await?;

    let agent_row = sqlx::query_as::<_, AgentRow>(
        "SELECT a.id, a.project_id, p.name AS project_name, a.name, a.token_prefix, a.permissions, a.created_by, a.created_at, a.last_used_at, a.revoked FROM agents a JOIN projects p ON p.id = a.project_id WHERE a.id = ?"
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Agent not found"))?;

    let owner_id = agent_row
        .created_by
        .ok_or_else(|| AppError::bad_request("Agent has no owner"))?;

    let workspace_token = sqlx::query_scalar::<_, String>(
        "SELECT token_hash FROM workspace_agents WHERE user_id = ? AND revoked = 0 ORDER BY created_at LIMIT 1"
    )
    .bind(&owner_id)
    .fetch_optional(&state.pool)
    .await?;

    let controller_token = if let Some(hash) = workspace_token {
        hash
    } else {
        let token = random_token();
        let ctrl_id = short_id("ctl");
        sqlx::query(
            "INSERT INTO workspace_agents(id, user_id, name, token_hash, token_prefix, permissions, created_at, revoked)
             VALUES(?, ?, 'Agent Controller', ?, ?, ?, ?, 0)"
        )
        .bind(&ctrl_id)
        .bind(&owner_id)
        .bind(token_hash(&token))
        .bind(token_prefix(&token))
        .bind(serde_json::to_string(&AgentPermissions::default()).unwrap())
        .bind(now_iso())
        .execute(&state.pool)
        .await?;
        token_hash(&token)
    };

    let pool = &state.pool;
    let perms = AgentPermissions::default();

    let lists = sqlx::query_as::<_, crate::models::List>(
        "SELECT id, project_id, name, position, kind, created_at FROM lists WHERE project_id = ? ORDER BY position, created_at",
    )
    .bind(&project_id)
    .fetch_all(pool)
    .await?;

    let normal: std::collections::HashSet<String> = lists
        .iter()
        .filter(|l| l.kind == "normal")
        .map(|l| l.id.clone())
        .collect();

    let mut task_rows =
        sqlx::query_as::<_, crate::models::TaskRow>(
            "SELECT id, project_id, list_id, title, description, position, assignee_id, assignee_agent_id, created_by, blocked_reason, blocked_by, previous_list_id, due_date, created_at, updated_at, NULL as assignee_name, NULL as assignee_agent_name, NULL as creator_name, 0 as comment_count, 0 as open_question_count FROM tasks WHERE project_id = ?"
        )
            .bind(&project_id)
            .fetch_all(pool)
            .await?;

    let mut tasks: Vec<crate::models::Task> =
        task_rows.drain(..).map(crate::models::Task::from).collect();

    tasks.retain(|t| {
        normal.contains(&t.list_id)
            && (t.assignee_agent_id.is_none()
                || t.assignee_agent_id.as_deref() == Some(agent_row.id.as_str()))
    });

    tasks.sort_by(|a, b| {
        let a_pos = lists.iter().position(|l| l.id == a.list_id).unwrap_or(0);
        let b_pos = lists.iter().position(|l| l.id == b.list_id).unwrap_or(0);
        a_pos.cmp(&b_pos).then(a.position.total_cmp(&b.position))
    });

    let Some(task) = tasks.into_iter().next() else {
        return Ok(Json(
            json!({ "started": false, "message": "No available tasks in normal lists." }),
        ));
    };

    sqlx::query("UPDATE tasks SET assignee_agent_id = ?, updated_at = ? WHERE id = ?")
        .bind(&agent_row.id)
        .bind(now_iso())
        .bind(&task.id)
        .execute(pool)
        .await?;

    let target = lists
        .iter()
        .find(|l| l.kind == "normal" && l.name.eq_ignore_ascii_case("in progress"))
        .or_else(|| {
            lists
                .iter()
                .find(|l| l.kind == "normal" && l.id != task.list_id)
        })
        .or_else(|| lists.iter().find(|l| l.kind == "normal"))
        .map(|l| l.id.clone())
        .ok_or_else(|| AppError::bad_request("Project has no normal list"))?;

    let moved = crate::api::tasks::move_task_internal(
        pool,
        &task.id,
        &target,
        "agent",
        Some(&agent_row.id),
        &agent_row.name,
        None,
    )
    .await?;

    crate::notify::add_activity(
        pool,
        &project_id,
        Some(&task.id),
        "agent",
        Some(&agent_row.id),
        &agent_row.name,
        "task_claimed",
        &task.title,
    )
    .await;

    let list_name: Option<String> = sqlx::query_scalar("SELECT name FROM lists WHERE id = ?")
        .bind(&moved.list_id)
        .fetch_optional(pool)
        .await?;

    Ok(Json(json!({
        "started": true,
        "task": {
            "id": moved.id,
            "title": moved.title,
            "list_name": list_name,
            "project_id": project_id,
        },
        "agent": agent_row.name,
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

    let agent = sqlx::query_as::<_, AgentRow>(
        "SELECT a.id, a.project_id, p.name AS project_name, a.name, a.token_prefix, a.permissions, a.created_by, a.created_at, a.last_used_at, a.revoked FROM agents a JOIN projects p ON p.id = a.project_id WHERE a.id = ?"
    )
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

    if let Some(agent) = sqlx::query_as::<_, AgentRow>(
        "SELECT a.id, a.project_id, p.name AS project_name, a.name, a.token_prefix, a.permissions, a.created_by, a.created_at, a.last_used_at, a.revoked FROM agents a JOIN projects p ON p.id = a.project_id WHERE a.token_hash = ?"
    )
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
