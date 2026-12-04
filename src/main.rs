//! 3x-rust — Lean Rust port of 3x-ui panel with sing-box proxy engine.
//!
//! Architecture:
//!   Rust panel (Axum REST API + SQLite/Postgres) supervises a sing-box
//!   child process as the proxy engine. All protocol complexity (VLESS,
//!   VMess, Shadowsocks, Trojan, WireGuard, Hysteria2, TUIC, REALITY)
//!   is handled by sing-box.
//!
//! Resource target: 0.25 vCPU / 0.5 GB RAM
//!   Panel idle:  ~5-10 MB RSS
//!   sing-box idle: ~20-30 MB RSS
//!   Under load:   ~50-90 MB total

#![warn(clippy::all, clippy::pedantic)]
#![allow(clippy::module_name_repetitions, clippy::missing_errors_doc)]

use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Context;
use clap::Parser;
use tokio::signal;
use tracing::{info, warn};

mod config;
mod db;
mod proxy;
mod tgbot;
mod util;
mod web;

/// CLI arguments for 3x-rust.
#[derive(Parser, Debug)]
#[command(name = "3x-rust", version, about = "Lean proxy management panel")]
struct Args {
    #[arg(short, long, default_value = ".env")]
    config: String,
    #[arg(short, long)]
    database_url: Option<String>,
    #[arg(short, long, default_value = "127.0.0.1:2053")]
    bind: SocketAddr,
    #[arg(long)]
    singbox_bin: Option<String>,
    #[arg(long, default_value_t = true)]
    migrate: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Use eprintln for early startup so container logs capture it
    eprintln!("[3x-rust] Initializing...");

    let args = Args::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .with_target(true)
        .init();

    info!("3x-rust v{} starting", env!("CARGO_PKG_VERSION"));

    let settings = config::Settings::load(&args.config)
        .context("Failed to load configuration")?;
    info!("Configuration loaded");

    let settings = settings.apply_overrides(args.database_url, args.singbox_bin, args.bind);

    info!("Connecting to database: {}", mask_sqlite_path(&settings.database_url));
    let db_pool = db::Pool::connect(&settings.database_url)
        .await
        .context("Failed to connect to database")?;
    info!("Database connected");

    if args.migrate {
        info!("Running database migrations...");
        db::migrate::run(db_pool.inner())
            .await
            .context("Failed to run database migrations")?;
        info!("Database migrations applied");
    }

    info!(
        "Starting sing-box (binary: {})...",
        settings.singbox_bin
    );
    let singbox = proxy::SingBoxSupervisor::new(
        &settings.singbox_bin,
        &settings.singbox_config_path,
        settings.singbox_api_addr,
    );
    singbox.start().await?;
    info!("sing-box supervisor started");

    let bind_addr = settings.bind_addr;

    let singbox = Arc::new(singbox);
    let app_state = web::AppState {
        db: db_pool.clone(),
        settings: Arc::new(settings),
        singbox: singbox.clone(),
    };

    let app = web::build_router(app_state);

    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .context("Failed to bind HTTP listener")?;

    info!("Panel listening on http://{bind_addr}");
    eprintln!("[3x-rust] Ready on http://{bind_addr}");

    axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("HTTP server error")?;

    info!("Shutting down sing-box...");
    singbox.stop().await?;

    Ok(())
}

fn mask_sqlite_path(url: &str) -> &str {
    // Just show the scheme for logging, not the full path
    if url.starts_with("sqlite://") {
        "sqlite://<database>"
    } else if url.starts_with("postgres://") {
        "postgres://<host>/<db>"
    } else {
        url
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => { warn!("Received SIGINT"); }
        _ = terminate => { warn!("Received SIGTERM"); }
    }
}
