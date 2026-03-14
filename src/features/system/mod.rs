mod handler;
mod model;
mod repository;
mod service;

pub use handler::*;
pub use model::*;
pub use repository::*;
pub use service::*;

use std::sync::Arc;

use axum::{
    extract::State,
    routing::{get, put},
    Json, Router,
};
use serde::Serialize;

use crate::{common::response::ApiResponse, state::AppState};

#[derive(Debug, Serialize)]
struct HealthPayload {
    app: String,
    env: String,
    status: &'static str,
}

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health))
        .route("/api/v1/settings/{key}", get(get_setting))
        .route("/api/v1/settings/{key}", put(set_setting))
}

async fn health(
    State(state): State<Arc<AppState>>,
) -> Json<ApiResponse<HealthPayload>> {
    Json(ApiResponse::success(
        "服务运行正常",
        HealthPayload {
            app: state.config.app_name.clone(),
            env: state.config.app_env.clone(),
            status: "ok",
        },
    ))
}
