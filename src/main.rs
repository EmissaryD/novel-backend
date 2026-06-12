#![allow(clippy::collapsible_if, clippy::too_many_arguments)]

mod app;
mod common;
mod config;
mod features;
mod middleware;
mod pkg;
mod state;

use crate::{
    app::build_app,
    common::error::{AppError, AppResult},
    config::AppConfig,
};

#[tokio::main]
async fn main() {
    if let Err(err) = bootstrap().await {
        eprintln!("startup error: {err}");
        std::process::exit(1);
    }
}

async fn bootstrap() -> AppResult<()> {
    let config = AppConfig::from_env()?;
    init_tracing(&config)?;

    let bind_address = config.bind_address();
    let app = build_app(config).await?;
    let listener = tokio::net::TcpListener::bind(&bind_address)
        .await
        .map_err(|err| AppError::internal(format!("绑定地址失败: {err}")))?;

    tracing::info!(address = %bind_address, "service started");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|err| AppError::internal(format!("服务运行失败: {err}")))
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }

    tracing::info!("shutdown signal received, starting graceful shutdown");
}

fn init_tracing(config: &AppConfig) -> AppResult<()> {
    let env_filter = tracing_subscriber::EnvFilter::try_new(config.log_level.clone())
        .or_else(|_| tracing_subscriber::EnvFilter::try_new("info"))
        .map_err(|err| AppError::internal(format!("日志初始化失败: {err}")))?;

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .compact()
        .try_init()
        .map_err(|err| AppError::internal(format!("日志订阅失败: {err}")))?;

    Ok(())
}
