use crate::{
    app::AppState,
    auth::{jwt, password, two_factor},
    email,
    error::{AppError, AppResult},
    users::repository as users,
};
use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub login_challenge_id: Uuid,
    pub message: String,
}

#[derive(Deserialize)]
pub struct Verify2FaRequest {
    pub login_challenge_id: Uuid,
    pub code: String,
}

#[derive(Serialize)]
pub struct Verify2FaResponse {
    pub access_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<LoginResponse>> {
    let user = users::find_by_email(&state.db, &req.email)
        .await?
        .ok_or(AppError::Unauthorized)?;
    if !password::verify_password(&req.password, &user.hashed_password) {
        return Err(AppError::Unauthorized);
    }

    let (challenge_id, code) =
        two_factor::create_challenge(&state.db, &user, state.config.two_fa_code_ttl_seconds)
            .await?;
    email::repository::insert_email_log(
        &state.db,
        &user.email,
        "Your task_system verification code",
        &format!("Your verification code is {code}. It expires in 5 minutes."),
        Some(&code),
        Some(challenge_id),
    )
    .await?;
    tracing::info!(email = %user.email, challenge_id = %challenge_id, code = %code, "development 2FA code");

    Ok(Json(LoginResponse {
        login_challenge_id: challenge_id,
        message: "2FA code sent".to_string(),
    }))
}

pub async fn verify_2fa(
    State(state): State<AppState>,
    Json(req): Json<Verify2FaRequest>,
) -> AppResult<Json<Verify2FaResponse>> {
    let user_id = two_factor::verify_challenge(&state.db, req.login_challenge_id, &req.code)
        .await?
        .ok_or_else(|| AppError::Unauthorized)?;
    let user = users::find_by_id(&state.db, user_id)
        .await?
        .ok_or_else(|| AppError::Unauthorized)?;
    let (access_token, expires_in) = jwt::issue_token(&user, &state.config)?;
    Ok(Json(Verify2FaResponse {
        access_token,
        token_type: "Bearer",
        expires_in,
    }))
}
