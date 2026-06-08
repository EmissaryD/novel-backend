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
        .route("/chapters/batch", post(handler::run_chapter_batch))
        .route(
            "/chapters/batch/stream",
            post(handler::stream_chapter_batch),
        )
        .route(
            "/chapters/{chapter_index}/draft",
            post(handler::draft_chapter),
        )
        .route(
            "/chapters/{chapter_index}/state-update",
            post(handler::update_chapter_state),
        )
        .route(
            "/chapters/{chapter_index}/revise",
            post(handler::revise_chapter),
        )
}
