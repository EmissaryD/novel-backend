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

pub use repository::{BlueprintRepository, BlueprintUpdates};
pub use service::BlueprintService;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", post(handler::create))
        .route("/", get(handler::list_by_novel))
        .route("/{blueprint_id}", get(handler::get))
        .route("/{blueprint_id}", put(handler::update))
        .route("/{blueprint_id}", delete(handler::delete))
        .route(
            "/{blueprint_id}/completion-status",
            get(handler::check_completion_status),
        )
        .route("/{blueprint_id}/messages", get(handler::list_messages))
        .route("/{blueprint_id}/messages", post(handler::send_message))
        .route(
            "/{blueprint_id}/messages/stream",
            post(handler::send_message_stream),
        )
        .route(
            "/{blueprint_id}/generate",
            post(handler::generate_blueprint),
        )
        .route(
            "/{blueprint_id}/generate/stream",
            post(handler::generate_blueprint_stream),
        )
        .route(
            "/{blueprint_id}/apply-to-novel",
            post(handler::apply_blueprint_to_novel),
        )
}
