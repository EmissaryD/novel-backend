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

pub use model::{Force, ForceDto};
pub use repository::ForceRepository;
pub use service::ForceService;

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
