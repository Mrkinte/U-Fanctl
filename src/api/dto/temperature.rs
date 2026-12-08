use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemperatureSettingsResponse {
    pub source: String,
    pub interval: i32,
    pub disk_device: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TemperatureSettingsUpdateRequest {
    pub source: Option<String>,
    pub interval: i32,
    pub disk_device: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfoResponse {
    pub device: String,
    pub model: String,
    pub serial: String,
    pub size_bytes: i64,
    pub temperature: f64,
}
