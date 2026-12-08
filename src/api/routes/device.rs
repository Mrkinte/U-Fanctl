use axum::extract::State;
use axum::Json;

use crate::api::dto::device::DeviceResponse;
use crate::state::AppState;

pub async fn get_device(State(state): State<AppState>) -> Json<DeviceResponse> {
    Json(DeviceResponse {
        i2c_valid: state.fan.is_valid(),
    })
}
