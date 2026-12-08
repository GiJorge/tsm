use crate::{
    invalidate_process_cache, process_cache, CmdResult, NODE_BIN, PM2_SCRIPT, TERMUX_HOME,
    TERMUX_PATH, TERMUX_PREFIX,
};
use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::Duration;

#[derive(Deserialize, Default)]
pub struct ProcessActionQuery {
    pub kill_lingering: Option<bool>,
}

#[derive(Deserialize, Default)]
pub struct ProcessActionBody {
    pub kill_lingering: Option<bool>,
}

fn shell_escape_single(s: &str) -> String {
    s.replace('\'', "'\\''")
}

fn is_root_uid() -> bool {
    fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|uid| uid.parse::<u32>().ok())
        })
        .map(|uid| uid == 0)
        .unwrap_or(false)
}

fn script_pattern_for_service(name: &str) -> String {
    let target = name.trim();
    if target.is_empty() {
        return String::new();
    }

    let path = format!("{}/ecosystem.config.js", TERMUX_HOME);
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };

    let mut current_name: Option<String> = None;
    let mut current_script: Option<String> = None;

    for line in content.lines() {
        let trimmed = line.trim().trim_end_matches(',');
        if trimmed == "{" {
            current_name = None;
            current_script = None;
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            let key = k.trim().trim_matches('"').trim_matches('\'');
            let val = v.trim().trim_matches('"').trim_matches('\'');
            match key {
                "name" => current_name = Some(val.to_string()),
                "script" => current_script = Some(val.to_string()),
                _ => {}
            }
        }
        if let Some(ref n) = current_name {
            if n == target {
                if let Some(ref s) = current_script {
                    let base = PathBuf::from(s)
                        .file_name()
                        .and_then(|os| os.to_str())
                        .unwrap_or("")
                        .trim()
                        .to_lowercase();
                    if !base.is_empty() && base != "su" && base != "sh" {
                        return base;
                    }
                }
            }
        }
    }

    String::new()
}

fn kill_lingering_processes(name: &str) -> String {
    let target = name.trim();
    if target.is_empty() {
        return String::new();
    }

    let lower_target = target.to_lowercase();
    let script_base = script_pattern_for_service(target);

    if lower_target == "tsm" || script_base == "termux-service-manager" {
        return format!(
            "[pkill {}] skipped self-termination of termux-service-manager; use PM2 restart/stop",
            target
        );
    }

    let helper_script = format!(
        r#"#!/system/bin/sh
T1="{0}"
T2="{1}"
MYPID=$$
MYPPID=$PPID

for p in /proc/[0-9]*; do
    pid="${{p#/proc/}}"
    [ "$pid" = "$MYPID" ] && continue
    [ "$pid" = "$MYPPID" ] && continue

    cmd=$(cat "$p/cmdline" 2>/dev/null | tr '\0' ' ' | tr '[:upper:]' '[:lower:]')
    comm=$(cat "$p/comm" 2>/dev/null | tr '[:upper:]' '[:lower:]')

    case "$cmd" in
        *termux-service-manager*|*pm2*) continue ;;
    esac

    matched=0
    case "$comm $cmd" in
        *"$T1"*) matched=1 ;;
    esac
    if [ "$matched" -eq 0 ] && [ -n "$T2" ]; then
        case "$comm $cmd" in
            *"$T2"*) matched=1 ;;
        esac
    fi

    if [ "$matched" -eq 1 ]; then
        kill -9 "$pid" 2>/dev/null || true
    fi
done
"#,
        shell_escape_single(&lower_target),
        shell_escape_single(&script_base)
    );

    let helper_path = "/data/local/tmp/tsm_pkill_helper.sh";
    if let Err(e) = fs::write(helper_path, &helper_script) {
        return format!("[pkill {}] write error: {}", target, e);
    }

    let _ = Command::new("su")
        .arg("-c")
        .arg(format!("chmod +x {}", helper_path))
        .output();

    let output = if is_root_uid() {
        Command::new("sh").arg(helper_path).output()
    } else {
        Command::new("su").arg("-c").arg(helper_path).output()
    };

    thread::sleep(Duration::from_millis(350));
    let _ = fs::remove_file(helper_path);

    match output {
        Ok(_) => format!("[pkill {}] cleared lingering processes", target),
        Err(err) => format!("[pkill {}] failed: {}", target, err),
    }
}

fn read_ppid(pid: &str) -> Option<String> {
    let status = fs::read_to_string(format!("/proc/{}/status", pid)).ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("PPid:") {
            return Some(rest.trim().to_string());
        }
    }
    None
}

fn read_cmdline_lower(pid: &str) -> String {
    let Ok(raw) = fs::read(format!("/proc/{}/cmdline", pid)) else {
        return String::new();
    };
    String::from_utf8_lossy(&raw)
        .replace('\0', " ")
        .trim()
        .to_lowercase()
}

fn has_pm2_ancestor(start_pid: &str) -> bool {
    let mut cur = start_pid.to_string();
    for _ in 0..8 {
        if cur.is_empty() || cur == "0" || cur == "1" {
            break;
        }
        let cmd = read_cmdline_lower(&cur);
        if cmd.contains("pm2") || cmd.contains("god daemon") {
            return true;
        }
        let Some(ppid) = read_ppid(&cur) else {
            break;
        };
        cur = ppid;
    }
    false
}

fn find_external_process_match(name: &str) -> Option<String> {
    let target = name.trim().to_lowercase();
    if target.is_empty() || target == "tsm" {
        return None;
    }

    let script_pat = script_pattern_for_service(name);
    let entries = fs::read_dir("/proc").ok()?;

    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let pid_str = file_name.to_string_lossy().to_string();
        if !pid_str.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }

        let cmdline = read_cmdline_lower(&pid_str);
        if cmdline.is_empty()
            || cmdline.contains("termux-service-manager")
            || cmdline.contains("/pm2")
            || cmdline.contains("pm2 ")
        {
            continue;
        }

        if has_pm2_ancestor(&pid_str) {
            continue;
        }

        let matches_name = cmdline.contains(&target);
        let matches_script = !script_pat.is_empty() && cmdline.contains(&script_pat);

        if matches_name || matches_script {
            let short_cmd: String = cmdline.chars().take(90).collect();
            return Some(format!("PID {} ({})", pid_str, short_cmd));
        }
    }

    None
}

fn stop_looping_pm2_app(name: &str, reason: &str) -> String {
    let _ = exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, "stop", name]);
    format!(
        "UNMANAGED_RUNNING: '{}' is already running outside PM2 ({}). Stopped PM2 restart loop.",
        name, reason
    )
}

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
pub async fn process_action(
    Path((action, name)): Path<(String, String)>,
    Query(query): Query<ProcessActionQuery>,
    body: Option<Json<ProcessActionBody>>,
) -> impl IntoResponse {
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

    let kill_lingering = query
        .kill_lingering
        .or_else(|| body.and_then(|b| b.kill_lingering))
        .unwrap_or(false);

 let mut prefix_notes = Vec::new();
if (action == "restart" || action == "stop") && kill_lingering {
    let note = if action == "restart" {
        kill_port_holder_and_lingering(&name)
    } else {
        kill_lingering_processes(&name)
    };
    if !note.is_empty() {
        prefix_notes.push(note);
    }
}

    match exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, &action, &name]) {
        Ok(out) => {
            invalidate_process_cache().await;

            if action == "delete" {
                let _ = exec_termux_cmd(NODE_BIN, &[PM2_SCRIPT, "save", "--force"]);
            }

            let combined = if prefix_notes.is_empty() {
                out
            } else {
                format!("{}\n{}", prefix_notes.join("\n"), out)
            };

            (
                StatusCode::OK,
                Json(CmdResult {
                    status: "ok",
                    output: combined,
                }),
            )
                .into_response()
        }
        Err(err) => {
            if (action == "start" || action == "restart") && !kill_lingering {
                if let Some(ext_info) = find_external_process_match(&name) {
                    invalidate_process_cache().await;
                    let msg = stop_looping_pm2_app(&name, &ext_info);
                    return (
                        StatusCode::CONFLICT,
                        Json(CmdResult {
                            status: "error",
                            output: msg,
                        }),
                    )
                        .into_response();
                }
            }

            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(CmdResult {
                    status: "error",
                    output: err,
                }),
            )
                .into_response()
        }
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


fn port_for_service(name: &str) -> Option<u16> {
    let target = name.trim();
    if target.is_empty() {
        return None;
    }

    let path = format!("{}/ecosystem.config.js", TERMUX_HOME);
    let content = fs::read_to_string(path).ok()?;

    let mut current_name: Option<String> = None;
    let mut current_port: Option<u16> = None;

    for line in content.lines() {
        let trimmed = line.trim().trim_end_matches(',');
        if trimmed == "{" {
            current_name = None;
            current_port = None;
            continue;
        }
        if trimmed.starts_with('}') {
            if current_name.as_deref() == Some(target) {
                return current_port;
            }
            current_name = None;
            current_port = None;
            continue;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            let key = k.trim().trim_matches('"').trim_matches('\'');
            let val = v.trim().trim_end_matches(',').trim().trim_matches('"').trim_matches('\'');
            match key {
                "name" => current_name = Some(val.to_string()),
                "port" => current_port = val.parse::<u16>().ok(),
                _ => {}
            }
        }
    }

    None
}

fn kill_port_holder_and_lingering(name: &str) -> String {
    let mut notes = Vec::new();

    if let Some(port) = port_for_service(name) {
        let cmd = format!(
            "ss -ltnp 2>/dev/null | grep -E ':{0}\\b' | sed -n 's/.*pid=\\([0-9][0-9]*\\).*/\\1/p' | sort -u | while read pid; do \
                [ -z \"$pid\" ] && continue; \
                cmdline=$(cat /proc/$pid/cmdline 2>/dev/null | tr '\\0' ' '); \
                case \"$cmdline\" in *termux-service-manager*|*pm2*) continue ;; esac; \
                kill -9 \"$pid\" 2>/dev/null && echo \"killed pid=$pid on :{0}\"; \
            done",
            port
        );

        let out = if is_root_uid() {
            Command::new("sh").arg("-c").arg(&cmd).output()
        } else {
            Command::new("su")
                .arg("-c")
                .arg(format!("sh -c '{}'", shell_escape_single(&cmd)))
                .output()
        };

        thread::sleep(Duration::from_millis(250));

        match out {
            Ok(res) => {
                let s = String::from_utf8_lossy(&res.stdout).trim().to_string();
                if !s.is_empty() {
                    notes.push(s);
                } else {
                    notes.push(format!("checked :{0} (no non-tsm listener killed)", port));
                }
            }
            Err(e) => notes.push(format!("port :{0} check failed: {1}", port, e)),
        }
    }

    let pkill_note = kill_lingering_processes(name);
    if !pkill_note.is_empty() {
        notes.push(pkill_note);
    }

    notes.join(" | ")
}