use crate::{app::AppState, auth::jwt, error::{AppError, AppResult}};
use async_trait::async_trait;
use axum::{extract::{FromRef, FromRequestParts}, http::{request::Parts, header::AUTHORIZATION}};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub id: Uuid,
    pub email: String,
    pub role: String,
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> AppResult<Self> {
        let state = AppState::from_ref(state);
        let auth = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(AppError::Unauthorized)?;
        let token = auth.strip_prefix("Bearer ").ok_or(AppError::Unauthorized)?;
        let claims = jwt::decode_token(token, &state.config).map_err(|_| AppError::Unauthorized)?;
        Ok(Self { id: claims.sub, email: claims.email, role: claims.role })
    }
}

pub fn require_admin(user: &AuthUser) -> AppResult<()> {
    if user.role != "admin" {
        return Err(AppError::Forbidden("admin role required".to_string()));
    }
    Ok(())
}
