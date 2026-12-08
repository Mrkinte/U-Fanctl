use axum::Json;

use crate::api::dto::system::SystemInfoResponse;
use crate::version;

pub async fn get_system() -> Json<SystemInfoResponse> {
    Json(SystemInfoResponse {
        version: version::CURRENT.to_string(),
    })
}
