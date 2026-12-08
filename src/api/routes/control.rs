use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, State};
use axum::http::StatusCode;

use crate::api::dto::control::{ControlResponse, ControlUpdateRequest};
use crate::api::error::Problem;
use crate::state::AppState;

pub async fn get_control(State(state): State<AppState>) -> Json<ControlResponse> {
    let control = state.config.current().control.clone();

    Json(ControlResponse {
        manual: control.manual,
        manual_speed: control.manual_speed,
    })
}

pub async fn update_control(
    State(state): State<AppState>,
    body: Result<Json<ControlUpdateRequest>, JsonRejection>,
) -> Result<StatusCode, Problem> {
    let Json(request) = body.map_err(|_| Problem::invalid("请求参数格式错误"))?;

    if !(5..=100).contains(&request.manual_speed) {
        return Err(Problem::invalid("手动转速必须在 5-100 之间"));
    }

    let updated = state
        .config
        .update(|config| {
            let mut next = config.clone();
            next.control.manual = request.manual;
            next.control.manual_speed = request.manual_speed;
            next
        })
        .await
        .map_err(|error| Problem::internal(error.to_string()))?;

    if updated.control.manual {
        let fan = state.fan.clone();
        let speed = updated.control.manual_speed;
        let _ = tokio::task::spawn_blocking(move || fan.set_speed(speed)).await;
    }

    Ok(StatusCode::NO_CONTENT)
}
