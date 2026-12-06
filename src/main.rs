mod ecosystem;
mod logs;
mod static_ui;
mod termux;
mod tweaks;

use axum::{
    routing::{get, post},
    Router,
};


use serde::Serialize;
use std::{
    net::SocketAddr,
    sync::OnceLock,
    time::Instant,
};
use tokio::sync::Mutex;
use tower_http::cors::CorsLayer;

pub const TERMUX_PREFIX: &str = "/data/data/com.termux/files/usr";
pub const TERMUX_HOME: &str = "/data/data/com.termux/files/home";
pub const TERMUX_PATH: &str = "/data/data/com.termux/files/usr/bin:/system/bin";
pub const NODE_BIN: &str = "/data/data/com.termux/files/usr/bin/node";
pub const PM2_SCRIPT: &str = "/data/data/com.termux/files/usr/lib/node_modules/pm2/bin/pm2";
pub const LISTEN_PORT: u16 = 8480;

#[derive(Serialize)]
pub struct CmdResult {
    pub status: &'static str,
    pub output: String,
}

pub struct ProcessCache {
    pub fetched_at: Option<Instant>,
    pub data: serde_json::Value,
}

static PROCESS_CACHE: OnceLock<Mutex<ProcessCache>> = OnceLock::new();

pub fn process_cache() -> &'static Mutex<ProcessCache> {
    PROCESS_CACHE.get_or_init(|| {
        Mutex::new(ProcessCache {
            fetched_at: None,
            data: serde_json::json!([]),
        })
    })
}

pub async fn invalidate_process_cache() {
    let mut cache = process_cache().lock().await;
    cache.fetched_at = None;
}

#[tokio::main]
async fn main() {
    println!(
        "Starting Termux & PM2 Service Daemon on port {}...",
        LISTEN_PORT
    );

    let app = Router::new()

    .route("/api/system", get(tweaks::get_system_telemetry))
    .route("/api/ecosystem/ports", get(ecosystem::get_ecosystem_ports))
        .route("/api/processes", get(termux::list_processes))
        .route("/api/process/:action/:name", post(termux::process_action))
       .route("/api/icons/:filename", get(tweaks::get_local_icon))
        .route("/api/pm2/save", post(termux::pm2_save))
        .route(
            "/api/ecosystem",
            get(ecosystem::get_ecosystem).post(ecosystem::save_and_apply_ecosystem),
        )
        .route(
            "/api/ecosystem/import/:name",
            post(ecosystem::import_process_to_ecosystem),
        )
        .route("/api/tweaks/phantom-killer", post(tweaks::disable_phantom_killer))
        .route("/api/logs/ws", get(logs::ws_handler))
        .fallback(static_ui::static_handler)
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([0, 0, 0, 0], LISTEN_PORT));
    println!("Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}