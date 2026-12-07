use sqlx::SqlitePool;

use crate::util::{now_iso, short_id};

pub async fn add_activity(
    pool: &SqlitePool,
    project_id: &str,
    task_id: Option<&str>,
    actor_type: &str,
    actor_id: Option<&str>,
    actor_name: &str,
    action: &str,
    detail: &str,
) {
    if let Err(err) = sqlx::query(
        "INSERT INTO activities(id, project_id, task_id, actor_type, actor_id, actor_name, action, detail, created_at)
         VALUES(?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(short_id("act"))
    .bind(project_id)
    .bind(task_id)
    .bind(actor_type)
    .bind(actor_id)
    .bind(actor_name)
    .bind(action)
    .bind(detail)
    .bind(now_iso())
    .execute(pool)
    .await
    {
        tracing::warn!(error = %err, "failed to record activity");
    }
}

pub async fn notify_user(
    pool: &SqlitePool,
    user_id: &str,
    kind: &str,
    title: &str,
    body: &str,
    link: &str,
) {
    if let Err(err) = sqlx::query(
        "INSERT INTO notifications(id, user_id, kind, title, body, link, is_read, created_at)
         VALUES(?, ?, ?, ?, ?, ?, 0, ?)",
    )
    .bind(short_id("ntf"))
    .bind(user_id)
    .bind(kind)
    .bind(title)
    .bind(body)
    .bind(link)
    .bind(now_iso())
    .execute(pool)
    .await
    {
        tracing::warn!(error = %err, "failed to create notification");
    }
}

async fn project_recipients(
    pool: &SqlitePool,
    project_id: &str,
    kind: &str,
) -> Vec<String> {
    let flag = if kind == "question" {
        "u.notify_questions"
    } else {
        "u.notify_task_updates"
    };
    let sql = format!(
        r#"SELECT DISTINCT u.id FROM users u
           WHERE u.is_active = 1 AND {flag} = 1 AND (
               u.id = (SELECT owner_id FROM projects WHERE id = ?)
               OR u.id IN (SELECT user_id FROM project_members WHERE project_id = ?)
           )"#
    );
    sqlx::query_scalar::<_, String>(&sql)
        .bind(project_id)
        .bind(project_id)
        .fetch_all(pool)
        .await
        .unwrap_or_default()
}

pub async fn notify_project(
    pool: &SqlitePool,
    project_id: &str,
    exclude_user_id: Option<&str>,
    kind: &str,
    title: &str,
    body: &str,
    link: &str,
) {
    for user_id in project_recipients(pool, project_id, kind).await {
        if Some(user_id.as_str()) == exclude_user_id {
            continue;
        }
        notify_user(pool, &user_id, kind, title, body, link).await;
    }
}
