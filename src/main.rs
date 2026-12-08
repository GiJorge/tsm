mod ecosystem;
mod logs;
mod static_ui;
mod termux;
mod tweaks;

use axum::{
    routing::{get, post},
    Router,
    extract::{Path, Query}, Json,
    http::StatusCode, response::IntoResponse
};




#[derive(Serialize)]
pub struct EcosystemFilesResponse {
    pub files: Vec<String>,
}

use serde::{Deserialize, Serialize};
//use std::{env, fs, path::PathBuf}


use std::{
    net::SocketAddr,
    sync::OnceLock,
    time::Instant,
    env, fs, path::PathBuf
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

#[derive(Deserialize)]
pub struct LogQuery {
    pub lines: Option<usize>,
    pub file: Option<String>,
}

#[derive(Serialize)]
pub struct ServiceLogResponse {
    pub service: String,
    pub active_file: String,
    pub available_files: Vec<String>,
    pub content: String,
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
    .route("/api/logs/:name", axum::routing::get(get_service_logs))
    .route("/api/ecosystem/ports", get(ecosystem::get_ecosystem_ports))
        .route("/api/processes", get(termux::list_processes))
        .route("/api/process/:action/:name", post(termux::process_action))
       .route("/api/icons/:filename", get(tweaks::get_local_icon))
        .route("/api/pm2/save", post(termux::pm2_save))
        .route(
            "/api/ecosystem",
            get(ecosystem::get_ecosystem).post(ecosystem::save_and_apply_ecosystem),
        )
        .route("/api/priority", axum::routing::get(get_priority_override))
        .route(
            "/api/ecosystem/import/:name",
            post(ecosystem::import_process_to_ecosystem),
        )
        .route("/api/ecosystem/files", axum::routing::get(list_ecosystem_files))
        .route("/api/tweaks/phantom-killer", post(tweaks::disable_phantom_killer))
        .route("/api/logs/ws", get(logs::ws_handler))
        .fallback(static_ui::static_handler)
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([0, 0, 0, 0], LISTEN_PORT));
    println!("Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

fn pm2_logs_dir() -> PathBuf {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(pm2_home) = env::var("PM2_HOME") {
        candidates.push(PathBuf::from(pm2_home).join("logs"));
    }

    candidates.push(PathBuf::from("/data/data/com.termux/files/home/.pm2/logs"));

    if let Ok(home) = env::var("HOME") {
        candidates.push(PathBuf::from(home).join(".pm2").join("logs"));
    }

    candidates.push(PathBuf::from("/root/.pm2/logs"));

    for dir in &candidates {
        if dir.exists() {
            if let Ok(mut entries) = fs::read_dir(dir) {
                if entries.next().is_some() {
                    return dir.clone();
                }
            }
        }
    }

    candidates
        .into_iter()
        .find(|d| d.exists())
        .unwrap_or_else(|| PathBuf::from("/data/data/com.termux/files/home/.pm2/logs"))
}

fn tail_lines(text: &str, max_lines: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

pub async fn get_service_logs(
    Path(name): Path<String>,
    Query(query): Query<LogQuery>,
) -> Json<ServiceLogResponse> {
    let logs_dir = pm2_logs_dir();
    let max_lines = query.lines.unwrap_or(200).clamp(10, 2000);

    let safe_prefix = format!("{}-", name);
    let mut matching_files: Vec<String> = Vec::new();

    if let Ok(entries) = fs::read_dir(&logs_dir) {
        for entry in entries.flatten() {
            let file_name = entry.file_name().to_string_lossy().to_string();
            if file_name.starts_with(&safe_prefix) || file_name.starts_with(&format!("{}_", name)) {
                matching_files.push(file_name);
            }
        }
    }

    // Sort newest/most relevant first (out/error logs first, then rotated names descending)
    matching_files.sort_by(|a, b| b.cmp(a));

    let chosen_file = if let Some(req_file) = query.file {
        if matching_files.contains(&req_file) {
            req_file
        } else {
            matching_files.first().cloned().unwrap_or_default()
        }
    } else {
        matching_files
            .iter()
            .find(|f| f.ends_with("-out.log") || f.ends_with("-error.log"))
            .cloned()
            .or_else(|| matching_files.first().cloned())
            .unwrap_or_default()
    };

    let content = if !chosen_file.is_empty() {
        let full_path = logs_dir.join(&chosen_file);
        if chosen_file.ends_with(".gz") {
            format!("[compressed archive: {} — decompress to inspect]", chosen_file)
        } else {
            match fs::read_to_string(&full_path) {
                Ok(raw) => tail_lines(&raw, max_lines),
                Err(e) => format!("[error reading {}]: {}", chosen_file, e),
            }
        }
    } else {
        format!("No log files found for '{}' in {}", name, logs_dir.display())
    };

    Json(ServiceLogResponse {
        service: name,
        active_file: chosen_file,
        available_files: matching_files,
        content,
    })
}


fn collect_ecosystem_files_in(dir: &PathBuf, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else { return; };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file() {
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.starts_with("ecosystem") && name.ends_with(".js") {
                    let full = path.to_string_lossy().to_string();
                    if !out.contains(&full) {
                        out.push(full);
                    }
                }
            }
        }
    }
}

pub async fn list_ecosystem_files() -> Json<EcosystemFilesResponse> {
    let mut files: Vec<String> = Vec::new();
    let search_dirs = vec![
        PathBuf::from("/data/data/com.termux/files/home"),
        PathBuf::from("/data/data/com.termux/files/home/.suroot"),
        PathBuf::from("/root"),
    ];

    for dir in &search_dirs {
        collect_ecosystem_files_in(dir, &mut files);
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let sub = entry.path();
                if sub.is_dir() {
                    collect_ecosystem_files_in(&sub, &mut files);
                }
            }
        }
    }

    files.sort();
    Json(EcosystemFilesResponse { files })
}


fn priority_file_path() -> Option<PathBuf> {
    if let Ok(custom) = std::env::var("TSM_PRIORITY_FILE") {
        if !custom.trim().is_empty() {
            return Some(PathBuf::from(custom));
        }
    }
    std::env::var("HOME")
        .ok()
        .map(|home| PathBuf::from(home).join(".config/tsm/priority.json"))
}

async fn get_priority_override() -> impl IntoResponse {
    let Some(path) = priority_file_path() else {
        return StatusCode::NO_CONTENT.into_response();
    };

    let Ok(content) = tokio::fs::read_to_string(&path).await else {
        return StatusCode::NO_CONTENT.into_response();
    };

    match serde_json::from_str::<Vec<String>>(&content) {
        Ok(list) => Json(list).into_response(),
        Err(_) => StatusCode::NO_CONTENT.into_response(),
    }
}