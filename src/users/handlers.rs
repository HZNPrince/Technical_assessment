use super::{model::{Role, SeedUsersResponse, UserSummary}, repository};
use crate::{app::AppState, auth::password, error::AppResult};
use axum::{extract::State, Json};

pub async fn seed_users(State(state): State<AppState>) -> AppResult<Json<SeedUsersResponse>> {
    let admin_hash = password::hash_password(&state.config.seed_admin_password)?;
    let staff_hash = password::hash_password(&state.config.seed_staff_password)?;

    let admin = repository::upsert_user(
        &state.db,
        &state.config.seed_admin_full_name,
        &state.config.seed_admin_email,
        &admin_hash,
        Role::Admin,
    )
    .await?;
    let staff = repository::upsert_user(
        &state.db,
        &state.config.seed_staff_full_name,
        &state.config.seed_staff_email,
        &staff_hash,
        Role::Staff,
    )
    .await?;

    Ok(Json(SeedUsersResponse {
        users: vec![
            UserSummary { email: admin.email, role: admin.role },
            UserSummary { email: staff.email, role: staff.role },
        ],
    }))
}
