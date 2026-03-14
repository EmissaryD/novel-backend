use std::sync::Arc;

use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use tower_sessions::Session;
use uuid::Uuid;

use crate::{common::error::AppError, state::AppState};

#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub user_id: Uuid,
    pub email: String,
    pub username: String,
    pub session_id: String,
    pub is_admin: bool,
}

impl FromRequestParts<Arc<AppState>> for CurrentUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or_else(|| AppError::unauthorized("缺少 Authorization 请求头"))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| AppError::unauthorized("Authorization 格式应为 Bearer <token>"))?
            .to_owned();

        let session = Session::from_request_parts(parts, state)
            .await
            .map_err(|_| AppError::unauthorized("缺少有效会话"))?;

        state.auth.authorize(&session, &token).await
    }
}

impl CurrentUser {
    pub fn new(
        user_id: Uuid,
        email: String,
        username: String,
        session_id: String,
        is_admin: bool,
    ) -> Self {
        Self {
            user_id,
            email,
            username,
            session_id,
            is_admin,
        }
    }
}
