use axum::extract::{Path, State};
use axum::Json;
use serde::Serialize;
use serde_json::json;

use crate::auth::{require_project_access, require_project_manage, AuthUser};
use crate::error::{AppError, AppResult};
use crate::models::{
    AddMemberRequest, CreateListRequest, CreateProjectRequest, List, Member, ProjectSummary,
    UpdateListRequest, UpdateProjectRequest,
};
use crate::notify::{add_activity, notify_user};
use crate::state::AppState;
use crate::util::{now_iso, short_id};

#[derive(Debug, Clone, sqlx::FromRow, Serialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub owner_id: String,
    pub created_at: String,
    pub updated_at: String,
}

pub async fn summaries_for(
    pool: &sqlx::SqlitePool,
    user: &crate::models::User,
) -> AppResult<Vec<ProjectSummary>> {
    let rows = sqlx::query_as::<_, ProjectSummary>(
        r#"SELECT p.id, p.name, p.description, p.owner_id, p.created_at, p.updated_at,
                  CASE
                    WHEN p.owner_id = ? THEN 'owner'
                    ELSE COALESCE(pm.role, 'member')
                  END AS role,
                  (SELECT COUNT(*) FROM project_members m WHERE m.project_id = p.id) + 1 AS member_count,
                  (SELECT COUNT(*) FROM tasks t WHERE t.project_id = p.id) AS task_count,
                  (SELECT COUNT(*) FROM questions q WHERE q.project_id = p.id AND q.status = 'open') AS open_questions
           FROM projects p
           LEFT JOIN project_members pm ON pm.project_id = p.id AND pm.user_id = ?
           WHERE p.owner_id = ? OR pm.user_id = ?
           ORDER BY p.updated_at DESC"#,
    )
    .bind(&user.id)
    .bind(&user.id)
    .bind(&user.id)
    .bind(&user.id)
    .fetch_all(pool)
    .await?;

    Ok(rows)
}

pub async fn list_projects(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> AppResult<Json<serde_json::Value>> {
    let projects = summaries_for(&state.pool, &user).await?;
    Ok(Json(json!({ "projects": projects })))
}

pub async fn create_project(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<CreateProjectRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("Project name is required"));
    }
    let now = now_iso();
    let id = short_id("prj");

    sqlx::query(
        "INSERT INTO projects(id, name, description, owner_id, created_at, updated_at) VALUES(?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(name)
    .bind(body.description.trim())
    .bind(&user.id)
    .bind(&now)
    .bind(&now)
    .execute(&state.pool)
    .await?;

    let defaults = [
        ("Backlog", "normal"),
        ("In Progress", "normal"),
        ("Blocked", "blocked"),
        ("Done", "done"),
    ];
    for (index, (list_name, kind)) in defaults.iter().enumerate() {
        sqlx::query(
            "INSERT INTO lists(id, project_id, name, position, kind, created_at) VALUES(?, ?, ?, ?, ?, ?)",
        )
        .bind(short_id("lst"))
        .bind(&id)
        .bind(*list_name)
        .bind(index as i64)
        .bind(*kind)
        .bind(&now)
        .execute(&state.pool)
        .await?;
    }

    add_activity(
        &state.pool,
        &id,
        None,
        "user",
        Some(&user.id),
        &user.display_name,
        "project_created",
        name,
    )
    .await;

    Ok(Json(json!({ "id": id, "name": name })))
}

async fn sessions_for_project(
    pool: &sqlx::SqlitePool,
    id: &str,
) -> AppResult<Vec<serde_json::Value>> {
    let rows = sqlx::query_as::<_, (String, String, String, String)>(
        r#"SELECT s.session_id, s.agent_kind, s.updated_at,
                  COALESCE(a.name, w.name, 'OpenCode session') AS agent_name
           FROM agent_sessions s
           LEFT JOIN agents a ON s.agent_kind = 'project' AND a.id = s.agent_id
           LEFT JOIN workspace_agents w ON s.agent_kind = 'workspace' AND w.id = s.agent_id
           WHERE s.project_id = ?
           ORDER BY s.updated_at DESC"#,
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(session_id, agent_kind, updated_at, agent_name)| {
            let status = crate::models::compute_agent_status(Some(&updated_at), false);
            json!({
                "session_id": session_id,
                "agent_kind": agent_kind,
                "agent_name": agent_name,
                "status": status,
                "updated_at": updated_at,
            })
        })
        .collect())
}

pub async fn get_project_sessions(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_access(&state.pool, &id, &user).await?;
    let sessions = sessions_for_project(&state.pool, &id).await?;
    Ok(Json(json!({ "sessions": sessions })))
}

pub async fn get_project(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let role = require_project_access(&state.pool, &id, &user).await?;
    let project = sqlx::query_as::<_, Project>(
        "SELECT id, name, description, owner_id, created_at, updated_at FROM projects WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Project not found"))?;

    let members = sqlx::query_as::<_, Member>(
        r#"SELECT u.id, u.username, u.display_name,
                  CASE WHEN u.id = ? THEN 'owner' ELSE pm.role END AS role
           FROM users u
           JOIN project_members pm ON pm.user_id = u.id AND pm.project_id = ?
           WHERE u.id <> ?
           UNION
           SELECT u.id, u.username, u.display_name, 'owner' AS role
           FROM users u JOIN projects p ON p.owner_id = u.id
           WHERE p.id = ?
           ORDER BY role DESC, display_name COLLATE NOCASE"#,
    )
    .bind(&project.owner_id)
    .bind(&id)
    .bind(&project.owner_id)
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;

    let lists = sqlx::query_as::<_, List>(
        "SELECT id, project_id, name, position, kind, created_at FROM lists WHERE project_id = ? ORDER BY position, created_at",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;

    let tasks = crate::api::tasks::tasks_for_project(&state.pool, &id).await?;
    let agents = crate::api::agents::agents_for_project(&state.pool, &id, &user.id).await?;

    let open_questions: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM questions WHERE project_id = ? AND status = 'open'",
    )
    .bind(&id)
    .fetch_one(&state.pool)
    .await?;

    let activities = sqlx::query_as::<_, crate::models::Activity>(
        "SELECT id, project_id, task_id, actor_type, actor_id, actor_name, action, detail, created_at
         FROM activities WHERE project_id = ? ORDER BY created_at DESC LIMIT 40",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;

    let sessions = sessions_for_project(&state.pool, &id).await?;

    Ok(Json(json!({
        "project": project,
        "role": role,
        "members": members,
        "lists": lists,
        "tasks": tasks,
        "agents": agents,
        "sessions": sessions,
        "activities": activities,
        "open_questions": open_questions,
    })))
}

pub async fn update_project(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<UpdateProjectRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_manage(&state.pool, &id, &user).await?;
    if let Some(name) = &body.name {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::bad_request("Project name cannot be empty"));
        }
        sqlx::query("UPDATE projects SET name = ?, updated_at = ? WHERE id = ?")
            .bind(name)
            .bind(now_iso())
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(description) = &body.description {
        sqlx::query("UPDATE projects SET description = ?, updated_at = ? WHERE id = ?")
            .bind(description.trim())
            .bind(now_iso())
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn delete_project(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_manage(&state.pool, &id, &user).await?;
    sqlx::query("DELETE FROM projects WHERE id = ?")
        .bind(&id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn add_member(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<AddMemberRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_manage(&state.pool, &id, &user).await?;
    let username = body.username.trim();
    if username.is_empty() {
        return Err(AppError::bad_request("Username is required"));
    }

    let member = sqlx::query_as::<_, (String, String, String)>(
        "SELECT id, username, display_name FROM users WHERE lower(username) = lower(?) AND is_active = 1",
    )
    .bind(username)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("No active user with that username"))?;

    let project = sqlx::query_as::<_, Project>(
        "SELECT id, name, description, owner_id, created_at, updated_at FROM projects WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Project not found"))?;

    if project.owner_id == member.0 {
        return Err(AppError::conflict("That user already owns this project"));
    }

    sqlx::query(
        "INSERT INTO project_members(project_id, user_id, role, created_at) VALUES(?, ?, 'member', ?)
         ON CONFLICT(project_id, user_id) DO NOTHING",
    )
    .bind(&id)
    .bind(&member.0)
    .bind(now_iso())
    .execute(&state.pool)
    .await?;

    notify_user(
        &state.pool,
        &member.0,
        "project",
        &format!("Added to {}", project.name),
        &format!("{} added you to the project.", user.display_name),
        &format!("#/projects/{id}"),
    )
    .await;

    add_activity(
        &state.pool,
        &id,
        None,
        "user",
        Some(&user.id),
        &user.display_name,
        "member_added",
        &member.2,
    )
    .await;

    Ok(Json(
        json!({ "ok": true, "member": { "id": member.0, "username": member.1, "display_name": member.2 } }),
    ))
}

pub async fn remove_member(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path((id, user_id)): Path<(String, String)>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_manage(&state.pool, &id, &user).await?;
    let owner: Option<String> = sqlx::query_scalar("SELECT owner_id FROM projects WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?;
    if owner.as_deref() == Some(user_id.as_str()) {
        return Err(AppError::bad_request("The project owner cannot be removed"));
    }
    sqlx::query("DELETE FROM project_members WHERE project_id = ? AND user_id = ?")
        .bind(&id)
        .bind(&user_id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}

pub async fn create_list(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<CreateListRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_access(&state.pool, &id, &user).await?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("List name is required"));
    }
    let kind = body.kind.as_deref().unwrap_or("normal");
    if !["normal", "blocked", "done"].contains(&kind) {
        return Err(AppError::bad_request("Invalid list kind"));
    }
    if kind != "normal" {
        let existing: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM lists WHERE project_id = ? AND kind = ?")
                .bind(&id)
                .bind(kind)
                .fetch_one(&state.pool)
                .await?;
        if existing > 0 {
            return Err(AppError::conflict(
                "This project already has a list of that kind",
            ));
        }
    }
    let max: i64 =
        sqlx::query_scalar("SELECT COALESCE(MAX(position), -1) FROM lists WHERE project_id = ?")
            .bind(&id)
            .fetch_one(&state.pool)
            .await?;
    let list_id = short_id("lst");
    sqlx::query(
        "INSERT INTO lists(id, project_id, name, position, kind, created_at) VALUES(?, ?, ?, ?, ?, ?)",
    )
    .bind(&list_id)
    .bind(&id)
    .bind(name)
    .bind(max + 1)
    .bind(kind)
    .bind(now_iso())
    .execute(&state.pool)
    .await?;
    Ok(Json(json!({ "id": list_id })))
}

pub async fn update_list(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<UpdateListRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let project_id: Option<String> =
        sqlx::query_scalar("SELECT project_id FROM lists WHERE id = ?")
            .bind(&id)
            .fetch_optional(&state.pool)
            .await?;
    let project_id = project_id.ok_or_else(|| AppError::not_found("List not found"))?;
    require_project_access(&state.pool, &project_id, &user).await?;

    if let Some(name) = &body.name {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::bad_request("List name cannot be empty"));
        }
        sqlx::query("UPDATE lists SET name = ? WHERE id = ?")
            .bind(name)
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(position) = body.position {
        sqlx::query("UPDATE lists SET position = ? WHERE id = ?")
            .bind(position)
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(kind) = &body.kind {
        if !["normal", "blocked", "done"].contains(&kind.as_str()) {
            return Err(AppError::bad_request("Invalid list kind"));
        }
        if kind != "normal" {
            let count: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM lists WHERE project_id = ? AND kind = ? AND id <> ?",
            )
            .bind(&project_id)
            .bind(kind)
            .bind(&id)
            .fetch_one(&state.pool)
            .await?;
            if count > 0 {
                return Err(AppError::conflict(
                    "This project already has a list of that kind",
                ));
            }
        }
        sqlx::query("UPDATE lists SET kind = ? WHERE id = ?")
            .bind(kind)
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn delete_list(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let row =
        sqlx::query_as::<_, (String, String)>("SELECT project_id, kind FROM lists WHERE id = ?")
            .bind(&id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::not_found("List not found"))?;
    require_project_manage(&state.pool, &row.0, &user).await?;
    if row.1 != "normal" {
        return Err(AppError::conflict(
            "The blocked and done lists are required and cannot be deleted",
        ));
    }
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM lists WHERE project_id = ?")
        .bind(&row.0)
        .fetch_one(&state.pool)
        .await?;
    if count <= 1 {
        return Err(AppError::conflict("A project needs at least one list"));
    }
    let tasks: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tasks WHERE list_id = ?")
        .bind(&id)
        .fetch_one(&state.pool)
        .await?;
    if tasks > 0 {
        return Err(AppError::conflict("Move the tasks out of this list first"));
    }
    sqlx::query("DELETE FROM lists WHERE id = ?")
        .bind(&id)
        .execute(&state.pool)
        .await?;
    Ok(Json(json!({ "ok": true })))
}
