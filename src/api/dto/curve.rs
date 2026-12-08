use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CurvePointResponse {
    pub temperature: i32,
    pub speed: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveResponse {
    pub points: Vec<CurvePointResponse>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CurveUpdateRequest {
    pub points: Option<Vec<CurvePointResponse>>,
}
