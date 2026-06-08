use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};

use crate::state::AppState;

pub mod dto;
pub mod handler;
pub mod service;

pub use service::CreationAgentService;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/plan", get(handler::plan))
        .route("/run", post(handler::run))
        .route(
            "/chapters/{chapter_index}/draft",
            post(handler::draft_chapter),
        )
}
