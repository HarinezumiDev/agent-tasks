pub mod admin;
pub mod agent_sessions;
pub mod agents;
pub mod auth;
pub mod notifications;
pub mod projects;
pub mod tasks;
pub mod workspace;

use axum::routing::{get, patch, post, put};
use axum::Router;

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
        .route("/me", get(auth::me).patch(auth::update_me))
        .route("/bootstrap", get(auth::bootstrap))
        .route(
            "/projects",
            get(projects::list_projects).post(projects::create_project),
        )
        .route(
            "/projects/{id}",
            get(projects::get_project)
                .patch(projects::update_project)
                .delete(projects::delete_project),
        )
        .route("/projects/{id}/members", post(projects::add_member))
        .route(
            "/projects/{id}/sessions",
            get(projects::get_project_sessions),
        )
        .route(
            "/projects/{id}/sessions/{session_id}",
            axum::routing::delete(agent_sessions::detach_session),
        )
        .route("/projects/{id}/start", post(agent_sessions::start_project))
        .route("/plugin/config", get(agents::get_plugin_config))
        .route("/agent/assign", post(agent_sessions::assign_session))
        .route("/agent/poll", get(agent_sessions::poll_session))
        .route(
            "/projects/{id}/members/{user_id}",
            axum::routing::delete(projects::remove_member),
        )
        .route("/projects/{id}/lists", post(projects::create_list))
        .route(
            "/lists/{id}",
            patch(projects::update_list).delete(projects::delete_list),
        )
        .route("/projects/{id}/tasks", post(tasks::create_task))
        .route(
            "/tasks/{id}",
            get(tasks::get_task)
                .patch(tasks::update_task)
                .delete(tasks::delete_task),
        )
        .route("/tasks/{id}/move", post(tasks::move_task))
        .route("/tasks/{id}/comments", post(tasks::add_comment))
        .route(
            "/comments/{id}/screenshots",
            post(tasks::upload_comment_screenshots),
        )
        .route(
            "/screenshots/{comment_id}/{filename}",
            get(tasks::serve_comment_screenshot),
        )
        .route("/tasks/{id}/questions", post(tasks::ask_question))
        .route("/questions/opencode", post(tasks::ask_question_opencode))
        .route("/questions", get(tasks::list_questions))
        .route("/questions/{id}/answer", post(tasks::answer_question))
        .route("/notifications", get(notifications::list_notifications))
        .route("/notifications/read", post(notifications::mark_read))
        .route(
            "/notifications/settings",
            put(notifications::update_settings),
        )
        .route(
            "/projects/{id}/agents",
            get(agents::list_agents).post(agents::create_agent),
        )
        .route(
            "/agents/{id}",
            patch(agents::update_agent).delete(agents::revoke_agent),
        )
        .route("/agents/{id}/rotate", post(agents::rotate_agent))
        .route("/agents/{id}/start-task", post(agents::start_agent_task))
        .route("/agents/{id}/plugin", get(agents::get_agent_plugin))
        .route("/plugin/update", get(agents::get_plugin_by_token))
        .route(
            "/workspace/agents",
            get(workspace::list_workspace_agents).post(workspace::create_workspace_agent),
        )
        .route(
            "/workspace/agents/{id}",
            patch(workspace::update_workspace_agent).delete(workspace::revoke_workspace_agent),
        )
        .route(
            "/workspace/agents/{id}/rotate",
            post(workspace::rotate_workspace_agent),
        )
        .route("/admin/overview", get(admin::overview))
        .route("/admin/users", post(admin::create_user))
        .route("/admin/users/{id}", patch(admin::update_user))
        .route("/admin/settings", put(admin::update_settings))
        .route("/admin/agents", post(admin::create_agent))
}
