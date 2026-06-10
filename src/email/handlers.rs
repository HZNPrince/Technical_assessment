use super::repository;
use crate::{app::AppState, error::{AppError, AppResult}};
use axum::{extract::State, Json};

pub async fn latest_email_log(State(state): State<AppState>) -> AppResult<Json<repository::EmailLog>> {
    let log = repository::latest_email_log(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("no development email logs found".to_string()))?;
    Ok(Json(log))
}
