use super::model::{AssignedTaskRow, CreateTaskRequest, Task, TaskResponse};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub async fn create_task(
    db: &PgPool,
    creator_id: Uuid,
    req: &CreateTaskRequest,
) -> sqlx::Result<TaskResponse> {
    let task = sqlx::query_as::<_, Task>(
        r#"
        INSERT INTO tasks (id, title, description, status, priority, created_by_id)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, title, description, status, priority, created_by_id, assigned_to_id, created_at, updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(&req.title)
    .bind(&req.description)
    .bind(req.status.as_str())
    .bind(req.priority.as_str())
    .bind(creator_id)
    .fetch_one(db)
    .await?;

    Ok(TaskResponse {
        id: task.id,
        title: task.title,
        status: task.status,
        priority: task.priority,
        assigned_to: None,
    })
}

pub async fn assign_tasks(
    tx: &mut Transaction<'_, Postgres>,
    task_ids: &[Uuid],
    assignee_id: Uuid,
) -> sqlx::Result<u64> {
    let result = sqlx::query(
        r#"
        UPDATE tasks
        SET assigned_to_id = $1,
            updated_at = now()
        WHERE id = ANY($2)
        "#,
    )
    .bind(assignee_id)
    .bind(task_ids)
    .execute(&mut **tx)
    .await?;
    Ok(result.rows_affected())
}

pub async fn list_assigned_tasks(db: &PgPool, user_id: Uuid) -> sqlx::Result<Vec<AssignedTaskRow>> {
    sqlx::query_as::<_, AssignedTaskRow>(
        r#"
        SELECT tasks.id, tasks.title, tasks.status, tasks.priority, users.email AS assigned_to
        FROM tasks
        JOIN users ON users.id = tasks.assigned_to_id
        WHERE tasks.assigned_to_id = $1
        ORDER BY tasks.created_at ASC
        "#,
    )
    .bind(user_id)
    .fetch_all(db)
    .await
}
