mod dto;
mod handler;
mod model;
mod repository;
mod service;

use std::sync::Arc;

use axum::{
    Router,
    routing::{get, put},
};

use crate::state::AppState;

pub use model::{Novel, NovelDetail, NovelSummary, WritingConfig, WritingConfigDto};
pub use repository::NovelRepository;
pub use service::NovelService;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route(
            "/{id}",
            get(handler::get)
                .put(handler::update)
                .delete(handler::delete),
        )
        .route(
            "/{id}/writing-config",
            get(handler::get_writing_config).put(handler::upsert_writing_config),
        )
}
