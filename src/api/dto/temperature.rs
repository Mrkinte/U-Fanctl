use serde::{Deserialize, Serialize};

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemperatureSettingsResponse {
    pub source: String,
    pub interval: i32,
    pub disk_device: String,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TemperatureSettingsUpdateRequest {
    pub source: Option<String>,
    pub interval: i32,
    pub disk_device: Option<String>,
}

#[cfg_attr(test, derive(ts_rs::TS))]
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfoResponse {
    pub device: String,
    pub model: String,
    pub serial: String,
    // JSON 里是普通数字，ts-rs 默认把 i64 映射成 bigint
    #[cfg_attr(test, ts(type = "number"))]
    pub size_bytes: i64,
    pub temperature: f64,
}
