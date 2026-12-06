use crate::{
    invalidate_process_cache, process_cache, CmdResult, NODE_BIN, PM2_SCRIPT, TERMUX_HOME,
    TERMUX_PATH, TERMUX_PREFIX,
};
use axum::{extract::Path, http::StatusCode, response::IntoResponse, Json};
use std::{process::Command, time::Duration};
use std::collections::HashMap;
use std::fs;

fn load_ecosystem_icons() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let path = format!("{}/ecosystem.config.js", TERMUX_HOME);
    let Ok(content) = fs::read_to_string(path) else {
        return map;
    };

    for block in content.split('{') {
        let mut app_name: Option<String> = None;
        let mut app_icon: Option<String> = None;

        for line in block.lines() {
            let trimmed = line.trim();
            if let Some((k, v)) = trimmed.split_once(':') {
                let key = k.trim().trim_matches('"').trim_matches('\'');
                let val = v
                    .trim()
                    .trim_end_matches(',')
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'');
                if key == "name" && !val.is_empty() {
                    app_name = Some(val.to_string());
                } else if key == "icon" && !val.is_empty() {
                    app_icon = Some(val.to_string());
                }
            }
        }

        if let (Some(name), Some(icon)) = (app_name, app_icon) {
            map.insert(name, icon);
        }
    }

    map
}

fn attach_icons_to_processes(mut value: serde_json::Value) -> serde_json::Value {
    let icons = load_ecosystem_icons();
    if icons.is_empty() {
        return value;
    }

    if let Some(arr) = value.as_array_mut() {
        for item in arr.iter_mut() {
            if let Some(obj) = item.as_object_mut() {
                let proc_name = obj
                    .get("name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                if let Some(name) = proc_name {
                    if let Some(icon) = icons.get(&name) {
                        obj.insert("icon".to_string(), serde_json::Value::String(icon.clone()));
                    }
                }
            }
        }
    }

    value
}

pub fn exec_termux_cmd(cmd: &str, args: &[&str]) -> Result<String, String> {
    let lib_dir = format!("{}/lib", TERMUX_PREFIX);

    let output = Command::new(cmd)
        .args(args)
        .env("HOME", TERMUX_HOME)
        .env("PREFIX", TERMUX_PREFIX)
        .env("LD_LIBRARY_PATH", lib_dir)
        .env("PATH", TERMUX_PATH)
        .output()
        .map_err(|e| format!("Failed to execute {}: {}", cmd, e))?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    if output.status.success() {
        Ok(stdout)
    } else {
        Err(if stderr.trim().is_empty() {
            stdout
        } else {
            stderr
        })
    }
}

/// GET /api/processes -> Returns `pm2 jlist` JSON array (cached for 15s unless invalidated)
pub async fn list_processes() -> impl IntoResponse {
    let mut cache = process_cache().lock().await;
    if let Some(last) = cache.fetched_at {
        if last.elapsed() < Duration::from_secs(15) {
            return (StatusCode::OK, Json(cache.data.clone())).into_response();
        }
    }

match exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, "jlist"]) {
        Ok(raw) => {
            let json_slice = match raw.find('[') {
                Some(idx) => &raw[idx..],
                None => "[]",
            };
            let raw_parsed: serde_json::Value =
                serde_json::from_str(json_slice).unwrap_or_else(|_| serde_json::json!([]));
            let parsed = attach_icons_to_processes(raw_parsed);
            cache.data = parsed.clone();
            cache.fetched_at = Some(std::time::Instant::now());
            (StatusCode::OK, Json(parsed)).into_response()
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(CmdResult {
                status: "error",
                output: err,
            }),
        )
            .into_response(),
    }
}

/// POST /api/process/:action/:name -> start | stop | restart | delete
pub async fn process_action(Path((action, name)): Path<(String, String)>) -> impl IntoResponse {
    let allowed = ["start", "stop", "restart", "delete"];
    if !allowed.contains(&action.as_str()) {
        return (
            StatusCode::BAD_REQUEST,
            Json(CmdResult {
                status: "error",
                output: "Invalid action".to_string(),
            }),
        )
            .into_response();
    }

    match exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, &action, &name]) {
        Ok(out) => {
            invalidate_process_cache().await;

            if action == "delete" {
                let _ = exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, "save", "--force"]);
            }
            (
                StatusCode::OK,
                Json(CmdResult {
                    status: "ok",
                    output: out,
                }),
            )
                .into_response()
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(CmdResult {
                status: "error",
                output: err,
            }),
        )
            .into_response(),
    }
}

/// POST /api/pm2/save -> Saves process dump for resurrection on boot
pub async fn pm2_save() -> impl IntoResponse {
    match exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, "save", "--force"]) {
        Ok(out) => (
            StatusCode::OK,
            Json(CmdResult {
                status: "ok",
                output: out,
            }),
        )
            .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(CmdResult {
                status: "error",
                output: err,
            }),
        )
            .into_response(),
    }
}