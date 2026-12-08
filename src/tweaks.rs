use crate::CmdResult;
//use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use std::{fs, process::Command, thread, time::Duration};

use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::IntoResponse,
     Json
};
use std::path::{Path as StdPath, PathBuf};



//const TAILSCALE_BIN: &str = "/data/adb/modules/shellscaled/bin/tailscale";
//const TAILSCALE_SOCK: &str = "/data/adb/shellscaled/run/tailscaled.sock";


 //tailscaled --tun=tailscale0 --state=/data/adb/shellscaled/state/tailscaled.state 
 //--statedir=/data/adb/shellscaled/state --socket=/data/adb/shellscaled/run/tailscaled.sock 



const TAILSCALE_BIN_CANDIDATES: &[&str] = &[
    "/data/adb/modules/shellscaled/bin/tailscale",
    "/data/data/com.termux/files/usr/share/bash-completion/completions/tailscale"
    
];

// const TAILSCALE_SOCK_CANDIDATES: &[&str] = &[
//     "/data/adb/shellscaled/run/tailscaled.sock",
//     "/data/adb/modules/shellscaled/run/tailscaled.sock",
//     "/data/data/com.termux/files/usr/var/run/tailscale/tailscaled.sock",
//     "/data/data/com.termux/files/usr/var/lib/tailscale/tailscaled.sock",
// ];

fn resolve_tailscale_bin() -> &'static str {
    TAILSCALE_BIN_CANDIDATES
        .iter()
        .copied()
        .find(|p| StdPath::new(p).exists())
        .unwrap_or(TAILSCALE_BIN_CANDIDATES[0])
}

// fn resolve_tailscale_sock() -> Option<&'static str> {
//     TAILSCALE_SOCK_CANDIDATES
//         .iter()
//         .copied()
//         .find(|p| StdPath::new(p).exists())
// }



pub async fn get_local_icon(Path(filename): Path<String>) -> impl IntoResponse {
    if filename.contains('/') || filename.contains('\\') || filename.contains("..") {
        return (StatusCode::BAD_REQUEST, "Invalid icon name").into_response();
    }

    // Check xmanager/icons under Termux home first, then current working directory ./icons
    let candidates = [
        PathBuf::from("/data/data/com.termux/files/home/xmanager/icons").join(&filename),
        PathBuf::from("./icons").join(&filename),
    ];

    let Some(file_path) = candidates.into_iter().find(|p| p.is_file()) else {
        return (StatusCode::NOT_FOUND, "Icon file not found").into_response();
    };

    let mime = match file_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        _ => "image/png",
    };

    match tokio::fs::read(&file_path).await {
        Ok(bytes) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, mime)],
            bytes,
        )
            .into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Failed to read icon").into_response(),
    }
}



#[derive(Serialize)]
pub struct SystemTelemetry {
    pub cpu_load: String,
    pub ram_usage: String,
    pub battery_state: String,
    pub is_root: bool,
    pub tailscale_up: bool,
}


fn parse_tailscale_is_up(raw: &str) -> bool {
    let json_slice = match raw.find('{') {
        Some(idx) => &raw[idx..],
        None => return false,
    };

    if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_slice) {
        let backend_running = val
            .get("BackendState")
            .and_then(|v| v.as_str())
            .map(|s| s.eq_ignore_ascii_case("Running"))
            .unwrap_or(false);

        let self_online = val
            .get("Self")
            .and_then(|s| s.get("Online"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        return backend_running || self_online;
    }

    false
}

fn run_tailscale_status_cmd(use_su: bool) -> Option<String> {
    let bin = resolve_tailscale_bin();
    if !StdPath::new(bin).exists() {
        return None;
    }

    let output = if !use_su {
        Command::new(bin).args(["status", "--json"]).output().ok()?
    } else {
        let cmd_str = format!(
            "'{}' status --json",
            bin.replace('\'', "'\\''")
        );
        Command::new("su").arg("-c").arg(cmd_str).output().ok()?
    };

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    if stdout.contains("\"BackendState\"") {
        Some(stdout)
    } else {
        None
    }
}


fn read_tailscale_status(is_root: bool) -> bool {
    if is_root {
        if let Some(out) = run_tailscale_status_cmd(false) {
            return parse_tailscale_is_up(&out);
        }
    }

    if let Some(out) = run_tailscale_status_cmd(false) {
        return parse_tailscale_is_up(&out);
    }

    if let Some(out) = run_tailscale_status_cmd(true) {
        return parse_tailscale_is_up(&out);
    }

    has_tailscale_android_vpn() || has_tailscale_cgnat_ip()
}


fn read_ram_usage() -> String {
    let Ok(content) = fs::read_to_string("/proc/meminfo") else {
        return "N/A".to_string();
    };

    let mut total_kb: u64 = 0;
    let mut avail_kb: u64 = 0;

    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
        }
    }

    if total_kb == 0 {
        return "N/A".to_string();
    }

    let used_gb = total_kb.saturating_sub(avail_kb) as f64 / (1024.0 * 1024.0);
    let total_gb = total_kb as f64 / (1024.0 * 1024.0);
    format!("{:.1} / {:.1} GB", used_gb, total_gb)
}

fn read_cpu_snapshot() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/stat").ok()?;
    let cpu_line = content.lines().next()?;
    let vals: Vec<u64> = cpu_line
        .split_whitespace()
        .skip(1)
        .filter_map(|v| v.parse().ok())
        .collect();
    if vals.len() < 4 {
        return None;
    }
    let idle = vals[3] + vals.get(4).copied().unwrap_or(0);
    let total: u64 = vals.iter().sum();
    Some((idle, total))
}

fn read_loadavg_value() -> Option<f64> {
    let content = fs::read_to_string("/proc/loadavg").ok()?;
    content.split_whitespace().next()?.parse::<f64>().ok()
}

fn online_cpu_cores() -> f64 {
    if let Ok(online) = fs::read_to_string("/sys/devices/system/cpu/online") {
        let mut count = 0usize;
        for part in online.trim().split(',') {
            if let Some((a, b)) = part.split_once('-') {
                if let (Ok(start), Ok(end)) = (a.trim().parse::<usize>(), b.trim().parse::<usize>()) {
                    count += end.saturating_sub(start) + 1;
                }
            } else if part.trim().parse::<usize>().is_ok() {
                count += 1;
            }
        }
        if count > 0 {
            return count as f64;
        }
    }

    std::thread::available_parallelism()
        .map(|n| n.get() as f64)
        .unwrap_or(1.0)
}

fn read_cpu_load() -> String {
    if let (Some((idle1, total1)), Some((idle2, total2))) = (read_cpu_snapshot(), {
        thread::sleep(Duration::from_millis(120));
        read_cpu_snapshot()
    }) {
        let delta_total = total2.saturating_sub(total1);
        let delta_idle = idle2.saturating_sub(idle1);
        if delta_total > 0 {
            let busy_pct = ((delta_total - delta_idle) as f64 / delta_total as f64) * 100.0;
            if busy_pct > 0.0 {
                return format!("{:.1}%", busy_pct);
            }
        }
    }

    if let Some(load_1m) = read_loadavg_value() {
        let cores = online_cpu_cores();
        let pct = ((load_1m / cores) * 100.0).clamp(0.0, 100.0);
        return format!("{:.1}%", pct);
    }

    "0.0%".to_string()
}
fn current_uid_is_root() -> bool {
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

/// GET /api/system -> Live CPU, RAM,battery and UID status without using `su` and tailscale
pub async fn get_system_telemetry() -> impl IntoResponse {
    let is_root = current_uid_is_root();
    let tailscale_up = read_tailscale_status(is_root);
    let telemetry = SystemTelemetry {
        cpu_load: read_cpu_load(),
        ram_usage: read_ram_usage(),
        battery_state: read_battery_state(),
        is_root,
        tailscale_up,
    };
    (StatusCode::OK, Json(telemetry)).into_response()
}


pub async fn disable_phantom_killer() -> impl IntoResponse {
    let res = Command::new("su")
        .arg("-c")
        .arg("settings put global settings_enable_monitor_phantom_procs false")
        .output();

    match res {
        Ok(out) if out.status.success() => (
            StatusCode::OK,
            Json(CmdResult {
                status: "ok",
                output: "Phantom Process Killer disabled".to_string(),
            }),
        )
            .into_response(),
        Ok(out) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(CmdResult {
                status: "error",
                output: String::from_utf8_lossy(&out.stderr).to_string(),
            }),
        )
            .into_response(),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(CmdResult {
                status: "error",
                output: err.to_string(),
            }),
        )
            .into_response(),
    }
}


fn has_tailscale_cgnat_ip() -> bool {
    let Ok(out) = Command::new("ip").args(["-4", "addr"]).output() else {
        return false;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("inet ") {
            let addr_part = rest.split('/').next().unwrap_or("").trim();
            let parts: Vec<u8> = addr_part
                .split('.')
                .filter_map(|p| p.parse::<u8>().ok())
                .collect();
            if parts.len() == 4 && parts[0] == 100 && (64..=127).contains(&parts[1]) {
                return true;
            }
        }
    }
    false
}

fn has_tailscale_android_vpn() -> bool {
    let Ok(out) = Command::new("su")
        .arg("-c")
        .arg("dumpsys connectivity 2>/dev/null | grep -i 'com.tailscale.ipn'")
        .output()
    else {
        return false;
    };
    !String::from_utf8_lossy(&out.stdout).trim().is_empty()
}

fn find_battery_dir() -> Option<PathBuf> {
    let base = StdPath::new("/sys/class/power_supply");
    let entries = fs::read_dir(base).ok()?;

    for entry in entries.flatten() {
        let path = entry.path();
        let supply_type = fs::read_to_string(path.join("type"))
            .unwrap_or_default()
            .trim()
            .to_lowercase();
        let name = entry.file_name().to_string_lossy().to_lowercase();

        if supply_type == "battery" || name.contains("battery") || name == "bms" {
            if path.join("capacity").is_file() {
                return Some(path);
            }
        }
    }

    let fallback = base.join("Battery");
    fallback.join("capacity").is_file().then_some(fallback)
}

fn read_battery_state() -> String {
    let Some(dir) = find_battery_dir() else {
        return "N/A".to_string();
    };

    let Ok(cap_raw) = fs::read_to_string(dir.join("capacity")) else {
        return "N/A".to_string();
    };
    let Ok(pct) = cap_raw.trim().parse::<u32>() else {
        return "N/A".to_string();
    };

    let status = fs::read_to_string(dir.join("status"))
        .unwrap_or_default()
        .trim()
        .to_string();

    if status.is_empty() {
        format!("{}%", pct)
    } else {
        format!("{}% ({})", pct, status)
    }
}