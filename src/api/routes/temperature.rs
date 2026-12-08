use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, State};
use axum::http::StatusCode;

use crate::api::dto::temperature::{
    DiskInfoResponse, TemperatureSettingsResponse, TemperatureSettingsUpdateRequest,
};
use crate::api::error::Problem;
use crate::config::model;
use crate::state::AppState;

pub async fn get_temperature(State(state): State<AppState>) -> Json<TemperatureSettingsResponse> {
    let settings = state.config.current().temperature.clone();

    Json(TemperatureSettingsResponse {
        source: settings.source,
        interval: settings.interval,
        disk_device: settings.disk_device,
    })
}

pub async fn update_temperature(
    State(state): State<AppState>,
    body: Result<Json<TemperatureSettingsUpdateRequest>, JsonRejection>,
) -> Result<StatusCode, Problem> {
    let Json(request) = body.map_err(|_| Problem::invalid("请求参数格式错误"))?;
    let source = request.source.unwrap_or_default();

    if !model::valid_source(&source) {
        return Err(Problem::invalid("温度源无效，仅支持 cpu、disk 或 max"));
    }

    if !(1..=60).contains(&request.interval) {
        return Err(Problem::invalid("采集间隔必须在 1-60 秒之间"));
    }

    let disk_device = request.disk_device.unwrap_or_default().trim().to_string();

    state
        .config
        .update(|config| {
            let mut next = config.clone();
            next.temperature.source = source.clone();
            next.temperature.interval = request.interval;
            next.temperature.disk_device = disk_device.clone();
            next
        })
        .await
        .map_err(|error| Problem::internal(error.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_disks(
    State(state): State<AppState>,
) -> Result<Json<Vec<DiskInfoResponse>>, Problem> {
    let service = state.temperature.clone();

    let disks = tokio::task::spawn_blocking(move || service.disks())
        .await
        .map_err(|error| Problem::internal(error.to_string()))?;

    let response = disks
        .into_iter()
        .map(|disk| DiskInfoResponse {
            device: disk.device,
            model: disk.model,
            serial: disk.serial,
            size_bytes: disk.size_bytes,
            temperature: disk.temperature.unwrap_or(-1.0),
        })
        .collect();

    Ok(Json(response))
}
