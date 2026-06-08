mod dto;
mod handler;
mod model;
mod repository;
mod service;

use std::sync::Arc;

use axum::{Router, routing::get};

use crate::state::AppState;

pub use model::Chapter;
pub use repository::ChapterRepository;
pub use service::ChapterService;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route(
            "/{id}",
            get(handler::get)
                .put(handler::update)
                .delete(handler::delete),
        )
        .route("/{id}/versions", get(handler::list_versions))
        .route("/{id}/versions/{version}", get(handler::get_version))
}
