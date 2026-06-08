pub mod agents;
pub mod auth;
pub mod blueprints;
pub mod chapters;
pub mod characters;
pub mod forces;
pub mod foreshadowings;
pub mod generation_logs;
pub mod items;
pub mod locations;
pub mod novels;
pub mod outlines;
pub mod plot_points;
pub mod system;
pub mod tools;
pub mod users;
pub mod world_settings;

use std::sync::Arc;

use axum::Router;

use crate::state::AppState;

pub fn app_router(state: Arc<AppState>) -> Router {
    Router::new()
        .merge(system::routes())
        .nest("/api/v1/auth", auth::routes())
        .nest("/api/v1", users::routes())
        .nest("/api/v1/novels", novels::routes())
        .nest("/api/v1/novels/{novel_id}/characters", characters::routes())
        .nest("/api/v1/novels/{novel_id}/forces", forces::routes())
        .nest("/api/v1/novels/{novel_id}/outlines", outlines::routes())
        .nest("/api/v1/novels/{novel_id}/chapters", chapters::routes())
        .nest(
            "/api/v1/novels/{novel_id}/world-settings",
            world_settings::routes(),
        )
        .nest("/api/v1/novels/{novel_id}/locations", locations::routes())
        .nest("/api/v1/novels/{novel_id}/items", items::routes())
        .nest(
            "/api/v1/novels/{novel_id}/plot-points",
            plot_points::routes(),
        )
        .nest(
            "/api/v1/novels/{novel_id}/foreshadowings",
            foreshadowings::routes(),
        )
        .nest(
            "/api/v1/novels/{novel_id}/generation-logs",
            generation_logs::routes(),
        )
        .nest("/api/v1/novels/{novel_id}/blueprints", blueprints::routes())
        .nest(
            "/api/v1/novels/{novel_id}/agents/creation",
            agents::routes(),
        )
        .nest("/api/v1/tools", tools::routes())
        .with_state(state)
}
