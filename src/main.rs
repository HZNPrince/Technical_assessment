mod app;
mod auth;
mod cache;
mod config;
mod db;
mod email;
mod error;
mod tasks;
mod users;

use anyhow::Context;
use config::Config;
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            "task_system=debug,tower_http=info".into()
        }))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env()?;
    let state = app::AppState::new(config.clone()).await?;
    let router = app::router(state);
    let addr: SocketAddr = format!("{}:{}", config.app_host, config.app_port)
        .parse()
        .context("invalid APP_HOST/APP_PORT")?;

    tracing::info!(%addr, "starting task_system API");
    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
