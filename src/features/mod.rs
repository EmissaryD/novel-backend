pub mod auth;
pub mod system;
pub mod users;

use std::sync::Arc;

use axum::Router;

use crate::state::AppState;

pub fn app_router(state: Arc<AppState>) -> Router {
    Router::new()
        .merge(system::routes())
        .nest("/api/v1/auth", auth::routes())
        .nest("/api/v1", users::routes())
        .with_state(state)
}
