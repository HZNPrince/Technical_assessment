use super::{model::*, repository};
use crate::{
    app::AppState,
    auth::extractor::{require_admin, AuthUser},
    error::{AppError, AppResult},
    users,
};
use axum::{extract::State, Json};

pub async fn create_task(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateTaskRequest>,
) -> AppResult<Json<TaskResponse>> {
    require_admin(&user)?;
    if req.title.trim().is_empty() {
        return Err(AppError::Validation("title is required".to_string()));
    }
    let task = repository::create_task(&state.db, user.id, &req).await?;
    Ok(Json(task))
}

pub async fn assign_tasks(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<AssignTasksRequest>,
) -> AppResult<Json<AssignTasksResponse>> {
    require_admin(&user)?;
    if req.task_ids.is_empty() {
        return Err(AppError::Validation("task_ids cannot be empty".to_string()));
    }
    let assignee = users::repository::find_by_email(&state.db, &req.assignee_email)
        .await?
        .ok_or_else(|| AppError::NotFound("assignee not found".to_string()))?;

    let mut tx = state.db.begin().await?;
    let assigned_count = repository::assign_tasks(&mut tx, &req.task_ids, assignee.id).await?;
    tx.commit().await?;
    state.task_cache.invalidate(assignee.id).await?;

    Ok(Json(AssignTasksResponse {
        assigned_to: assignee.email,
        assigned_count,
    }))
}

pub async fn view_my_tasks(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<ViewMyTasksResponse>> {
    if let Some(payload) = state.task_cache.get(user.id).await? {
        return Ok(Json(ViewMyTasksResponse::from_payload(payload, true)));
    }

    let rows = repository::list_assigned_tasks(&state.db, user.id).await?;
    let tasks = rows
        .into_iter()
        .map(|row| AssignedTaskResponse {
            id: row.id,
            title: row.title,
            status: row.status,
            priority: row.priority,
            assigned_to: row.assigned_to,
        })
        .collect::<Vec<_>>();

    let payload = AssignedTasksPayload {
        user: ViewUser { email: user.email, role: user.role },
        summary: AssignedTasksSummary { total_assigned_tasks: tasks.len() },
        tasks,
    };
    state.task_cache.set(user.id, &payload).await?;
    Ok(Json(ViewMyTasksResponse::from_payload(payload, false)))
}
