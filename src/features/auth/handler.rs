use std::sync::Arc;

use axum::{Json, extract::State, http::StatusCode};
use tower_sessions::Session;

use crate::{
    common::{error::AppResult, response::ApiResponse},
    features::{
        auth::{AuthResponse, LoginRequest, RegisterRequest},
        users::UserProfile,
    },
    state::AppState,
};

pub async fn register(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<Json<ApiResponse<UserProfile>>> {
    let user = state.auth.register(payload).await?;
    Ok(Json(ApiResponse::created("注册成功", user)))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    session: Session,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<ApiResponse<AuthResponse>>> {
    let data = state.auth.login(payload, &session).await?;
    Ok(Json(ApiResponse::success("登录成功", data)))
}

pub async fn refresh(
    State(state): State<Arc<AppState>>,
    session: Session,
) -> AppResult<Json<ApiResponse<AuthResponse>>> {
    let data = state.auth.refresh(&session).await?;
    Ok(Json(ApiResponse::success("刷新访问令牌成功", data)))
}

pub async fn logout(
    State(state): State<Arc<AppState>>,
    session: Session,
) -> AppResult<Json<ApiResponse<()>>> {
    state.auth.logout(&session).await?;
    Ok(Json(ApiResponse::message(StatusCode::OK, "退出登录成功")))
}
