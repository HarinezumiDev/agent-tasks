use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::Deserialize;
use serde_json::json;

use crate::auth::{require_project_manage, token_hash, AuthUser};
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use crate::util::now_iso;

#[derive(Debug, Deserialize)]
pub struct AssignSessionRequest {
    pub session_id: String,
    #[serde(default)]
    pub project: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PollSessionQuery {
    pub session_id: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct StartProjectRequest {
    #[serde(default)]
    pub agent_id: Option<String>,
    #[serde(default)]
    pub session_id: Option<String>,
}

struct SessionToken {
    kind: &'static str,
    agent_id: String,
    token_hash: String,
    project_id: Option<String>,
    project_name: Option<String>,
    owner_id: Option<String>,
    restricted: bool,
}

fn bearer_token(headers: &HeaderMap) -> AppResult<String> {
    let header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::unauthorized("Missing Authorization header"))?;
    header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .ok_or_else(|| AppError::unauthorized("Expected a Bearer token"))
}

async fn resolve_token(pool: &sqlx::SqlitePool, headers: &HeaderMap) -> AppResult<SessionToken> {
    let token = bearer_token(headers)?;
    let hash = token_hash(&token);

    if let Some((id, project_id, project_name, owner_id, permissions, revoked)) =
        sqlx::query_as::<_, (String, String, String, Option<String>, String, bool)>(
            "SELECT a.id, a.project_id, p.name, a.created_by, a.permissions, a.revoked
             FROM agents a JOIN projects p ON p.id = a.project_id
             WHERE a.token_hash = ?",
        )
        .bind(&hash)
        .fetch_optional(pool)
        .await?
    {
        if revoked {
            return Err(AppError::forbidden("This agent token has been revoked"));
        }
        let _ = sqlx::query("UPDATE agents SET last_used_at = ? WHERE id = ?")
            .bind(now_iso())
            .bind(&id)
            .execute(pool)
            .await;
        let restricted = serde_json::from_str::<crate::models::AgentPermissions>(&permissions)
            .map(|perms| perms.restricted)
            .unwrap_or(false);
        let restricted = restricted || owner_id.is_none();
        return Ok(SessionToken {
            kind: "project",
            agent_id: id,
            token_hash: hash,
            project_id: Some(project_id),
            project_name: Some(project_name),
            owner_id,
            restricted,
        });
    }

    if let Some((id, user_id, revoked)) = sqlx::query_as::<_, (String, String, bool)>(
        "SELECT id, user_id, revoked FROM workspace_agents WHERE token_hash = ?",
    )
    .bind(&hash)
    .fetch_optional(pool)
    .await?
    {
        if revoked {
            return Err(AppError::forbidden("This agent token has been revoked"));
        }
        let _ = sqlx::query("UPDATE workspace_agents SET last_used_at = ? WHERE id = ?")
            .bind(now_iso())
            .bind(&id)
            .execute(pool)
            .await;
        return Ok(SessionToken {
            kind: "workspace",
            agent_id: id,
            token_hash: hash,
            project_id: None,
            project_name: None,
            owner_id: Some(user_id),
            restricted: false,
        });
    }

    Err(AppError::unauthorized("Invalid agent token"))
}

async fn accessible_projects(
    pool: &sqlx::SqlitePool,
    owner_id: &str,
) -> AppResult<Vec<(String, String)>> {
    let rows = sqlx::query_as::<_, (String, String)>(
        "SELECT p.id, p.name FROM projects p
         WHERE p.owner_id = ?
            OR EXISTS(SELECT 1 FROM project_members pm
                      WHERE pm.project_id = p.id AND pm.user_id = ?)
         ORDER BY p.updated_at DESC",
    )
    .bind(owner_id)
    .bind(owner_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

async fn upsert_session(
    pool: &sqlx::SqlitePool,
    token: &SessionToken,
    session_id: &str,
    project_id: &str,
) -> AppResult<()> {
    let now = now_iso();
    sqlx::query(
        "INSERT INTO agent_sessions(session_id, agent_kind, agent_id, token_hash, project_id, pending_start, created_at, updated_at)
         VALUES(?, ?, ?, ?, ?, 0, ?, ?)
         ON CONFLICT(session_id) DO UPDATE SET
             agent_kind = excluded.agent_kind,
             agent_id = excluded.agent_id,
             token_hash = excluded.token_hash,
             project_id = excluded.project_id,
             pending_start = 0,
             updated_at = excluded.updated_at",
    )
    .bind(session_id)
    .bind(token.kind)
    .bind(&token.agent_id)
    .bind(&token.token_hash)
    .bind(project_id)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn assign_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<AssignSessionRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let session_id = body.session_id.trim();
    if session_id.is_empty() {
        return Err(AppError::bad_request("session_id is required"));
    }

    let token = resolve_token(&state.pool, &headers).await?;
    let requested = body.project.as_deref().unwrap_or("").trim();

    let (project_id, project_name) = if token.restricted {
        let project_id = token
            .project_id
            .clone()
            .ok_or_else(|| AppError::bad_request("Agent token has no project"))?;
        let project_name = token.project_name.clone().unwrap_or_default();
        if !requested.is_empty()
            && requested != project_id
            && !project_name.eq_ignore_ascii_case(requested)
        {
            return Err(AppError::bad_request(format!(
                "This token is restricted to project \"{project_name}\". Remove the restriction to use it across projects."
            )));
        }
        (project_id, project_name)
    } else {
        let owner_id = token
            .owner_id
            .clone()
            .ok_or_else(|| AppError::bad_request("Agent token has no owner"))?;
        let projects = accessible_projects(&state.pool, &owner_id).await?;

        if projects.is_empty() {
            return Ok(Json(json!({
                "assigned": false,
                "message": "This token cannot access any projects yet.",
                "projects": [],
            })));
        }

        let found = if requested.is_empty() {
            // A project agent defaults to its home board; a workspace token
            // with a single project uses that project.
            if token.kind == "project" {
                token
                    .project_id
                    .as_ref()
                    .and_then(|home| projects.iter().find(|(id, _)| id == home).cloned())
            } else if projects.len() == 1 {
                Some(projects[0].clone())
            } else {
                None
            }
        } else {
            projects
                .iter()
                .find(|(id, name)| id == requested || name.eq_ignore_ascii_case(requested))
                .cloned()
        };

        match found {
            Some(project) => project,
            None => {
                let list = projects
                    .iter()
                    .map(|(id, name)| json!({ "id": id, "name": name }))
                    .collect::<Vec<_>>();
                let message = if requested.is_empty() {
                    "This token can access several projects. Run the command with a project name or id."
                } else {
                    "Project not found. Use one of the accessible projects."
                };
                return Ok(Json(json!({
                    "assigned": false,
                    "message": message,
                    "projects": list,
                })));
            }
        }
    };

    upsert_session(&state.pool, &token, session_id, &project_id).await?;

    Ok(Json(json!({
        "assigned": true,
        "session_id": session_id,
        "project_id": project_id,
        "project_name": project_name,
    })))
}

pub async fn detach_session(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path((project_id, session_id)): Path<(String, String)>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_manage(&state.pool, &project_id, &user).await?;
    let result = sqlx::query("DELETE FROM agent_sessions WHERE project_id = ? AND session_id = ?")
        .bind(&project_id)
        .bind(&session_id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({
        "detached": result.rows_affected() > 0,
        "session_id": session_id,
    })))
}

pub async fn poll_session(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PollSessionQuery>,
) -> AppResult<Json<serde_json::Value>> {
    let session_id = query.session_id.trim();
    if session_id.is_empty() {
        return Err(AppError::bad_request("session_id is required"));
    }

    let token = resolve_token(&state.pool, &headers).await?;

    let row = sqlx::query_as::<_, (String, String, String, i64)>(
        "SELECT s.token_hash, s.project_id, p.name, s.pending_start
         FROM agent_sessions s JOIN projects p ON p.id = s.project_id
         WHERE s.session_id = ?",
    )
    .bind(session_id)
    .fetch_optional(&state.pool)
    .await?;

    let Some((stored_hash, project_id, project_name, pending_start)) = row else {
        return Ok(Json(json!({
            "assigned": false,
            "pending_start": false,
            "message": "This session is not assigned to a project. Run the assign command in OpenCode.",
        })));
    };

    if stored_hash != token.token_hash {
        return Err(AppError::forbidden(
            "This session belongs to a different agent token",
        ));
    }

    let now = now_iso();
    sqlx::query("UPDATE agent_sessions SET updated_at = ? WHERE session_id = ?")
        .bind(&now)
        .bind(session_id)
        .execute(&state.pool)
        .await?;

    let start = pending_start != 0;
    if start {
        sqlx::query("UPDATE agent_sessions SET pending_start = 0 WHERE session_id = ?")
            .bind(session_id)
            .execute(&state.pool)
            .await?;
    }

    Ok(Json(json!({
        "assigned": true,
        "pending_start": start,
        "project_id": project_id,
        "project_name": project_name,
        "session_id": session_id,
    })))
}

pub async fn start_project(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(project_id): Path<String>,
    body: Option<Json<StartProjectRequest>>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_manage(&state.pool, &project_id, &user).await?;

    let body = body.map(|Json(b)| b);
    let session_id = body
        .as_ref()
        .and_then(|b| b.session_id.as_deref())
        .filter(|v| !v.is_empty());
    let agent_id = body
        .as_ref()
        .and_then(|b| b.agent_id.as_deref())
        .filter(|v| !v.is_empty());
    let now = now_iso();
    let signaled = if let Some(session_id) = session_id {
        sqlx::query(
            "UPDATE agent_sessions SET pending_start = 1, updated_at = ?
             WHERE project_id = ? AND session_id = ?",
        )
        .bind(&now)
        .bind(&project_id)
        .bind(session_id)
        .execute(&state.pool)
        .await?
        .rows_affected()
    } else if let Some(agent_id) = agent_id {
        sqlx::query(
            "UPDATE agent_sessions SET pending_start = 1, updated_at = ?
             WHERE project_id = ? AND agent_id = ?",
        )
        .bind(&now)
        .bind(&project_id)
        .bind(agent_id)
        .execute(&state.pool)
        .await?
        .rows_affected()
    } else {
        sqlx::query(
            "UPDATE agent_sessions SET pending_start = 1, updated_at = ? WHERE project_id = ?",
        )
        .bind(&now)
        .bind(&project_id)
        .execute(&state.pool)
        .await?
        .rows_affected()
    };

    Ok(Json(json!({
        "signaled": signaled,
        "started": signaled > 0,
        "message": if signaled == 0 {
            "No OpenCode session is assigned to this project. Run the assign command in OpenCode."
        } else {
            "Start signal sent to the assigned OpenCode session."
        },
    })))
}
