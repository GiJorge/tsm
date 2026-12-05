use crate::CmdResult;
use axum::{http::StatusCode, response::IntoResponse, Json};
use std::process::Command;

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