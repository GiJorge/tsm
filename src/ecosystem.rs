use crate::{
    invalidate_process_cache, termux::exec_termux_cmd, CmdResult, NODE_BIN, PM2_SCRIPT,
};
use axum::{
    extract::{Json as AxumJson, Path},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use std::collections::HashMap;
pub const DEFAULT_ECOSYSTEM_CONFIG: &str = r#"module.exports = {
  apps: [
    {
      name: "wismed",
      script: "./wismed",
      cwd: "/data/data/com.termux/files/home/wismed",
      interpreter: "none",
      autorestart: true,
      restart_delay: 5000,
      env: {
        TZ: "Etc/GMT-3",
        USER_CREATION: "true"
      }
    }
  ]
};
"#;

#[derive(Serialize)]
pub struct EcosystemReadResponse {
    pub path: String,
    pub content: String,
}

#[derive(Deserialize)]
pub struct EcosystemSaveRequest {
    pub path: Option<String>,
    pub content: String,
}

fn resolve_ecosystem_path(custom_path: Option<&str>) -> Result<PathBuf, String> {
    let raw = custom_path
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("/data/data/com.termux/files/home/ecosystem.config.js");

    let path = PathBuf::from(raw);
    if !path.is_absolute() {
        return Err("Ecosystem config path must be an absolute path".to_string());
    }

    let allowed_roots = ["/data/data/com.termux/files/home", "/data/local/tmp"];
    let path_str = path.to_string_lossy();
    if !allowed_roots.iter().any(|root| path_str.starts_with(root)) {
        return Err("Ecosystem config path must be under Termux home or /data/local/tmp".to_string());
    }

    Ok(path)
}





fn js_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}
fn parse_port_from_value(raw_val: &str) -> Option<u16> {
    let cleaned = raw_val
        .trim()
        .trim_end_matches(',')
        .trim()
        .trim_matches('"')
        .trim_matches('\'');

    // Direct port number like "3000" or 3000
    if let Ok(port) = cleaned.parse::<u16>() {
        return Some(port);
    }

    // Address format like "0.0.0.0:8787" or "127.0.0.1:8787" or ":8787"
    if let Some((_, port_str)) = cleaned.rsplit_once(':') {
        if let Ok(port) = port_str.trim().parse::<u16>() {
            return Some(port);
        }
    }

    None
}

fn extract_port_from_block(block: &str) -> Option<u16> {
    // 1. Check `PORT` or `*_ADDR` / `*_URL` / `ADDR` / `HOST` inside env
    for line in block.lines() {
        let trimmed = line.trim();
        if let Some((key_part, val_part)) = trimmed.split_once(':') {
            let key = key_part
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_uppercase();

            if key == "PORT"
                || key == "BM_ADDR"
                || key.ends_with("_ADDR")
                || key == "ADDR"
                || key == "LISTEN_ADDR"
            {
                if let Some(port) = parse_port_from_value(val_part) {
                    return Some(port);
                }
            }
        }
    }

    // 2. Check `--port 3000`, `--port=3000`, or `-p 3000` in args/script
    let tokens: Vec<String> = block
        .split(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == ',')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    for (i, tok) in tokens.iter().enumerate() {
        if tok == "--port" || tok == "-p" {
            if let Some(next) = tokens.get(i + 1) {
                if let Ok(port) = next.parse::<u16>() {
                    return Some(port);
                }
            }
        } else if let Some(val) = tok.strip_prefix("--port=") {
            if let Ok(port) = val.parse::<u16>() {
                return Some(port);
            }
        }
    }

    None
}

fn parse_ecosystem_ports(content: &str) -> HashMap<String, u16> {
    let mut map = HashMap::new();
    let mut search_from = 0;

    while let Some(name_rel) = content[search_from..].find("name:") {
        let name_pos = search_from + name_rel;
        if let Some(obj_start) = content[..name_pos].rfind('{') {
            let mut depth = 0i32;
            let mut obj_end = None;
            for (idx, ch) in content[obj_start..].char_indices() {
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            obj_end = Some(obj_start + idx + ch.len_utf8());
                            break;
                        }
                    }
                    _ => {}
                }
            }

            if let Some(end) = obj_end {
                let block = &content[obj_start..end];
                let app_name = block
                    .lines()
                    .find(|l| l.trim().starts_with("name:"))
                    .and_then(|l| l.split(':').nth(1))
                    .map(|v| {
                        v.trim()
                            .trim_end_matches(',')
                            .trim()
                            .trim_matches('"')
                            .trim_matches('\'')
                            .to_string()
                    });

                if let (Some(name), Some(port)) = (app_name, extract_port_from_block(block)) {
                    if !name.is_empty() {
                        map.insert(name, port);
                    }
                }
                search_from = end;
                continue;
            }
        }
        search_from = name_pos + 5;
    }

    map
}

/// GET /api/ecosystem/ports
pub async fn get_ecosystem_ports() -> impl IntoResponse {
    let path = match resolve_ecosystem_path(None) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(CmdResult {
                    status: "error",
                    output: e,
                }),
            )
                .into_response();
        }
    };

    let content = fs::read_to_string(&path).unwrap_or_default();
    let ports = parse_ecosystem_ports(&content);
    (StatusCode::OK, Json(ports)).into_response()
}

fn format_app_entry(proc_json: &serde_json::Value) -> Option<(String, String)> {
    let name = proc_json.get("name")?.as_str()?.trim().to_string();
    if name.is_empty() {
        return None;
    }

    let env = proc_json.get("pm2_env")?;
    let script_raw = env
        .get("pm_exec_path")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let cwd = env
        .get("pm_cwd")
        .and_then(|v| v.as_str())
        .unwrap_or("/data/data/com.termux/files/home");

    let script = if !cwd.is_empty() && script_raw.starts_with(cwd) {
        let rel = script_raw[cwd.len()..].trim_start_matches('/');
        if rel.is_empty() {
            script_raw.to_string()
        } else {
            format!("./{}", rel)
        }
    } else {
        script_raw.to_string()
    };

    let interpreter = env
        .get("exec_interpreter")
        .and_then(|v| v.as_str())
        .unwrap_or("none");

    let autorestart = env
        .get("autorestart")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);

    let restart_delay = env
        .get("restart_delay")
        .and_then(|v| v.as_u64())
        .unwrap_or(5000);

    let interesting_keys = ["TZ", "USER_CREATION", "PORT", "NODE_ENV"];
    let mut env_lines = Vec::new();
    for key in interesting_keys {
        if let Some(val) = env.get(key) {
            let val_str = match val {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Bool(b) => b.to_string(),
                serde_json::Value::Number(n) => n.to_string(),
                _ => continue,
            };
            env_lines.push(format!("        {}: \"{}\"", key, js_escape(&val_str)));
        }
    }

    let env_block = if env_lines.is_empty() {
        "      env: {}".to_string()
    } else {
        format!("      env: {{\n{}\n      }}", env_lines.join(",\n"))
    };

    let entry = format!(
        "    {{\n      name: \"{}\",\n      script: \"{}\",\n      cwd: \"{}\",\n      interpreter: \"{}\",\n      autorestart: {},\n      restart_delay: {},\n{}\n    }}",
        js_escape(&name),
        js_escape(&script),
        js_escape(cwd),
        js_escape(interpreter),
        autorestart,
        restart_delay,
        env_block
    );

    Some((name, entry))
}

fn upsert_app_into_config(existing_content: &str, app_name: &str, new_entry: &str) -> String {
    let trimmed = existing_content.trim();
    if trimmed.is_empty() {
        return format!(
            "module.exports = {{\n  apps: [\n{}\n  ]\n}};\n",
            new_entry
        );
    }

    let name_pattern = format!("name: \"{}\"", app_name);
    if let Some(name_pos) = existing_content.find(&name_pattern) {
        if let Some(obj_start) = existing_content[..name_pos].rfind('{') {
            let mut depth = 0i32;
            let mut obj_end = None;
            for (idx, ch) in existing_content[obj_start..].char_indices() {
                match ch {
                    '{' => depth += 1,
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            obj_end = Some(obj_start + idx + ch.len_utf8());
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if let Some(end) = obj_end {
                let mut updated = String::new();
                updated.push_str(&existing_content[..obj_start]);
                updated.push_str(new_entry);
                updated.push_str(&existing_content[end..]);
                return updated;
            }
        }
    }

    if let Some(apps_pos) = existing_content.find("apps") {
        if let Some(bracket_rel) = existing_content[apps_pos..].find('[') {
            let open_bracket = apps_pos + bracket_rel;
            let mut depth = 0i32;
            for (idx, ch) in existing_content[open_bracket..].char_indices() {
                match ch {
                    '[' => depth += 1,
                    ']' => {
                        depth -= 1;
                        if depth == 0 {
                            let close_bracket = open_bracket + idx;
                            let inside = existing_content[open_bracket + 1..close_bracket].trim();
                            let prefix = if inside.is_empty() {
                                format!("\n{}\n  ", new_entry)
                            } else {
                                format!(",\n{}\n  ", new_entry)
                            };
                            let mut updated = String::new();
                            updated.push_str(&existing_content[..close_bracket]);
                            updated.push_str(&prefix);
                            updated.push_str(&existing_content[close_bracket..]);
                            return updated;
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    format!(
        "module.exports = {{\n  apps: [\n{}\n  ]\n}};\n",
        new_entry
    )
}

/// GET /api/ecosystem
pub async fn get_ecosystem() -> impl IntoResponse {
    let path = match resolve_ecosystem_path(None) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(CmdResult {
                    status: "error",
                    output: e,
                }),
            )
                .into_response();
        }
    };

    let content = fs::read_to_string(&path).unwrap_or_else(|_| DEFAULT_ECOSYSTEM_CONFIG.to_string());

    (
        StatusCode::OK,
        Json(EcosystemReadResponse {
            path: path.to_string_lossy().to_string(),
            content,
        }),
    )
        .into_response()
}

/// POST /api/ecosystem
pub async fn save_and_apply_ecosystem(
    AxumJson(payload): AxumJson<EcosystemSaveRequest>,
) -> impl IntoResponse {
    if payload.content.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(CmdResult {
                status: "error",
                output: "Ecosystem config content cannot be empty".to_string(),
            }),
        )
            .into_response();
    }

    let path = match resolve_ecosystem_path(payload.path.as_deref()) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(CmdResult {
                    status: "error",
                    output: e,
                }),
            )
                .into_response();
        }
    };

    if let Some(parent) = path.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(CmdResult {
                    status: "error",
                    output: format!("Failed to create parent dir: {}", e),
                }),
            )
                .into_response();
        }
    }

    if let Err(e) = fs::write(&path, &payload.content) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(CmdResult {
                status: "error",
                output: format!("Failed to write {}: {}", path.display(), e),
            }),
        )
            .into_response();
    }

    let path_str = path.to_string_lossy().to_string();
    match exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, "start", &path_str, "--update-env"]) {
        Ok(apply_out) => {
            invalidate_process_cache().await;
            let save_out = exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, "save", "--force"])
                .unwrap_or_else(|e| format!("(save warning: {})", e));
            (
                StatusCode::OK,
                Json(CmdResult {
                    status: "ok",
                    output: format!("{}\n{}", apply_out.trim(), save_out.trim()),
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

/// POST /api/ecosystem/import/:name
pub async fn import_process_to_ecosystem(Path(target_name): Path<String>) -> impl IntoResponse {
    let raw = match exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, "jlist"]) {
        Ok(r) => r,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(CmdResult {
                    status: "error",
                    output: e,
                }),
            )
                .into_response();
        }
    };

    let json_slice = match raw.find('[') {
        Some(idx) => &raw[idx..],
        None => "[]",
    };

    let list: Vec<serde_json::Value> = serde_json::from_str(json_slice).unwrap_or_default();
    let matched = list.into_iter().find(|item| {
        item.get("name")
            .and_then(|n| n.as_str())
            .map(|n| n == target_name)
            .unwrap_or(false)
    });

    let Some(proc_item) = matched else {
        return (
            StatusCode::NOT_FOUND,
            Json(CmdResult {
                status: "error",
                output: format!("Running PM2 process '{}' not found", target_name),
            }),
        )
            .into_response();
    };

    let Some((app_name, entry)) = format_app_entry(&proc_item) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(CmdResult {
                status: "error",
                output: "Could not extract valid config fields from process metadata".to_string(),
            }),
        )
            .into_response();
    };

    let path = match resolve_ecosystem_path(None) {
        Ok(p) => p,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(CmdResult {
                    status: "error",
                    output: e,
                }),
            )
                .into_response();
        }
    };

    let current_content =
        fs::read_to_string(&path).unwrap_or_else(|_| DEFAULT_ECOSYSTEM_CONFIG.to_string());
    let updated_content = upsert_app_into_config(&current_content, &app_name, &entry);

    if let Err(e) = fs::write(&path, &updated_content) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(CmdResult {
                status: "error",
                output: format!("Failed to write {}: {}", path.display(), e),
            }),
        )
            .into_response();
    }

    (
        StatusCode::OK,
        Json(CmdResult {
            status: "ok",
            output: format!("Added/updated '{}' in {}", app_name, path.display()),
        }),
    )
        .into_response()
}