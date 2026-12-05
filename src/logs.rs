use crate::{NODE_BIN, PM2_SCRIPT, TERMUX_HOME, TERMUX_PATH, TERMUX_PREFIX};
use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
};
use tokio::io::{AsyncBufReadExt, BufReader};

pub async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    let lib_dir = format!("{}/lib", TERMUX_PREFIX);

    let child = tokio::process::Command::new(NODE_BIN)
        .args([PM2_SCRIPT, "logs", "--raw"])
        .env("HOME", TERMUX_HOME)
        .env("PREFIX", TERMUX_PREFIX)
        .env("LD_LIBRARY_PATH", lib_dir)
        .env("PATH", TERMUX_PATH)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();

    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            let _ = socket
                .send(Message::Text(format!(
                    "[error] Failed to start pm2 logs: {}\n",
                    e
                )))
                .await;
            return;
        }
    };

    let Some(stdout) = child.stdout.take() else {
        return;
    };

    let mut reader = BufReader::new(stdout);
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) => break,
            Ok(_) => {
                if socket.send(Message::Text(line.clone())).await.is_err() {
                    break;
                }
            }
            Err(e) => {
                let _ = socket
                    .send(Message::Text(format!(
                        "[error] Log stream read error: {}\n",
                        e
                    )))
                    .await;
                break;
            }
        }
    }

    let _ = child.kill().await;
}