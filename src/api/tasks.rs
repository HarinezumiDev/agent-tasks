use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use std::collections::HashMap;

use crate::auth::{require_project_access, token_hash, AuthUser};
use crate::error::{AppError, AppResult};
use crate::models::{
    AnswerQuestionRequest, Comment, CommentScreenshot, CreateCommentRequest, CreateQuestionRequest, CreateTaskRequest,
    MoveTaskRequest, Question, QuestionWithTask, Task, TaskRow, UpdateTaskRequest,
};
use crate::notify::{add_activity, notify_project, notify_user};
use crate::state::AppState;
use crate::util::{now_iso, short_id};

const TASK_SELECT: &str = r#"SELECT t.id, t.project_id, t.list_id, t.title, t.description, t.position,
       t.assignee_id, t.assignee_agent_id, t.created_by, t.blocked_reason, t.blocked_by,
       t.previous_list_id, t.due_date, t.created_at, t.updated_at,
       u.display_name AS assignee_name, ag.name AS assignee_agent_name,
       cu.display_name AS creator_name,
       (SELECT COUNT(*) FROM comments c WHERE c.task_id = t.id) AS comment_count,
       (SELECT COUNT(*) FROM questions q WHERE q.task_id = t.id AND q.status = 'open') AS open_question_count
FROM tasks t
LEFT JOIN users u ON u.id = t.assignee_id
LEFT JOIN agents ag ON ag.id = t.assignee_agent_id
LEFT JOIN users cu ON cu.id = t.created_by"#;

pub async fn tasks_for_project(pool: &sqlx::SqlitePool, project_id: &str) -> AppResult<Vec<Task>> {
    let sql = format!("{TASK_SELECT} WHERE t.project_id = ? ORDER BY t.position, t.created_at");
    let rows = sqlx::query_as::<_, TaskRow>(&sql)
        .bind(project_id)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(Task::from).collect())
}

pub async fn task_row(pool: &sqlx::SqlitePool, task_id: &str) -> AppResult<Task> {
    let sql = format!("{TASK_SELECT} WHERE t.id = ?");
    let row = sqlx::query_as::<_, TaskRow>(&sql)
        .bind(task_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::not_found("Task not found"))?;
    Ok(Task::from(row))
}

async fn list_info(pool: &sqlx::SqlitePool, list_id: &str) -> AppResult<(String, String, String)> {
    sqlx::query_as::<_, (String, String, String)>(
        "SELECT id, project_id, kind FROM lists WHERE id = ?",
    )
    .bind(list_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::not_found("List not found"))
}

pub async fn project_has_user(
    pool: &sqlx::SqlitePool,
    project_id: &str,
    user_id: &str,
) -> AppResult<bool> {
    let owner: Option<String> = sqlx::query_scalar("SELECT owner_id FROM projects WHERE id = ?")
        .bind(project_id)
        .fetch_optional(pool)
        .await?;
    if owner.as_deref() == Some(user_id) {
        return Ok(true);
    }
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM project_members WHERE project_id = ? AND user_id = ?",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(count > 0)
}

async fn normalize_member_id(
    pool: &sqlx::SqlitePool,
    project_id: &str,
    user_id: &str,
) -> AppResult<String> {
    if !project_has_user(pool, project_id, user_id).await? {
        return Err(AppError::bad_request(
            "That user is not a member of this project",
        ));
    }
    Ok(user_id.to_string())
}

async fn normalize_agent_id(
    pool: &sqlx::SqlitePool,
    project_id: &str,
    user_id: &str,
    agent_id: &str,
) -> AppResult<String> {
    let row: Option<(String, Option<String>, String, bool)> = sqlx::query_as(
        "SELECT project_id, created_by, permissions, revoked FROM agents WHERE id = ?",
    )
    .bind(agent_id)
    .fetch_optional(pool)
    .await?;
    let Some((home_project, owner_id, permissions, revoked)) = row else {
        return Err(AppError::bad_request(
            "That agent does not belong to this project",
        ));
    };
    let restricted = serde_json::from_str::<serde_json::Value>(&permissions)
        .ok()
        .and_then(|value| value.get("restricted").and_then(|flag| flag.as_bool()))
        .unwrap_or(false);
    let own_account_wide = owner_id.as_deref() == Some(user_id) && !restricted;
    if revoked || (home_project != project_id && !own_account_wide) {
        return Err(AppError::bad_request(
            "That agent cannot be used on this project",
        ));
    }
    Ok(agent_id.to_string())
}

async fn first_list(pool: &sqlx::SqlitePool, project_id: &str) -> AppResult<String> {
    sqlx::query_scalar::<_, String>(
        "SELECT id FROM lists WHERE project_id = ? ORDER BY CASE WHEN kind = 'normal' THEN 0 ELSE 1 END, position, created_at LIMIT 1",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::bad_request("Project has no lists"))
}

async fn next_position(pool: &sqlx::SqlitePool, list_id: &str) -> AppResult<f64> {
    let value: f64 = sqlx::query_scalar(
        "SELECT CAST(COALESCE(MAX(position), 0) + 1 AS REAL) FROM tasks WHERE list_id = ?",
    )
    .bind(list_id)
    .fetch_one(pool)
    .await?;
    Ok(value)
}

pub async fn create_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(project_id): Path<String>,
    Json(body): Json<CreateTaskRequest>,
) -> AppResult<Json<serde_json::Value>> {
    require_project_access(&state.pool, &project_id, &user).await?;
    let title = body.title.trim();
    if title.is_empty() {
        return Err(AppError::bad_request("Task title is required"));
    }
    let list_id = match body.list_id {
        Some(list_id) => {
            let info = list_info(&state.pool, &list_id).await?;
            if info.1 != project_id {
                return Err(AppError::bad_request("List belongs to another project"));
            }
            list_id
        }
        None => first_list(&state.pool, &project_id).await?,
    };
    let assignee = match body.assignee_id {
        Some(id) => Some(normalize_member_id(&state.pool, &project_id, &id).await?),
        None => None,
    };
    let position = next_position(&state.pool, &list_id).await?;
    let id = short_id("tsk");
    let now = now_iso();

    sqlx::query(
        "INSERT INTO tasks(id, project_id, list_id, title, description, position, assignee_id, created_by, due_date, created_at, updated_at)
         VALUES(?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&project_id)
    .bind(&list_id)
    .bind(title)
    .bind(body.description.trim())
    .bind(position)
    .bind(&assignee)
    .bind(&user.id)
    .bind(&body.due_date)
    .bind(&now)
    .bind(&now)
    .execute(&state.pool)
    .await?;

    add_activity(
        &state.pool,
        &project_id,
        Some(&id),
        "user",
        Some(&user.id),
        &user.display_name,
        "task_created",
        title,
    )
    .await;

    if let Some(assignee_id) = &assignee {
        if assignee_id != &user.id {
            notify_user(
                &state.pool,
                assignee_id,
                "task",
                &format!("Assigned: {title}"),
                &format!("{} assigned you a task.", user.display_name),
                &format!("#/tasks/{id}"),
            )
            .await;
        }
    }

    let task = task_row(&state.pool, &id).await?;
    Ok(Json(json!({ "task": task })))
}

pub async fn get_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let task = task_row(&state.pool, &id).await?;
    require_project_access(&state.pool, &task.project_id, &user).await?;
    let mut comments = sqlx::query_as::<_, Comment>(
        "SELECT id, task_id, author_type, author_id, author_name, body, created_at FROM comments WHERE task_id = ? ORDER BY created_at",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;

    let screenshot_rows = sqlx::query_as::<_, CommentScreenshot>(
        "SELECT cs.id, cs.comment_id, cs.filename, cs.content_type, cs.size_bytes, cs.created_at
         FROM comment_screenshots cs
         JOIN comments c ON c.id = cs.comment_id
         WHERE c.task_id = ?
         ORDER BY cs.created_at",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;

    let mut screenshots_by_comment: std::collections::HashMap<String, Vec<CommentScreenshot>> =
        std::collections::HashMap::new();
    for ss in screenshot_rows {
        screenshots_by_comment
            .entry(ss.comment_id.clone())
            .or_default()
            .push(ss);
    }
    for comment in &mut comments {
        if let Some(ss) = screenshots_by_comment.remove(&comment.id) {
            comment.screenshots = ss;
        }
    }

    let questions = sqlx::query_as::<_, Question>(
        "SELECT id, project_id, task_id, author_type, author_id, author_name, body, status, answer, answered_by, answered_at, created_at FROM questions WHERE task_id = ? ORDER BY created_at",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;
    let activities = sqlx::query_as::<_, crate::models::Activity>(
        "SELECT id, project_id, task_id, actor_type, actor_id, actor_name, action, detail, created_at FROM activities WHERE task_id = ? ORDER BY created_at DESC LIMIT 50",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(json!({
        "task": task,
        "comments": comments,
        "questions": questions,
        "activities": activities,
    })))
}

pub async fn update_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<UpdateTaskRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let existing = task_row(&state.pool, &id).await?;
    require_project_access(&state.pool, &existing.project_id, &user).await?;

    if let Some(title) = &body.title {
        let title = title.trim();
        if title.is_empty() {
            return Err(AppError::bad_request("Task title cannot be empty"));
        }
        sqlx::query("UPDATE tasks SET title = ?, updated_at = ? WHERE id = ?")
            .bind(title)
            .bind(now_iso())
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(description) = &body.description {
        sqlx::query("UPDATE tasks SET description = ?, updated_at = ? WHERE id = ?")
            .bind(description)
            .bind(now_iso())
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(due) = &body.due_date {
        sqlx::query("UPDATE tasks SET due_date = ?, updated_at = ? WHERE id = ?")
            .bind(due.as_deref())
            .bind(now_iso())
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(assignee) = &body.assignee_id {
        let value = match assignee {
            Some(value) if !value.is_empty() => {
                Some(normalize_member_id(&state.pool, &existing.project_id, value).await?)
            }
            _ => None,
        };
        sqlx::query("UPDATE tasks SET assignee_id = ?, updated_at = ? WHERE id = ?")
            .bind(&value)
            .bind(now_iso())
            .bind(&id)
            .execute(&state.pool)
            .await?;
        if let Some(assignee_id) = &value {
            if assignee_id != &user.id {
                notify_user(
                    &state.pool,
                    assignee_id,
                    "task",
                    &format!("Assigned: {}", existing.title),
                    &format!("{} assigned you a task.", user.display_name),
                    &format!("#/tasks/{id}"),
                )
                .await;
            }
        }
    }
    if let Some(agent) = &body.assignee_agent_id {
        let value = match agent {
            Some(value) if !value.is_empty() => {
                Some(normalize_agent_id(&state.pool, &existing.project_id, &user.id, value).await?)
            }
            _ => None,
        };
        sqlx::query("UPDATE tasks SET assignee_agent_id = ?, updated_at = ? WHERE id = ?")
            .bind(&value)
            .bind(now_iso())
            .bind(&id)
            .execute(&state.pool)
            .await?;
    }
    if let Some(list_id) = &body.list_id {
        if list_id != &existing.list_id {
            move_task_internal(
                &state.pool,
                &id,
                list_id,
                "user",
                Some(&user.id),
                &user.display_name,
                Some(&user.id),
            )
            .await?;
        }
    }

    add_activity(
        &state.pool,
        &existing.project_id,
        Some(&id),
        "user",
        Some(&user.id),
        &user.display_name,
        "task_updated",
        &existing.title,
    )
    .await;

    let task = task_row(&state.pool, &id).await?;
    Ok(Json(json!({ "task": task })))
}

pub async fn move_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<MoveTaskRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let existing = task_row(&state.pool, &id).await?;
    require_project_access(&state.pool, &existing.project_id, &user).await?;
    let task = move_task_internal(
        &state.pool,
        &id,
        &body.list_id,
        "user",
        Some(&user.id),
        &user.display_name,
        Some(&user.id),
    )
    .await?;
    Ok(Json(json!({ "task": task })))
}

pub async fn move_task_internal(
    pool: &sqlx::SqlitePool,
    task_id: &str,
    target_list_id: &str,
    actor_type: &str,
    actor_id: Option<&str>,
    actor_name: &str,
    exclude_user_id: Option<&str>,
) -> AppResult<Task> {
    let task = task_row(pool, task_id).await?;
    let current = list_info(pool, &task.list_id).await?;
    let target = list_info(pool, target_list_id).await?;
    if target.1 != task.project_id {
        return Err(AppError::bad_request(
            "Target list belongs to another project",
        ));
    }

    let mut previous_list_id = task.previous_list_id.clone();
    let mut blocked_reason = task.blocked_reason.clone();
    let mut blocked_by = task.blocked_by.clone();

    if target.2 == "blocked" && current.2 != "blocked" {
        previous_list_id = Some(task.list_id.clone());
    }
    if target.2 != "blocked" {
        blocked_reason = None;
        blocked_by = Vec::new();
        previous_list_id = None;
    }

    let position = next_position(pool, target_list_id).await?;
    let blocked_json = serde_json::to_string(&blocked_by).unwrap_or_else(|_| "[]".into());
    sqlx::query(
        "UPDATE tasks SET list_id = ?, position = ?, previous_list_id = ?, blocked_reason = ?, blocked_by = ?, updated_at = ? WHERE id = ?",
    )
    .bind(target_list_id)
    .bind(position)
    .bind(&previous_list_id)
    .bind(&blocked_reason)
    .bind(&blocked_json)
    .bind(now_iso())
    .bind(task_id)
    .execute(pool)
    .await?;

    let target_name: String = sqlx::query_scalar("SELECT name FROM lists WHERE id = ?")
        .bind(target_list_id)
        .fetch_one(pool)
        .await?;

    add_activity(
        pool,
        &task.project_id,
        Some(task_id),
        actor_type,
        actor_id,
        actor_name,
        "task_moved",
        &format!("{} → {}", task.title, target_name),
    )
    .await;

    let mut body = format!("{} moved to {}.", task.title, target_name);
    if target.2 == "blocked" {
        if let Some(reason) = &blocked_reason {
            body = format!("{} is blocked: {}", task.title, reason);
        }
    }
    notify_project(
        pool,
        &task.project_id,
        exclude_user_id,
        "task",
        &format!("Task moved to {target_name}"),
        &body,
        &format!("#/tasks/{task_id}"),
    )
    .await;

    task_row(pool, task_id).await
}

pub async fn delete_task(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> AppResult<Json<serde_json::Value>> {
    let task = task_row(&state.pool, &id).await?;
    let role = require_project_access(&state.pool, &task.project_id, &user).await?;
    if role == "member" && task.created_by.as_deref() != Some(user.id.as_str()) {
        return Err(AppError::forbidden(
            "Only the task creator, project owner or admin can delete this task",
        ));
    }
    sqlx::query("DELETE FROM tasks WHERE id = ?")
        .bind(&id)
        .execute(&state.pool)
        .await?;
    add_activity(
        &state.pool,
        &task.project_id,
        None,
        "user",
        Some(&user.id),
        &user.display_name,
        "task_deleted",
        &task.title,
    )
    .await;
    Ok(Json(json!({ "ok": true })))
}

pub async fn add_comment(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<CreateCommentRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let task = task_row(&state.pool, &id).await?;
    require_project_access(&state.pool, &task.project_id, &user).await?;
    let text = body.body.trim();
    if text.is_empty() {
        return Err(AppError::bad_request("Comment cannot be empty"));
    }
    let comment_id = short_id("cmt");
    sqlx::query(
        "INSERT INTO comments(id, task_id, author_type, author_id, author_name, body, created_at) VALUES(?, ?, 'user', ?, ?, ?, ?)",
    )
    .bind(&comment_id)
    .bind(&id)
    .bind(&user.id)
    .bind(&user.display_name)
    .bind(text)
    .bind(now_iso())
    .execute(&state.pool)
    .await?;

    add_activity(
        &state.pool,
        &task.project_id,
        Some(&id),
        "user",
        Some(&user.id),
        &user.display_name,
        "comment_added",
        &crate::util::truncate(text, 120),
    )
    .await;

    notify_project(
        &state.pool,
        &task.project_id,
        Some(&user.id),
        "task",
        &format!("New comment on {}", task.title),
        &format!(
            "{}: {}",
            user.display_name,
            crate::util::truncate(text, 140)
        ),
        &format!("#/tasks/{id}"),
    )
    .await;

    let comment = sqlx::query_as::<_, Comment>(
        "SELECT id, task_id, author_type, author_id, author_name, body, created_at FROM comments WHERE id = ?",
    )
    .bind(&comment_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({ "comment": comment })))
}

pub async fn ask_question(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<CreateQuestionRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let task = task_row(&state.pool, &id).await?;
    require_project_access(&state.pool, &task.project_id, &user).await?;
    let text = body.body.trim();
    if text.is_empty() {
        return Err(AppError::bad_request("Question cannot be empty"));
    }
    let question_id = short_id("qst");
    sqlx::query(
        "INSERT INTO questions(id, project_id, task_id, author_type, author_id, author_name, body, status, created_at)
         VALUES(?, ?, ?, 'user', ?, ?, ?, 'open', ?)",
    )
    .bind(&question_id)
    .bind(&task.project_id)
    .bind(&id)
    .bind(&user.id)
    .bind(&user.display_name)
    .bind(text)
    .bind(now_iso())
    .execute(&state.pool)
    .await?;

    add_activity(
        &state.pool,
        &task.project_id,
        Some(&id),
        "user",
        Some(&user.id),
        &user.display_name,
        "question_asked",
        &crate::util::truncate(text, 120),
    )
    .await;

    notify_project(
        &state.pool,
        &task.project_id,
        Some(&user.id),
        "question",
        &format!("Question on {}", task.title),
        text,
        &format!("#/tasks/{id}"),
    )
    .await;

    let question = sqlx::query_as::<_, Question>(
        "SELECT id, project_id, task_id, author_type, author_id, author_name, body, status, answer, answered_by, answered_at, created_at FROM questions WHERE id = ?",
    )
    .bind(&question_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({ "question": question })))
}

#[derive(Debug, Deserialize)]
pub struct OpencodeQuestionRequest {
    pub session_id: String,
    pub question: String,
    pub project_id: Option<String>,
}

pub async fn ask_question_opencode(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<OpencodeQuestionRequest>,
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

    let (agent_id, project_id, _owner_id, agent_name) =
        if let Some((id, project_id, owner_id, name)) =
            sqlx::query_as::<_, (String, String, Option<String>, String)>(
                "SELECT a.id, a.project_id, a.created_by, a.name
             FROM agents a WHERE a.token_hash = ? AND a.revoked = 0",
            )
            .bind(&hash)
            .fetch_optional(&state.pool)
            .await?
        {
            (id, project_id, owner_id, name)
        } else if let Some((id, user_id, name)) = sqlx::query_as::<_, (String, String, String)>(
            "SELECT id, user_id, name FROM workspace_agents WHERE token_hash = ? AND revoked = 0",
        )
        .bind(&hash)
        .fetch_optional(&state.pool)
        .await?
        {
            let pid = body
                .project_id
                .ok_or_else(|| AppError::bad_request("project_id required for workspace token"))?;
            (id, pid, Some(user_id), name)
        } else {
            return Err(AppError::unauthorized("Invalid agent token"));
        };

    let question_text = body.question.trim();
    if question_text.is_empty() {
        return Err(AppError::bad_request("Question cannot be empty"));
    }

    let question_id = short_id("qst");
    let now = now_iso();

    sqlx::query(
        "INSERT INTO questions(id, project_id, task_id, author_type, author_id, author_name, body, status, created_at)
         VALUES(?, ?, NULL, 'agent', ?, ?, ?, 'open', ?)",
    )
    .bind(&question_id)
    .bind(&project_id)
    .bind(&agent_id)
    .bind(&agent_name)
    .bind(question_text)
    .bind(&now)
    .execute(&state.pool)
    .await?;

    add_activity(
        &state.pool,
        &project_id,
        None,
        "agent",
        Some(&agent_id),
        &agent_name,
        "question_asked",
        &crate::util::truncate(question_text, 120),
    )
    .await;

    notify_project(
        &state.pool,
        &project_id,
        None,
        "question",
        &format!("Question from {}", agent_name),
        question_text,
        &format!("#/projects/{project_id}"),
    )
    .await;

    let question = sqlx::query_as::<_, Question>(
        "SELECT id, project_id, task_id, author_type, author_id, author_name, body, status, answer, answered_by, answered_at, created_at FROM questions WHERE id = ?",
    )
    .bind(&question_id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({ "question": question })))
}

pub async fn list_questions(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Query(params): Query<HashMap<String, String>>,
) -> AppResult<Json<serde_json::Value>> {
    let status = params
        .get("status")
        .cloned()
        .unwrap_or_else(|| "open".to_string());
    let project_filter = params.get("project_id").cloned();

    let rows = sqlx::query_as::<_, QuestionWithTask>(
        r#"SELECT q.id, q.project_id, p.name AS project_name, q.task_id, t.title AS task_title,
                  q.author_type, q.author_name, q.body, q.status, q.answer, q.answered_by,
                  q.answered_at, q.created_at
           FROM questions q
           JOIN projects p ON p.id = q.project_id
           JOIN tasks t ON t.id = q.task_id
           WHERE q.status = ?
             AND (? IS NULL OR q.project_id = ?)
             AND (
               ? = 'admin' OR p.owner_id = ?
               OR EXISTS(SELECT 1 FROM project_members pm WHERE pm.project_id = p.id AND pm.user_id = ?)
             )
           ORDER BY q.created_at DESC LIMIT 200"#,
    )
    .bind(&status)
    .bind(&project_filter)
    .bind(&project_filter)
    .bind(&user.role)
    .bind(&user.id)
    .bind(&user.id)
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(json!({ "questions": rows })))
}

pub async fn answer_question(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(body): Json<AnswerQuestionRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let question = sqlx::query_as::<_, Question>(
        "SELECT id, project_id, task_id, author_type, author_id, author_name, body, status, answer, answered_by, answered_at, created_at FROM questions WHERE id = ?",
    )
    .bind(&id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Question not found"))?;
    require_project_access(&state.pool, &question.project_id, &user).await?;
    if question.status == "answered" {
        return Err(AppError::conflict(
            "This question has already been answered",
        ));
    }
    let answer = body.answer.trim();
    if answer.is_empty() {
        return Err(AppError::bad_request("Answer cannot be empty"));
    }

    sqlx::query(
        "UPDATE questions SET status = 'answered', answer = ?, answered_by = ?, answered_at = ? WHERE id = ?",
    )
    .bind(answer)
    .bind(&user.display_name)
    .bind(now_iso())
    .bind(&id)
    .execute(&state.pool)
    .await?;

    let task_title: Option<String> = sqlx::query_scalar("SELECT title FROM tasks WHERE id = ?")
        .bind(&question.task_id)
        .fetch_optional(&state.pool)
        .await?;

    add_activity(
        &state.pool,
        &question.project_id,
        Some(&question.task_id),
        "user",
        Some(&user.id),
        &user.display_name,
        "question_answered",
        &crate::util::truncate(answer, 120),
    )
    .await;

    if question.author_type == "user" {
        if let Some(author_id) = &question.author_id {
            notify_user(
                &state.pool,
                author_id,
                "question",
                "Your question was answered",
                &format!("{}: {}", question.author_name, answer),
                &format!("#/tasks/{}", question.task_id),
            )
            .await;
        }
    } else if let Some(author_id) = &question.author_id {
        let owner: Option<String> =
            sqlx::query_scalar("SELECT created_by FROM agents WHERE id = ?")
                .bind(author_id)
                .fetch_optional(&state.pool)
                .await?;
        if let Some(owner_id) = owner {
            notify_user(
                &state.pool,
                &owner_id,
                "question",
                "Agent question answered",
                &format!(
                    "{} answered {} on {}: {}",
                    user.display_name,
                    question.author_name,
                    task_title.unwrap_or_else(|| "a task".into()),
                    answer
                ),
                &format!("#/tasks/{}", question.task_id),
            )
            .await;
        }
    }

    let updated = sqlx::query_as::<_, Question>(
        "SELECT id, project_id, task_id, author_type, author_id, author_name, body, status, answer, answered_by, answered_at, created_at FROM questions WHERE id = ?",
    )
    .bind(&id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(json!({ "question": updated })))
}

pub async fn upload_comment_screenshots(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(comment_id): Path<String>,
    mut multipart: axum::extract::Multipart,
) -> AppResult<Json<serde_json::Value>> {
    let comment = sqlx::query(
        "SELECT c.id, c.task_id, c.author_type, c.author_id, c.author_name, c.body, c.created_at, t.project_id
         FROM comments c JOIN tasks t ON t.id = c.task_id WHERE c.id = ?",
    )
    .bind(&comment_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Comment not found"))?;

    let project_id: String = comment.get("project_id");
    require_project_access(&state.pool, &project_id, &user).await?;

    let mut uploaded = Vec::new();
    let storage_dir = std::path::Path::new("storage/screenshots");
    std::fs::create_dir_all(storage_dir)?;

    while let Some(field) = multipart.next_field().await? {
        let name = field.name().unwrap_or("").to_string();
        if !name.starts_with("screenshot") {
            continue;
        }
        let filename = field.file_name().unwrap_or("screenshot.png").to_string();
        let content_type = field.content_type().unwrap_or("image/png").to_string();
        let data = field.bytes().await?;
        let size = data.len() as i64;

        if size > 10_000_000 {
            return Err(AppError::bad_request("Screenshot too large (max 10MB)"));
        }

        let allowed = ["image/png", "image/jpeg", "image/webp", "image/gif"];
        if !allowed.contains(&content_type.as_str()) {
            return Err(AppError::bad_request("Invalid image type"));
        }

        let id = short_id("scr");
        let ext = match content_type.as_str() {
            "image/png" => "png",
            "image/jpeg" => "jpg",
            "image/webp" => "webp",
            "image/gif" => "gif",
            _ => "png",
        };
        let stored_name = format!("{}.{}", id, ext);
        let path = storage_dir.join(&stored_name);
        std::fs::write(&path, &data)?;

        sqlx::query(
            "INSERT INTO comment_screenshots(id, comment_id, filename, content_type, size_bytes, created_at) VALUES(?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&comment_id)
        .bind(&filename)
        .bind(&content_type)
        .bind(size)
        .bind(now_iso())
        .execute(&state.pool)
        .await?;

        uploaded.push(json!({
            "id": id,
            "filename": filename,
            "content_type": content_type,
            "size_bytes": size,
            "url": format!("/api/screenshots/{}/{}", comment_id, stored_name),
        }));
    }

    Ok(Json(json!({ "screenshots": uploaded })))
}

pub async fn serve_comment_screenshot(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path((comment_id, filename)): Path<(String, String)>,
) -> AppResult<axum::response::Response> {
    let comment = sqlx::query(
        "SELECT c.id, c.task_id, c.author_type, c.author_id, c.author_name, c.body, c.created_at, t.project_id
         FROM comments c JOIN tasks t ON t.id = c.task_id WHERE c.id = ?",
    )
    .bind(&comment_id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::not_found("Comment not found"))?;

    let project_id: String = comment.get("project_id");
    require_project_access(&state.pool, &project_id, &user).await?;

    let path = std::path::Path::new("storage/screenshots").join(&filename);
    if !path.exists() {
        return Err(AppError::not_found("Screenshot not found"));
    }

    let data = std::fs::read(&path)?;
    let content_type = sqlx::query_scalar::<_, String>(
        "SELECT content_type FROM comment_screenshots WHERE comment_id = ? AND filename LIKE ?",
    )
    .bind(&comment_id)
    .bind(format!("%{}", filename.split('.').last().unwrap_or("png")))
    .fetch_optional(&state.pool)
    .await?
    .unwrap_or_else(|| "image/png".to_string());

    Ok(axum::response::Response::builder()
        .header("Content-Type", content_type)
        .header("Cache-Control", "public, max-age=31536000, immutable")
        .body(axum::body::Body::from(data))?)
}
