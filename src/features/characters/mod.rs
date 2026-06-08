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

pub use model::{Character, CharacterRelationship};
pub use repository::CharacterRepository;
pub use service::CharacterService;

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
            "/{character_id}/relationships",
            get(handler::list_relationships).post(handler::create_relationship),
        )
        .route(
            "/{character_id}/relationships/{rel_id}",
            put(handler::update_relationship).delete(handler::delete_relationship),
        )
}
