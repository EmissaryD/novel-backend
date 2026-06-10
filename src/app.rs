use std::sync::Arc;

use axum::Router;
use sqlx::{PgPool, postgres::PgPoolOptions};
use time::Duration;
use tower_http::trace::TraceLayer;
use tower_sessions::{Expiry, SessionManagerLayer, cookie::SameSite};
use tower_sessions_redis_store::{
    RedisStore,
    fred::{clients::Pool, interfaces::ClientLike, types::config::Config},
};

use crate::{
    common::error::{AppError, AppResult},
    config::AppConfig,
    features::app_router,
    middleware::cors::build_cors_layer,
    state::AppState,
};

pub async fn build_app(config: AppConfig) -> AppResult<Router> {
    let db = init_postgres(&config).await?;
    sqlx::migrate!().run(&db).await?;

    let session_layer = build_session_layer(&config).await?;
    let cors_layer = build_cors_layer(&config.cors)?;
    let state = Arc::new(AppState::new(config.clone(), db));
    let recovered_jobs = state.creation_agents.recover_interrupted_jobs().await?;
    if recovered_jobs > 0 {
        tracing::warn!(recovered_jobs, "recovered interrupted agent jobs");
    }

    Ok(app_router(state)
        .layer(session_layer)
        .layer(cors_layer)
        .layer(TraceLayer::new_for_http()))
}

async fn init_postgres(config: &AppConfig) -> AppResult<PgPool> {
    PgPoolOptions::new()
        .max_connections(config.database.max_connections)
        .connect(&config.database.url)
        .await
        .map_err(Into::into)
}

async fn build_session_layer(
    config: &AppConfig,
) -> AppResult<SessionManagerLayer<RedisStore<Pool>>> {
    let redis_config = Config::from_url(&config.redis.url)
        .map_err(|err| AppError::internal(format!("Redis 配置错误: {err}")))?;
    let redis_pool = Pool::new(redis_config, None, None, None, config.redis.pool_size)
        .map_err(|err| AppError::internal(format!("Redis 连接池初始化失败: {err}")))?;

    let _connect_handle = redis_pool.connect().await;
    redis_pool
        .wait_for_connect()
        .await
        .map_err(|err| AppError::internal(format!("Redis 连接失败: {err}")))?;

    let session_store = RedisStore::new(redis_pool);
    let mut session_layer = SessionManagerLayer::new(session_store)
        .with_name(config.auth.session_cookie_name.clone())
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_secure(config.auth.session_cookie_secure || config.is_production())
        .with_expiry(Expiry::OnInactivity(Duration::seconds(
            config.auth.session_ttl_secs,
        )));

    if let Some(domain) = &config.auth.session_cookie_domain {
        session_layer = session_layer.with_domain(domain.clone());
    }

    Ok(session_layer)
}
