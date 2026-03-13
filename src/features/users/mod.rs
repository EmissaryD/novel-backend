mod handler;
mod model;
pub mod repository;
mod service;

use std::sync::Arc;

use axum::{routing::get, Router};

use crate::state::AppState;

pub use model::{User, UserProfile};
pub use repository::{UserRepo, UserRepository};
pub use service::UserService;

pub type SharedUserRepository = Arc<dyn UserRepo>;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new().route("/me", get(handler::me))
}
