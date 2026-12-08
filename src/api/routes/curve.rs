use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, Query, State};
use axum::http::StatusCode;
use serde::Deserialize;

use crate::api::dto::curve::{CurvePointResponse, CurveResponse, CurveUpdateRequest};
use crate::api::error::Problem;
use crate::config::model;
use crate::domain::curve;
use crate::state::AppState;

#[derive(Debug, Default, Deserialize)]
pub struct DefaultsQuery {
    #[serde(default)]
    pub defaults: bool,
}

pub async fn get_curve(
    State(state): State<AppState>,
    Query(query): Query<DefaultsQuery>,
) -> Json<CurveResponse> {
    let points = if query.defaults {
        model::default_points()
    } else {
        state.config.current().curve.points.clone()
    };

    Json(CurveResponse {
        points: points
            .into_iter()
            .map(|point| CurvePointResponse {
                temperature: point.temperature,
                speed: point.speed,
            })
            .collect(),
    })
}

pub async fn update_curve(
    State(state): State<AppState>,
    body: Result<Json<CurveUpdateRequest>, JsonRejection>,
) -> Result<StatusCode, Problem> {
    let Json(request) = body.map_err(|_| Problem::invalid("请求参数格式错误"))?;

    let points: Vec<curve::CurvePoint> = request
        .points
        .unwrap_or_default()
        .into_iter()
        .map(|point| curve::CurvePoint {
            temperature: point.temperature,
            speed: point.speed,
        })
        .collect();

    curve::validate(&points).map_err(Problem::invalid)?;

    let stored: Vec<model::CurvePoint> = points
        .into_iter()
        .map(model::CurvePoint::from_domain)
        .collect();

    state
        .config
        .update(|config| {
            let mut next = config.clone();
            next.curve.points = stored.clone();
            next
        })
        .await
        .map_err(|error| Problem::internal(error.to_string()))?;

    Ok(StatusCode::NO_CONTENT)
}
