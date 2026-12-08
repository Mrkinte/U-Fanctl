use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use serde::Serialize;

use crate::state::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusMessage {
    pub cpu_temperature: f64,
    pub disk_temperature: f64,
    pub control_temperature: f64,
    pub control_source: String,
    pub fan_speed: i32,
    pub i2c_valid: bool,
}

pub async fn handle_socket(mut socket: WebSocket, state: AppState) {
    if !send_status(&mut socket, &state).await {
        let _ = socket.send(Message::Close(None)).await;
        return;
    }

    loop {
        let interval = state.config.current().temperature.interval.clamp(1, 60) as u64;

        tokio::select! {
            message = socket.recv() => {
                match message {
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    _ => {}
                }
            }
            _ = tokio::time::sleep(Duration::from_secs(interval)) => {
                if !send_status(&mut socket, &state).await {
                    break;
                }
            }
        }
    }

    let _ = socket.send(Message::Close(None)).await;
}

async fn send_status(socket: &mut WebSocket, state: &AppState) -> bool {
    let service = state.temperature.clone();

    let Ok(snapshot) = tokio::task::spawn_blocking(move || service.read()).await else {
        return false;
    };

    let fan = state.fan.clone();
    let fan_speed = tokio::task::spawn_blocking(move || fan.read_speed())
        .await
        .unwrap_or(-1);

    let message = StatusMessage {
        cpu_temperature: snapshot.cpu_temperature,
        disk_temperature: snapshot.disk_temperature,
        control_temperature: snapshot.control_temperature,
        control_source: snapshot.control_source,
        fan_speed,
        i2c_valid: state.fan.is_valid(),
    };

    let Ok(payload) = serde_json::to_string(&message) else {
        return false;
    };

    socket.send(Message::Text(payload.into())).await.is_ok()
}
