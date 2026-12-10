use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use base64::Engine;
use serde_json::{json, Value};

use crate::api::tasks::{move_task_internal, task_row, tasks_for_project};
use crate::auth::token_hash;
use crate::db::get_setting;
use crate::error::{AppError, AppResult};
use crate::models::{AgentIdentity, AgentPermissions, Comment, Question, Task};
use crate::notify::{add_activity, notify_project};
use crate::state::AppState;
use crate::util::{now_iso, short_id};

const INSTRUCTIONS: &str = r#"You are connected to a self-hosted Agent Tasks board.

Workflow:
1. Call `list_projects` to see the projects this token can access.
2. Call `next_task` with a `project_id` to get and claim the next available task. Omit `project_id` to pick the next task across all your projects.
3. Do the work in the current repository/project. Add short progress comments with `add_comment`.
4. If you need a human decision, call `ask_question`, then `block_task` with the reason (and optionally blocked_by task IDs). Then stop and wait. The human answers in the web board; call `list_questions` later to read the answer.
5. Use `unblock_task` when the blocker is resolved, or `complete_task` when the work is finished. Add a final summary comment.
6. Never move someone else's active task without checking. Prefer tasks in the Backlog.
7. A workspace token can access several projects; pass `project_id` to every project-specific tool. A project token only works with its one project and your permissions may be restricted.

Task lists have kinds: normal, blocked, done. The board automatically stores the previous list when blocking. Questions answered by humans are returned by `list_questions` with status `answered`."#;

pub async fn handle(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<Value>,
) -> Response {
    let agent = match authenticate(&state, &headers).await {
        Ok(agent) => agent,
        Err(err) => return err.into_response(),
    };

    let id = request.get("id").cloned();
    let method = request
        .get("method")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let params = request.get("params").cloned().unwrap_or_else(|| json!({}));

    if id.is_none() {
        // JSON-RPC notification, including notifications/initialized and cancelled.
        return StatusCode::ACCEPTED.into_response();
    }
    let id = id.unwrap();

    let result = match method.as_str() {
        "initialize" => {
            let version = params
                .get("protocolVersion")
                .and_then(|v| v.as_str())
                .unwrap_or("2025-06-18");
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": {
                    "name": "agent-tasks",
                    "version": env!("CARGO_PKG_VERSION"),
                },
                "instructions": INSTRUCTIONS,
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tool_definitions() })),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match dispatch(&state, &agent, name, &args).await {
                Ok(value) => Ok(json!({
                    "content": [{ "type": "text", "text": serde_json::to_string_pretty(&value).unwrap_or_default() }],
                    "isError": false,
                })),
                Err(err) => Ok(json!({
                    "content": [{ "type": "text", "text": err.message }],
                    "isError": true,
                })),
            }
        }
        "prompts/list" => Ok(json!({ "prompts": [] })),
        "resources/list" => Ok(json!({ "resources": [] })),
        "resources/templates/list" => Ok(json!({ "resourceTemplates": [] })),
        other => Err(AppError::new(
            StatusCode::OK,
            format!("Method not found: {other}"),
        )),
    };

    match result {
        Ok(value) => Json(json!({ "jsonrpc": "2.0", "id": id, "result": value })).into_response(),
        Err(err) => Json(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": err.message }
        }))
        .into_response(),
    }
}

pub async fn handle_get() -> Response {
    (
        StatusCode::METHOD_NOT_ALLOWED,
        [("allow", "POST")],
        "This MCP endpoint uses Streamable HTTP POST.",
    )
        .into_response()
}

#[derive(Debug, sqlx::FromRow)]
struct ProjectAgentRow {
    id: String,
    project_id: String,
    project_name: String,
    name: String,
    owner_id: Option<String>,
    permissions: String,
    revoked: bool,
    role: String,
}

#[derive(Debug, sqlx::FromRow)]
struct WorkspaceAgentRow {
    id: String,
    user_id: String,
    name: String,
    permissions: String,
    revoked: bool,
    role: String,
}

async fn authenticate(state: &AppState, headers: &HeaderMap) -> AppResult<AgentIdentity> {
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

    if let Some(agent) = sqlx::query_as::<_, ProjectAgentRow>(
        r#"SELECT a.id, a.project_id, p.name AS project_name, a.name,
                  a.created_by AS owner_id, a.permissions, a.revoked,
                  COALESCE(u.role, 'user') AS role
           FROM agents a
           JOIN projects p ON p.id = a.project_id
           LEFT JOIN users u ON u.id = a.created_by
           WHERE a.token_hash = ?"#,
    )
    .bind(&hash)
    .fetch_optional(&state.pool)
    .await?
    {
        if agent.revoked {
            return Err(AppError::forbidden("This agent token has been revoked"));
        }

        let _ = sqlx::query("UPDATE agents SET last_used_at = ? WHERE id = ?")
            .bind(now_iso())
            .bind(&agent.id)
            .execute(&state.pool)
            .await;

        return Ok(AgentIdentity {
            id: agent.id,
            project_id: agent.project_id,
            project_name: agent.project_name,
            name: agent.name,
            owner_id: agent.owner_id,
            permissions: agent.permissions,
            revoked: agent.revoked,
            kind: "project".to_string(),
            is_admin: agent.role == "admin",
        });
    }

    let agent = sqlx::query_as::<_, WorkspaceAgentRow>(
        r#"SELECT w.id, w.user_id, w.name, w.permissions, w.revoked, u.role
           FROM workspace_agents w JOIN users u ON u.id = w.user_id
           WHERE w.token_hash = ?"#,
    )
    .bind(&hash)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::unauthorized("Invalid agent token"))?;

    if agent.revoked {
        return Err(AppError::forbidden("This agent token has been revoked"));
    }

    let _ = sqlx::query("UPDATE workspace_agents SET last_used_at = ? WHERE id = ?")
        .bind(now_iso())
        .bind(&agent.id)
        .execute(&state.pool)
        .await;

    Ok(AgentIdentity {
        id: agent.id,
        project_id: String::new(),
        project_name: String::new(),
        name: agent.name,
        owner_id: Some(agent.user_id),
        permissions: agent.permissions,
        revoked: agent.revoked,
        kind: "workspace".to_string(),
        is_admin: agent.role == "admin",
    })
}

fn tool(name: &str, description: &str, schema: Value) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": schema,
    })
}

fn obj(properties: Value, required: Value) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

fn tool_definitions() -> Vec<Value> {
    let mut tools = vec![
        tool(
            "list_projects",
            "List every project this token can access, with task and question counts.",
            obj(json!({}), json!([])),
        ),
        tool(
            "project_info",
            "Show the project, its lists, members and your permissions.",
            obj(json!({}), json!([])),
        ),
        tool(
            "list_tasks",
            "List tasks in your project, optionally filtered by list kind or assignment.",
            obj(
                json!({
                    "list_id": { "type": "string" },
                    "kind": { "type": "string", "enum": ["normal", "blocked", "done", "all"] },
                    "assigned_to_me": { "type": "boolean" },
                    "with_questions": { "type": "boolean" }
                }),
                json!([]),
            ),
        ),
        tool(
            "get_task",
            "Read a task with its comments, questions and recent activity.",
            obj(json!({ "task_id": { "type": "string" } }), json!(["task_id"])),
        ),
        tool(
            "next_task",
            "Pick the next available Backlog task and optionally claim it (moves it to In Progress and assigns you).",
            obj(
                json!({ "claim": { "type": "boolean", "description": "Defaults to true" } }),
                json!([]),
            ),
        ),
        tool(
            "claim_task",
            "Claim a specific task: assign it to you and move it to In Progress.",
            obj(json!({ "task_id": { "type": "string" } }), json!(["task_id"])),
        ),
        tool(
            "move_task",
            "Move a task to a list by id or name. Moving to the blocked list preserves the previous list.",
            obj(
                json!({
                    "task_id": { "type": "string" },
                    "list_id": { "type": "string" },
                    "list_name": { "type": "string" }
                }),
                json!(["task_id"]),
            ),
        ),
        tool(
            "block_task",
            "Move a task to the Blocked list and record the reason and optional blockers.",
            obj(
                json!({
                    "task_id": { "type": "string" },
                    "reason": { "type": "string" },
                    "blocked_by": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Task IDs or short descriptions of what blocks this task"
                    }
                }),
                json!(["task_id", "reason"]),
            ),
        ),
        tool(
            "unblock_task",
            "Move a blocked task back to its previous list, or to a given list.",
            obj(
                json!({
                    "task_id": { "type": "string" },
                    "list_id": { "type": "string" },
                    "list_name": { "type": "string" }
                }),
                json!(["task_id"]),
            ),
        ),
        tool(
            "complete_task",
            "Move a task to the Done list.",
            obj(json!({ "task_id": { "type": "string" } }), json!(["task_id"])),
        ),
        tool(
            "update_task",
            "Update a task title, description or due date.",
            obj(
                json!({
                    "task_id": { "type": "string" },
                    "title": { "type": "string" },
                    "description": { "type": "string" },
                    "due_date": { "type": "string" }
                }),
                json!(["task_id"]),
            ),
        ),
        tool(
            "add_comment",
            "Add a comment/progress note to a task. Optionally attach screenshots as base64-encoded images.",
            obj(
                json!({
                    "task_id": { "type": "string" },
                    "body": { "type": "string" },
                    "screenshots": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "filename": { "type": "string" },
                                "content_type": { "type": "string", "enum": ["image/png", "image/jpeg", "image/webp", "image/gif"] },
                                "data": { "type": "string", "description": "Base64-encoded image data" }
                            },
                            "required": ["filename", "content_type", "data"]
                        }
                    }
                }),
                json!(["task_id", "body"]),
            ),
        ),
        tool(
            "ask_question",
            "Ask the human a question on a task. Then block the task and stop.",
            obj(
                json!({
                    "task_id": { "type": "string" },
                    "body": { "type": "string" }
                }),
                json!(["task_id", "body"]),
            ),
        ),
        tool(
            "list_questions",
            "List questions in your project, including human answers.",
            obj(
                json!({
                    "task_id": { "type": "string" },
                    "status": { "type": "string", "enum": ["open", "answered", "all"] }
                }),
                json!([]),
            ),
        ),
        tool(
            "create_task",
            "Create a new task in Backlog or a specified list (requires permission).",
            obj(
                json!({
                    "title": { "type": "string" },
                    "description": { "type": "string" },
                    "list_id": { "type": "string" }
                }),
                json!(["title"]),
            ),
        ),
        tool(
            "list_lists",
            "List the board columns/lists with their kinds.",
            obj(json!({}), json!([])),
        ),
        tool(
            "delete_task",
            "Delete a task (requires the delete permission).",
            obj(json!({ "task_id": { "type": "string" } }), json!(["task_id"])),
        ),
    ];

    // Every project-specific tool accepts an optional project id. Workspace
    // tokens must pass it when they can access more than one project.
    for item in &mut tools {
        if item["name"] == "list_projects" {
            continue;
        }
        if let Some(properties) = item["inputSchema"]["properties"].as_object_mut() {
            properties.insert(
                "project_id".to_string(),
                json!({
                    "type": "string",
                    "description": "Project id from list_projects. Optional for single-project tokens; required when the token can access several projects."
                }),
            );
        }
    }

    tools
}

fn arg<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(|v| v.as_str())
}

fn need(condition: bool, message: &str) -> AppResult<()> {
    if condition {
        Ok(())
    } else {
        Err(AppError::forbidden(message))
    }
}

async fn ensure_task(
    pool: &sqlx::SqlitePool,
    agent: &AgentIdentity,
    task_id: &str,
) -> AppResult<Task> {
    let task = task_row(pool, task_id).await?;
    if task.project_id != agent.project_id {
        return Err(AppError::not_found("Task not found in your project"));
    }
    Ok(task)
}

async fn lists(pool: &sqlx::SqlitePool, project_id: &str) -> AppResult<Vec<crate::models::List>> {
    Ok(sqlx::query_as::<_, crate::models::List>(
        "SELECT id, project_id, name, position, kind, created_at FROM lists WHERE project_id = ? ORDER BY position, created_at",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?)
}

async fn find_list(
    pool: &sqlx::SqlitePool,
    project_id: &str,
    id: Option<&str>,
    name: Option<&str>,
    kind: Option<&str>,
) -> AppResult<String> {
    let all = lists(pool, project_id).await?;
    if let Some(id) = id {
        return all
            .iter()
            .find(|l| l.id == id)
            .map(|l| l.id.clone())
            .ok_or_else(|| AppError::not_found("List not found"));
    }
    if let Some(name) = name {
        return all
            .iter()
            .find(|l| l.name.eq_ignore_ascii_case(name))
            .map(|l| l.id.clone())
            .ok_or_else(|| AppError::not_found("List not found"));
    }
    if let Some(kind) = kind {
        return all
            .iter()
            .find(|l| l.kind == kind)
            .map(|l| l.id.clone())
            .ok_or_else(|| AppError::not_found(format!("No list of kind {kind}")));
    }
    Err(AppError::bad_request(
        "list_id, list_name or list kind is required",
    ))
}

async fn in_progress_list(
    pool: &sqlx::SqlitePool,
    project_id: &str,
    current: &str,
) -> AppResult<String> {
    let all = lists(pool, project_id).await?;
    if let Some(list) = all
        .iter()
        .find(|l| l.kind == "normal" && l.name.eq_ignore_ascii_case("in progress"))
    {
        return Ok(list.id.clone());
    }
    all.iter()
        .find(|l| l.kind == "normal" && l.id != current)
        .or_else(|| all.iter().find(|l| l.kind == "normal"))
        .map(|l| l.id.clone())
        .ok_or_else(|| AppError::bad_request("Project has no normal list"))
}

async fn claim(pool: &sqlx::SqlitePool, agent: &AgentIdentity, task: &Task) -> AppResult<Value> {
    let perms = agent.perms();
    need(perms.move_tasks, "Your token does not allow moving tasks")?;
    sqlx::query("UPDATE tasks SET assignee_agent_id = ?, updated_at = ? WHERE id = ?")
        .bind(&agent.id)
        .bind(now_iso())
        .bind(&task.id)
        .execute(pool)
        .await?;
    let target = in_progress_list(pool, &agent.project_id, &task.list_id).await?;
    let moved = move_task_internal(
        pool,
        &task.id,
        &target,
        "agent",
        Some(&agent.id),
        &agent.name,
        None,
    )
    .await?;
    add_activity(
        pool,
        &agent.project_id,
        Some(&task.id),
        "agent",
        Some(&agent.id),
        &agent.name,
        "task_claimed",
        &task.title,
    )
    .await;
    task_json(pool, &moved).await
}

async fn task_json(pool: &sqlx::SqlitePool, task: &Task) -> AppResult<Value> {
    let list_name: Option<String> = sqlx::query_scalar("SELECT name FROM lists WHERE id = ?")
        .bind(&task.list_id)
        .fetch_optional(pool)
        .await?;
    Ok(json!({
        "id": task.id,
        "title": task.title,
        "description": task.description,
        "list_id": task.list_id,
        "list_name": list_name,
        "blocked_reason": task.blocked_reason,
        "blocked_by": task.blocked_by,
        "assignee_id": task.assignee_id,
        "assignee_agent_id": task.assignee_agent_id,
        "assignee_name": task.assignee_name,
        "assignee_agent_name": task.assignee_agent_name,
        "due_date": task.due_date,
        "open_questions": task.open_question_count,
        "updated_at": task.updated_at,
    }))
}

#[derive(Debug, Clone)]
struct ProjectRef {
    id: String,
    name: String,
}

async fn accessible_projects(
    pool: &sqlx::SqlitePool,
    user_id: &str,
    is_admin: bool,
) -> AppResult<Vec<ProjectRef>> {
    let _ = is_admin;
    let rows = sqlx::query_as::<_, (String, String)>(
        r#"SELECT p.id, p.name FROM projects p
           WHERE p.owner_id = ?
              OR EXISTS (SELECT 1 FROM project_members pm
                         WHERE pm.project_id = p.id AND pm.user_id = ?)
           ORDER BY p.created_at"#,
    )
    .bind(user_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name)| ProjectRef { id, name })
        .collect())
}

async fn resolve_project(
    pool: &sqlx::SqlitePool,
    agent: &AgentIdentity,
    args: &Value,
) -> AppResult<(String, String)> {
    let requested = arg(args, "project_id");

    let restricted_project =
        agent.kind == "project" && (agent.perms().restricted || agent.owner_id.is_none());

    if restricted_project {
        if let Some(id) = requested {
            if id != agent.project_id {
                return Err(AppError::not_found("Project not found or not accessible"));
            }
        }
        return Ok((agent.project_id.clone(), agent.project_name.clone()));
    }

    let user_id = agent
        .owner_id
        .as_deref()
        .ok_or_else(|| AppError::forbidden("This token is not linked to a user"))?;
    let projects = accessible_projects(pool, user_id, agent.is_admin).await?;
    if projects.is_empty() {
        return Err(AppError::forbidden(
            "This token cannot access any projects. Ask an administrator for project access.",
        ));
    }

    if let Some(id) = requested {
        return projects
            .into_iter()
            .find(|project| project.id == id)
            .map(|project| (project.id, project.name))
            .ok_or_else(|| AppError::not_found("Project not found or not accessible"));
    }

    // A project agent works on the board its latest OpenCode session was
    // assigned to, so switching projects from one client keeps working even
    // for plugins that do not send project_id yet.
    if agent.kind == "project" {
        let latest_session_project: Option<String> = sqlx::query_scalar(
            "SELECT project_id FROM agent_sessions
             WHERE agent_kind = 'project' AND agent_id = ?
             ORDER BY updated_at DESC LIMIT 1",
        )
        .bind(&agent.id)
        .fetch_optional(pool)
        .await?;
        if let Some(session_project) = latest_session_project {
            if let Some(found) = projects
                .iter()
                .find(|project| project.id == session_project)
            {
                return Ok((found.id.clone(), found.name.clone()));
            }
        }
        if let Some(home) = projects
            .iter()
            .find(|project| project.id == agent.project_id)
        {
            return Ok((home.id.clone(), home.name.clone()));
        }
        return Ok((agent.project_id.clone(), agent.project_name.clone()));
    }

    if projects.len() == 1 {
        let project = projects.into_iter().next().unwrap();
        return Ok((project.id, project.name));
    }

    Err(AppError::bad_request(
        "This token can access multiple projects. Call list_projects, then pass project_id to this tool.",
    ))
}

async fn list_projects_value(pool: &sqlx::SqlitePool, agent: &AgentIdentity) -> AppResult<Value> {
    if agent.kind == "project" && (agent.perms().restricted || agent.owner_id.is_none()) {
        let task_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tasks WHERE project_id = ?")
            .bind(&agent.project_id)
            .fetch_one(pool)
            .await?;
        let open_questions: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM questions WHERE project_id = ? AND status = 'open'",
        )
        .bind(&agent.project_id)
        .fetch_one(pool)
        .await?;
        return Ok(json!({
            "projects": [{
                "id": agent.project_id,
                "name": agent.project_name,
                "description": "",
                "role": "agent",
                "task_count": task_count,
                "open_questions": open_questions,
            }]
        }));
    }

    let user_id = agent
        .owner_id
        .as_deref()
        .ok_or_else(|| AppError::forbidden("This token is not linked to a user"))?;
    let rows = sqlx::query_as::<_, (String, String, String, String, i64, i64)>(
        r#"SELECT p.id, p.name, p.description,
                  CASE WHEN p.owner_id = ? THEN 'owner'
                       WHEN ? = 1 THEN 'admin'
                       ELSE COALESCE((SELECT pm.role FROM project_members pm
                                      WHERE pm.project_id = p.id AND pm.user_id = ?), 'member')
                  END AS role,
                  (SELECT COUNT(*) FROM tasks t WHERE t.project_id = p.id) AS task_count,
                  (SELECT COUNT(*) FROM questions q WHERE q.project_id = p.id AND q.status = 'open') AS open_questions
           FROM projects p
           WHERE p.owner_id = ?
              OR EXISTS (SELECT 1 FROM project_members pm
                         WHERE pm.project_id = p.id AND pm.user_id = ?)
           ORDER BY p.created_at"#,
    )
    .bind(user_id)
    .bind(agent.is_admin)
    .bind(user_id)
    .bind(user_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(json!({
        "projects": rows.into_iter().map(|(id, name, description, role, task_count, open_questions)| json!({
            "id": id,
            "name": name,
            "description": description,
            "role": role,
            "task_count": task_count,
            "open_questions": open_questions,
        })).collect::<Vec<_>>()
    }))
}

async fn next_task_for_project(
    state: &AppState,
    agent: &AgentIdentity,
    args: &Value,
) -> AppResult<Value> {
    let pool = &state.pool;
    let perms = agent.perms();
    need(perms.read, "Your token does not allow reading")?;
    let all_lists = lists(pool, &agent.project_id).await?;
    let normal: std::collections::HashSet<String> = all_lists
        .iter()
        .filter(|l| l.kind == "normal")
        .map(|l| l.id.clone())
        .collect();
    let mut tasks = tasks_for_project(pool, &agent.project_id).await?;
    tasks.retain(|t| {
        normal.contains(&t.list_id)
            && (t.assignee_agent_id.is_none()
                || t.assignee_agent_id.as_deref() == Some(agent.id.as_str()))
    });
    // Prefer earlier lists (Backlog), then position.
    tasks.sort_by(|a, b| {
        let a_pos = all_lists
            .iter()
            .position(|l| l.id == a.list_id)
            .unwrap_or(0);
        let b_pos = all_lists
            .iter()
            .position(|l| l.id == b.list_id)
            .unwrap_or(0);
        a_pos.cmp(&b_pos).then(a.position.total_cmp(&b.position))
    });
    let Some(task) = tasks.into_iter().next() else {
        return Ok(json!({ "task": null, "message": "No available tasks in normal lists." }));
    };
    let claim_it = args.get("claim").and_then(|v| v.as_bool()).unwrap_or(true);
    if claim_it {
        let value = claim(pool, agent, &task).await?;
        Ok(
            json!({ "task": value, "claimed": true, "project_id": agent.project_id, "project_name": agent.project_name }),
        )
    } else {
        Ok(
            json!({ "task": task_json(pool, &task).await?, "claimed": false, "project_id": agent.project_id, "project_name": agent.project_name }),
        )
    }
}

async fn next_task_any_project(
    state: &AppState,
    agent: &AgentIdentity,
    args: &Value,
) -> AppResult<Value> {
    let user_id = agent
        .owner_id
        .as_deref()
        .ok_or_else(|| AppError::forbidden("This token is not linked to a user"))?;
    let projects = accessible_projects(&state.pool, user_id, agent.is_admin).await?;
    if projects.is_empty() {
        return Err(AppError::forbidden(
            "This token cannot access any projects. Ask an administrator for project access.",
        ));
    }
    for project in projects {
        let mut scoped = agent.clone();
        scoped.project_id = project.id;
        scoped.project_name = project.name;
        let result = next_task_for_project(state, &scoped, args).await?;
        if result
            .get("task")
            .map(|task| !task.is_null())
            .unwrap_or(false)
        {
            return Ok(result);
        }
    }
    Ok(json!({ "task": null, "message": "No available tasks in any accessible project." }))
}

async fn dispatch(
    state: &AppState,
    agent: &AgentIdentity,
    name: &str,
    args: &Value,
) -> AppResult<Value> {
    let pool = &state.pool;
    let perms = agent.perms();

    if name == "list_projects" {
        need(perms.read, "Your token does not allow reading")?;
        return list_projects_value(pool, agent).await;
    }

    if agent.kind == "workspace" && name == "next_task" && arg(args, "project_id").is_none() {
        return next_task_any_project(state, agent, args).await;
    }

    if agent.kind == "workspace" && name == "project_info" && arg(args, "project_id").is_none() {
        need(perms.read, "Your token does not allow reading")?;
        let projects = list_projects_value(pool, agent).await?;
        return Ok(json!({
            "agent": agent.name,
            "permissions": perms,
            "projects": projects["projects"],
            "message": "Pass project_id to project_info or any other tool to work in a specific project.",
        }));
    }

    let (project_id, project_name) = resolve_project(pool, agent, args).await?;
    let scoped = AgentIdentity {
        project_id,
        project_name,
        ..agent.clone()
    };
    let agent = &scoped;

    match name {
        "project_info" => {
            need(perms.read, "Your token does not allow reading")?;
            let lists = lists(pool, &agent.project_id).await?;
            let members = sqlx::query_as::<_, (String, String, String)>(
                r#"SELECT u.id, u.username, u.display_name FROM users u
                   WHERE u.id = (SELECT owner_id FROM projects WHERE id = ?)
                      OR u.id IN (SELECT user_id FROM project_members WHERE project_id = ?)"#,
            )
            .bind(&agent.project_id)
            .bind(&agent.project_id)
            .fetch_all(pool)
            .await?;
            Ok(json!({
                "project": { "id": agent.project_id, "name": agent.project_name },
                "agent": agent.name,
                "permissions": perms,
                "lists": lists.iter().map(|l| json!({"id": l.id, "name": l.name, "kind": l.kind})).collect::<Vec<_>>(),
                "members": members.iter().map(|m| json!({"id": m.0, "username": m.1, "display_name": m.2})).collect::<Vec<_>>(),
            }))
        }
        "list_lists" => {
            need(perms.read, "Your token does not allow reading")?;
            let lists = lists(pool, &agent.project_id).await?;
            Ok(json!({ "lists": lists }))
        }
        "list_tasks" => {
            need(perms.read, "Your token does not allow reading")?;
            let all_lists = lists(pool, &agent.project_id).await?;
            let list_names: std::collections::HashMap<String, (String, String)> = all_lists
                .iter()
                .map(|l| (l.id.clone(), (l.name.clone(), l.kind.clone())))
                .collect();
            let mut tasks = tasks_for_project(pool, &agent.project_id).await?;
            if let Some(list_id) = arg(args, "list_id") {
                tasks.retain(|t| t.list_id == list_id);
            }
            if let Some(kind) = arg(args, "kind") {
                if kind != "all" {
                    tasks.retain(|t| {
                        list_names
                            .get(&t.list_id)
                            .map(|(_, k)| k == kind)
                            .unwrap_or(false)
                    });
                }
            }
            if args
                .get("assigned_to_me")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            {
                tasks.retain(|t| t.assignee_agent_id.as_deref() == Some(agent.id.as_str()));
            }
            if args
                .get("with_questions")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            {
                tasks.retain(|t| t.open_question_count > 0);
            }
            let mut out = Vec::new();
            for task in &tasks {
                let mut value = task_json(pool, task).await?;
                if let Some((list_name, list_kind)) = list_names.get(&task.list_id) {
                    value["list_name"] = json!(list_name);
                    value["list_kind"] = json!(list_kind);
                }
                out.push(value);
            }
            Ok(json!({ "tasks": out }))
        }
        "get_task" => {
            need(perms.read, "Your token does not allow reading")?;
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let task = ensure_task(pool, agent, task_id).await?;
            let comments = sqlx::query_as::<_, Comment>(
                "SELECT id, task_id, author_type, author_id, author_name, body, created_at FROM comments WHERE task_id = ? ORDER BY created_at",
            )
            .bind(task_id)
            .fetch_all(pool)
            .await?;
            let questions = sqlx::query_as::<_, Question>(
                "SELECT id, project_id, task_id, author_type, author_id, author_name, body, status, answer, answered_by, answered_at, created_at FROM questions WHERE task_id = ? ORDER BY created_at",
            )
            .bind(task_id)
            .fetch_all(pool)
            .await?;
            let mut value = task_json(pool, &task).await?;
            value["comments"] = serde_json::to_value(comments).unwrap_or_default();
            value["questions"] = serde_json::to_value(questions).unwrap_or_default();
            Ok(value)
        }
        "next_task" => next_task_for_project(state, agent, args).await,
        "claim_task" => {
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let task = ensure_task(pool, agent, task_id).await?;
            let value = claim(pool, agent, &task).await?;
            Ok(json!({ "task": value }))
        }
        "move_task" => {
            need(perms.move_tasks, "Your token does not allow moving tasks")?;
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let task = ensure_task(pool, agent, task_id).await?;
            let target = find_list(
                pool,
                &agent.project_id,
                arg(args, "list_id"),
                arg(args, "list_name"),
                None,
            )
            .await?;
            let moved = move_task_internal(
                pool,
                &task.id,
                &target,
                "agent",
                Some(&agent.id),
                &agent.name,
                None,
            )
            .await?;
            Ok(json!({ "task": task_json(pool, &moved).await? }))
        }
        "block_task" => {
            need(perms.move_tasks, "Your token does not allow moving tasks")?;
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let reason = arg(args, "reason")
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| AppError::bad_request("reason is required"))?;
            let task = ensure_task(pool, agent, task_id).await?;
            let target = find_list(pool, &agent.project_id, None, None, Some("blocked")).await?;
            let moved = move_task_internal(
                pool,
                &task.id,
                &target,
                "agent",
                Some(&agent.id),
                &agent.name,
                None,
            )
            .await?;
            let blocked_by: Vec<String> = match args.get("blocked_by") {
                Some(Value::Array(items)) => items
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect(),
                Some(Value::String(value)) if !value.trim().is_empty() => vec![value.clone()],
                _ => Vec::new(),
            };
            sqlx::query(
                "UPDATE tasks SET blocked_reason = ?, blocked_by = ?, updated_at = ? WHERE id = ?",
            )
            .bind(reason)
            .bind(serde_json::to_string(&blocked_by).unwrap_or_else(|_| "[]".into()))
            .bind(now_iso())
            .bind(&task.id)
            .execute(pool)
            .await?;
            add_activity(
                pool,
                &agent.project_id,
                Some(&task.id),
                "agent",
                Some(&agent.id),
                &agent.name,
                "task_blocked",
                reason,
            )
            .await;
            notify_project(
                pool,
                &agent.project_id,
                None,
                "task",
                &format!("Blocked: {}", task.title),
                &format!("{} blocked the task: {}", agent.name, reason),
                &format!("#/tasks/{}", task.id),
            )
            .await;
            let updated = task_row(pool, &task.id).await?;
            Ok(
                json!({ "task": task_json(pool, &updated).await?, "previous_list_id": moved.previous_list_id }),
            )
        }
        "unblock_task" => {
            need(perms.move_tasks, "Your token does not allow moving tasks")?;
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let task = ensure_task(pool, agent, task_id).await?;
            let target = if arg(args, "list_id").is_some() || arg(args, "list_name").is_some() {
                find_list(
                    pool,
                    &agent.project_id,
                    arg(args, "list_id"),
                    arg(args, "list_name"),
                    None,
                )
                .await?
            } else if let Some(previous) = &task.previous_list_id {
                previous.clone()
            } else {
                in_progress_list(pool, &agent.project_id, &task.list_id).await?
            };
            let moved = move_task_internal(
                pool,
                &task.id,
                &target,
                "agent",
                Some(&agent.id),
                &agent.name,
                None,
            )
            .await?;
            Ok(json!({ "task": task_json(pool, &moved).await? }))
        }
        "complete_task" => {
            need(
                perms.complete_tasks,
                "Your token does not allow completing tasks",
            )?;
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let task = ensure_task(pool, agent, task_id).await?;
            let target = find_list(pool, &agent.project_id, None, None, Some("done")).await?;
            let moved = move_task_internal(
                pool,
                &task.id,
                &target,
                "agent",
                Some(&agent.id),
                &agent.name,
                None,
            )
            .await?;
            Ok(json!({ "task": task_json(pool, &moved).await? }))
        }
        "update_task" => {
            need(perms.edit_tasks, "Your token does not allow editing tasks")?;
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let task = ensure_task(pool, agent, task_id).await?;
            if let Some(title) = arg(args, "title") {
                let title = title.trim();
                if title.is_empty() {
                    return Err(AppError::bad_request("title cannot be empty"));
                }
                sqlx::query("UPDATE tasks SET title = ?, updated_at = ? WHERE id = ?")
                    .bind(title)
                    .bind(now_iso())
                    .bind(&task.id)
                    .execute(pool)
                    .await?;
            }
            if let Some(description) = arg(args, "description") {
                sqlx::query("UPDATE tasks SET description = ?, updated_at = ? WHERE id = ?")
                    .bind(description)
                    .bind(now_iso())
                    .bind(&task.id)
                    .execute(pool)
                    .await?;
            }
            if let Some(due) = arg(args, "due_date") {
                sqlx::query("UPDATE tasks SET due_date = ?, updated_at = ? WHERE id = ?")
                    .bind(due)
                    .bind(now_iso())
                    .bind(&task.id)
                    .execute(pool)
                    .await?;
            }
            add_activity(
                pool,
                &agent.project_id,
                Some(&task.id),
                "agent",
                Some(&agent.id),
                &agent.name,
                "task_updated",
                &task.title,
            )
            .await;
            let updated = task_row(pool, &task.id).await?;
            Ok(json!({ "task": task_json(pool, &updated).await? }))
        }
        "add_comment" => {
            need(perms.comment, "Your token does not allow commenting")?;
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let body = arg(args, "body")
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| AppError::bad_request("body is required"))?;
            let screenshots: Vec<serde_json::Value> = args
                .get("screenshots")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();

            let task = ensure_task(pool, agent, task_id).await?;
            let id = short_id("cmt");
            let now = now_iso();
            sqlx::query(
                "INSERT INTO comments(id, task_id, author_type, author_id, author_name, body, created_at) VALUES(?, ?, 'agent', ?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(&task.id)
            .bind(&agent.id)
            .bind(&agent.name)
            .bind(body)
            .bind(&now)
            .execute(pool)
            .await?;

            let storage_dir = std::path::Path::new("storage/screenshots");
            std::fs::create_dir_all(storage_dir)?;

            let mut uploaded = 0;
            for (idx, ss) in screenshots.iter().enumerate() {
                let default_filename = format!("screenshot_{}.png", idx);
                let filename = ss
                    .get("filename")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&default_filename);
                let content_type = ss
                    .get("content_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("image/png");
                let data_b64 = ss
                    .get("data")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| AppError::bad_request("Screenshot data (base64) is required"))?;

                let data = base64::engine::general_purpose::STANDARD
                    .decode(data_b64)
                    .map_err(|_| AppError::bad_request("Invalid base64 in screenshot"))?;

                let size = data.len() as i64;
                if size > 10_000_000 {
                    return Err(AppError::bad_request("Screenshot too large (max 10MB)"));
                }
                let allowed = ["image/png", "image/jpeg", "image/webp", "image/gif"];
                if !allowed.contains(&content_type) {
                    return Err(AppError::bad_request("Invalid image type"));
                }

                let ss_id = short_id("scr");
                let ext = match content_type {
                    "image/png" => "png",
                    "image/jpeg" => "jpg",
                    "image/webp" => "webp",
                    "image/gif" => "gif",
                    _ => "png",
                };
                let stored_name = format!("{}.{}", ss_id, ext);
                let path = storage_dir.join(&stored_name);
                std::fs::write(&path, &data)?;

                sqlx::query(
                    "INSERT INTO comment_screenshots(id, comment_id, filename, content_type, size_bytes, created_at) VALUES(?, ?, ?, ?, ?, ?)",
                )
                .bind(&ss_id)
                .bind(&id)
                .bind(filename)
                .bind(content_type)
                .bind(size)
                .bind(&now)
                .execute(pool)
                .await?;

                uploaded += 1;
            }

            add_activity(
                pool,
                &agent.project_id,
                Some(&task.id),
                "agent",
                Some(&agent.id),
                &agent.name,
                "comment_added",
                &crate::util::truncate(body, 120),
            )
            .await;
            notify_project(
                pool,
                &agent.project_id,
                None,
                "task",
                &format!("Agent comment on {}", task.title),
                &format!("{}: {}", agent.name, crate::util::truncate(body, 140)),
                &format!("#/tasks/{}", task.id),
            )
            .await;
            Ok(json!({ "ok": true, "comment_id": id, "screenshots_attached": uploaded }))
        }
        "ask_question" => {
            need(
                perms.ask_questions,
                "Your token does not allow asking questions",
            )?;
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let body = arg(args, "body")
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| AppError::bad_request("body is required"))?;
            let task = ensure_task(pool, agent, task_id).await?;
            let id = short_id("qst");
            sqlx::query(
                "INSERT INTO questions(id, project_id, task_id, author_type, author_id, author_name, body, status, created_at)
                 VALUES(?, ?, ?, 'agent', ?, ?, ?, 'open', ?)",
            )
            .bind(&id)
            .bind(&agent.project_id)
            .bind(&task.id)
            .bind(&agent.id)
            .bind(&agent.name)
            .bind(body)
            .bind(now_iso())
            .execute(pool)
            .await?;
            add_activity(
                pool,
                &agent.project_id,
                Some(&task.id),
                "agent",
                Some(&agent.id),
                &agent.name,
                "question_asked",
                &crate::util::truncate(body, 120),
            )
            .await;
            notify_project(
                pool,
                &agent.project_id,
                None,
                "question",
                &format!("{} asked a question", agent.name),
                &format!("{}: {}", task.title, body),
                &format!("#/tasks/{}", task.id),
            )
            .await;
            Ok(
                json!({ "question_id": id, "message": "Question sent. Block the task and wait for the answer." }),
            )
        }
        "list_questions" => {
            need(perms.read, "Your token does not allow reading")?;
            let status = arg(args, "status").unwrap_or("open");
            let task_id = arg(args, "task_id");
            let rows = sqlx::query_as::<_, Question>(
                r#"SELECT id, project_id, task_id, author_type, author_id, author_name, body, status,
                          answer, answered_by, answered_at, created_at
                   FROM questions
                   WHERE project_id = ?
                     AND (? = 'all' OR status = ?)
                     AND (? IS NULL OR task_id = ?)
                   ORDER BY created_at DESC LIMIT 100"#,
            )
            .bind(&agent.project_id)
            .bind(status)
            .bind(status)
            .bind(task_id)
            .bind(task_id)
            .fetch_all(pool)
            .await?;
            Ok(json!({ "questions": rows }))
        }
        "create_task" => {
            need(
                perms.create_tasks,
                "Your token does not allow creating tasks",
            )?;
            let allowed = get_setting(pool, "allow_agent_task_creation")
                .await
                .as_deref()
                != Some("false");
            need(
                allowed,
                "Agent task creation is disabled by the administrator",
            )?;
            let title = arg(args, "title")
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .ok_or_else(|| AppError::bad_request("title is required"))?;
            let list_id = if let Some(list_id) = arg(args, "list_id") {
                find_list(pool, &agent.project_id, Some(list_id), None, None).await?
            } else {
                find_list(pool, &agent.project_id, None, None, Some("normal")).await?
            };
            let position: f64 = sqlx::query_scalar(
                "SELECT CAST(COALESCE(MAX(position), 0) + 1 AS REAL) FROM tasks WHERE list_id = ?",
            )
            .bind(&list_id)
            .fetch_one(pool)
            .await?;
            let id = short_id("tsk");
            let now = now_iso();
            sqlx::query(
                "INSERT INTO tasks(id, project_id, list_id, title, description, position, assignee_agent_id, created_at, updated_at)
                 VALUES(?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(&agent.project_id)
            .bind(&list_id)
            .bind(title)
            .bind(arg(args, "description").unwrap_or(""))
            .bind(position)
            .bind(&agent.id)
            .bind(&now)
            .bind(&now)
            .execute(pool)
            .await?;
            add_activity(
                pool,
                &agent.project_id,
                Some(&id),
                "agent",
                Some(&agent.id),
                &agent.name,
                "task_created",
                title,
            )
            .await;
            let task = task_row(pool, &id).await?;
            Ok(json!({ "task": task_json(pool, &task).await? }))
        }
        "delete_task" => {
            need(
                perms.delete_tasks,
                "Your token does not allow deleting tasks",
            )?;
            let task_id =
                arg(args, "task_id").ok_or_else(|| AppError::bad_request("task_id is required"))?;
            let task = ensure_task(pool, agent, task_id).await?;
            sqlx::query("DELETE FROM tasks WHERE id = ?")
                .bind(&task.id)
                .execute(pool)
                .await?;
            add_activity(
                pool,
                &agent.project_id,
                None,
                "agent",
                Some(&agent.id),
                &agent.name,
                "task_deleted",
                &task.title,
            )
            .await;
            Ok(json!({ "ok": true }))
        }
        other => Err(AppError::bad_request(format!("Unknown tool: {other}"))),
    }
}

// Keep the permissions type referenced so parsing stays in one place.
#[allow(dead_code)]
fn _permissions(_: AgentPermissions) {}
