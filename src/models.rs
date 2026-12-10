use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub role: String,
    pub is_active: bool,
    pub notify_task_updates: bool,
    pub notify_questions: bool,
    pub notify_browser: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub description: String,
    pub owner_id: String,
    pub created_at: String,
    pub updated_at: String,
    pub role: String,
    pub member_count: i64,
    pub task_count: i64,
    pub open_questions: i64,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Member {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub role: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct List {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub position: i64,
    pub kind: String,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct TaskRow {
    pub id: String,
    pub project_id: String,
    pub list_id: String,
    pub title: String,
    pub description: String,
    pub position: f64,
    pub assignee_id: Option<String>,
    pub assignee_agent_id: Option<String>,
    pub created_by: Option<String>,
    pub blocked_reason: Option<String>,
    pub blocked_by: String,
    pub previous_list_id: Option<String>,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub assignee_name: Option<String>,
    pub assignee_agent_name: Option<String>,
    pub creator_name: Option<String>,
    pub comment_count: i64,
    pub open_question_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Task {
    pub id: String,
    pub project_id: String,
    pub list_id: String,
    pub title: String,
    pub description: String,
    pub position: f64,
    pub assignee_id: Option<String>,
    pub assignee_agent_id: Option<String>,
    pub created_by: Option<String>,
    pub blocked_reason: Option<String>,
    pub blocked_by: Vec<String>,
    pub previous_list_id: Option<String>,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub assignee_name: Option<String>,
    pub assignee_agent_name: Option<String>,
    pub creator_name: Option<String>,
    pub comment_count: i64,
    pub open_question_count: i64,
}

impl From<TaskRow> for Task {
    fn from(row: TaskRow) -> Self {
        let blocked_by = serde_json::from_str::<Vec<String>>(&row.blocked_by).unwrap_or_default();
        Self {
            id: row.id,
            project_id: row.project_id,
            list_id: row.list_id,
            title: row.title,
            description: row.description,
            position: row.position,
            assignee_id: row.assignee_id,
            assignee_agent_id: row.assignee_agent_id,
            created_by: row.created_by,
            blocked_reason: row.blocked_reason,
            blocked_by,
            previous_list_id: row.previous_list_id,
            due_date: row.due_date,
            created_at: row.created_at,
            updated_at: row.updated_at,
            assignee_name: row.assignee_name,
            assignee_agent_name: row.assignee_agent_name,
            creator_name: row.creator_name,
            comment_count: row.comment_count,
            open_question_count: row.open_question_count,
        }
    }
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Comment {
    pub id: String,
    pub task_id: String,
    pub author_type: String,
    pub author_id: Option<String>,
    pub author_name: String,
    pub body: String,
    pub created_at: String,
    #[serde(default)]
    #[sqlx(skip)]
    pub screenshots: Vec<CommentScreenshot>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct CommentScreenshot {
    pub id: String,
    pub comment_id: String,
    pub filename: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Question {
    pub id: String,
    pub project_id: String,
    pub task_id: String,
    pub author_type: String,
    pub author_id: Option<String>,
    pub author_name: String,
    pub body: String,
    pub status: String,
    pub answer: Option<String>,
    pub answered_by: Option<String>,
    pub answered_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct QuestionWithTask {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub task_id: String,
    pub task_title: String,
    pub author_type: String,
    pub author_name: String,
    pub body: String,
    pub status: String,
    pub answer: Option<String>,
    pub answered_by: Option<String>,
    pub answered_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Activity {
    pub id: String,
    pub project_id: String,
    pub task_id: Option<String>,
    pub actor_type: String,
    pub actor_id: Option<String>,
    pub actor_name: String,
    pub action: String,
    pub detail: String,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Notification {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub link: String,
    pub is_read: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct AgentRow {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub name: String,
    pub token_prefix: String,
    pub permissions: String,
    pub created_by: Option<String>,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub revoked: bool,
    pub session_at: Option<String>,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct WorkspaceAgentRow {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub token_prefix: String,
    pub permissions: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub revoked: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceAgent {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub token_prefix: String,
    pub permissions: AgentPermissions,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub revoked: bool,
    pub plugin_command: String,
    pub plugin_server: String,
    pub assign_command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

impl From<WorkspaceAgentRow> for WorkspaceAgent {
    fn from(row: WorkspaceAgentRow) -> Self {
        let permissions = serde_json::from_str(&row.permissions).unwrap_or_default();
        let status = compute_agent_status(row.last_used_at.as_deref(), row.revoked);
        Self {
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            token_prefix: row.token_prefix,
            permissions,
            created_at: row.created_at,
            last_used_at: row.last_used_at,
            revoked: row.revoked,
            plugin_command: "next-task".to_string(),
            plugin_server: "agent_tasks".to_string(),
            assign_command: "agent-tasks-assign".to_string(),
            status: Some(status),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Agent {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub name: String,
    pub token_prefix: String,
    pub permissions: AgentPermissions,
    pub created_by: Option<String>,
    pub created_at: String,
    pub last_used_at: Option<String>,
    pub revoked: bool,
    pub plugin_command: String,
    pub plugin_server: String,
    pub assign_command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_status: Option<String>,
}

fn project_suffix(project_id: &str) -> String {
    let alnum: String = project_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let keep = alnum.len().saturating_sub(6);
    alnum[keep..].to_string()
}

impl From<AgentRow> for Agent {
    fn from(row: AgentRow) -> Self {
        let permissions = serde_json::from_str(&row.permissions).unwrap_or_default();
        let suffix = project_suffix(&row.project_id);
        let status = compute_agent_status(row.last_used_at.as_deref(), row.revoked);
        let session_status = row
            .session_at
            .as_deref()
            .map(|at| compute_agent_status(Some(at), false));
        Self {
            id: row.id,
            project_id: row.project_id,
            project_name: row.project_name,
            name: row.name,
            token_prefix: row.token_prefix,
            permissions,
            created_by: row.created_by,
            created_at: row.created_at,
            last_used_at: row.last_used_at,
            revoked: row.revoked,
            plugin_command: format!("next-task-{}", suffix),
            plugin_server: format!("agent_tasks_{}", suffix),
            assign_command: format!("agent-tasks-assign-{}", suffix),
            status: Some(status),
            session_status,
        }
    }
}

pub fn compute_agent_status(last_used: Option<&str>, revoked: bool) -> String {
    if revoked {
        return "revoked".to_string();
    }
    let Some(last) = last_used else {
        return "offline".to_string();
    };
    let Ok(then) = chrono::DateTime::parse_from_rfc3339(last) else {
        return "offline".to_string();
    };
    let now = chrono::Utc::now();
    let secs = (now - then.with_timezone(&chrono::Utc)).num_seconds();
    if secs < 30 {
        "online".to_string()
    } else if secs < 5 * 60 {
        "idle".to_string()
    } else {
        "offline".to_string()
    }
}

fn yes() -> bool {
    true
}
fn no() -> bool {
    false
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentPermissions {
    #[serde(default = "yes")]
    pub read: bool,
    #[serde(default = "no")]
    pub create_tasks: bool,
    #[serde(default = "yes")]
    pub move_tasks: bool,
    #[serde(default = "yes")]
    pub edit_tasks: bool,
    #[serde(default = "yes")]
    pub comment: bool,
    #[serde(default = "yes")]
    pub ask_questions: bool,
    #[serde(default = "yes")]
    pub complete_tasks: bool,
    #[serde(default = "no")]
    pub delete_tasks: bool,
    /// Project agents are account-wide by default: their token follows the
    /// owning user's project access and each OpenCode session picks the board
    /// it works on. Set this to keep a bot locked to its home project.
    #[serde(default)]
    pub restricted: bool,
}

impl Default for AgentPermissions {
    fn default() -> Self {
        Self {
            read: true,
            create_tasks: false,
            move_tasks: true,
            edit_tasks: true,
            comment: true,
            ask_questions: true,
            complete_tasks: true,
            delete_tasks: false,
            restricted: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentIdentity {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub name: String,
    pub owner_id: Option<String>,
    pub permissions: String,
    pub revoked: bool,
    pub kind: String,
    pub is_admin: bool,
}

impl AgentIdentity {
    pub fn perms(&self) -> AgentPermissions {
        serde_json::from_str(&self.permissions).unwrap_or_default()
    }
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectRequest {
    pub name: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub list_id: Option<String>,
    pub assignee_id: Option<String>,
    pub due_date: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub list_id: Option<String>,
    pub assignee_id: Option<Option<String>>,
    pub assignee_agent_id: Option<Option<String>>,
    pub due_date: Option<Option<String>>,
}

#[derive(Debug, Deserialize)]
pub struct MoveTaskRequest {
    pub list_id: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateCommentRequest {
    pub body: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateQuestionRequest {
    pub body: String,
}

#[derive(Debug, Deserialize)]
pub struct AnswerQuestionRequest {
    pub answer: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateListRequest {
    pub name: String,
    pub kind: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateListRequest {
    pub name: Option<String>,
    pub position: Option<i64>,
    pub kind: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddMemberRequest {
    pub username: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateAgentRequest {
    pub name: String,
    pub permissions: Option<AgentPermissions>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAgentRequest {
    pub name: Option<String>,
    pub permissions: Option<AgentPermissions>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMeRequest {
    pub display_name: Option<String>,
    pub password: Option<String>,
    pub notify_task_updates: Option<bool>,
    pub notify_questions: Option<bool>,
    pub notify_browser: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub display_name: String,
    pub password: String,
    #[serde(default)]
    pub role: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub display_name: Option<String>,
    pub password: Option<String>,
    pub role: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct AdminCreateAgentRequest {
    pub project_id: String,
    pub owner_id: String,
    pub name: String,
    pub permissions: Option<AgentPermissions>,
}

#[derive(Debug, Deserialize)]
pub struct AdminSettingsRequest {
    pub instance_name: Option<String>,
    pub allow_agent_task_creation: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct NotificationReadRequest {
    pub id: Option<String>,
    pub all: Option<bool>,
}
