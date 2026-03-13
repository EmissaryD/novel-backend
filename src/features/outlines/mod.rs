mod dto;
mod handler;
mod model;
mod repository;
mod service;

use std::sync::Arc;

use axum::{
    Router,
    routing::{delete, get, post, put},
};

use crate::state::AppState;

pub use model::{Outline, OutlineDto};
pub use repository::OutlineRepository;
pub use service::OutlineService;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route(
            "/{id}",
            get(handler::get)
                .put(handler::update)
                .delete(handler::delete),
        )
}
