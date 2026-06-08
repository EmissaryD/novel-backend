use std::sync::Arc;

use axum::{
    Router,
    routing::{delete, get, post, put},
};

use crate::state::AppState;

pub mod dto;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

pub use repository::ToolRepository;
pub use service::ToolService;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handler::list))
        .route("/", post(handler::create))
        .route("/{tool_id}", get(handler::get))
        .route("/{tool_id}", put(handler::update))
        .route("/{tool_id}", delete(handler::delete))
}
