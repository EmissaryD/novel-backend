mod dto;
mod handler;
mod service;

use std::sync::Arc;

use axum::{Router, routing::post};

use crate::state::AppState;

pub use dto::{
    AccessClaims, AuthResponse, LoginRequest, RegisterRequest, SESSION_AUTH_KEY, SessionAuth,
};
pub use service::AuthService;

pub fn routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/register", post(handler::register))
        .route("/login", post(handler::login))
        .route("/refresh", post(handler::refresh))
        .route("/logout", post(handler::logout))
}
