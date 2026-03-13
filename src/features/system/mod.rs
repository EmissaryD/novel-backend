use std::sync::Arc;

use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;

use crate::{common::response::ApiResponse, state::AppState};

#[derive(Debug, Serialize)]
struct HealthPayload {
    app: String,
    env: String,
    status: &'static str,
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new().route("/health", get(health))
}

async fn health(State(state): State<Arc<AppState>>) -> Json<ApiResponse<HealthPayload>> {
    Json(ApiResponse::success(
        "服务运行正常",
        HealthPayload {
            app: state.config.app_name.clone(),
            env: state.config.app_env.clone(),
            status: "ok",
        },
    ))
}
