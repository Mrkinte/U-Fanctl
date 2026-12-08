pub mod auth;
pub mod dto;
pub mod error;
pub mod openapi;
pub mod routes;

use axum::middleware;
use axum::routing::get;
use axum::Router;

use crate::server::{middleware as server_middleware, static_files};
use crate::state::AppState;

pub fn build_router(state: AppState) -> Router {
    let inner = build_inner_router(state);

    let service = tower::service_fn(move |mut request: axum::extract::Request| {
        let inner = inner.clone();

        async move {
            crate::server::path_prefix::normalize_uri(&mut request);
            tower::ServiceExt::oneshot(inner, request).await
        }
    });

    Router::new().fallback_service(service)
}

fn build_inner_router(state: AppState) -> Router {
    let protected = Router::new()
        .route("/system", get(routes::system::get_system))
        .route(
            "/control",
            get(routes::control::get_control).put(routes::control::update_control),
        )
        .route(
            "/curve",
            get(routes::curve::get_curve).put(routes::curve::update_curve),
        )
        .route(
            "/temperature",
            get(routes::temperature::get_temperature).put(routes::temperature::update_temperature),
        )
        .route("/temperature/disks", get(routes::temperature::get_disks))
        .route("/device", get(routes::device::get_device))
        .route("/ws/status", get(routes::status::status_ws))
        .route_layer(middleware::from_fn(auth::require_gateway_admin));

    Router::new()
        .route("/api/health", get(routes::health::health))
        .route("/api/openapi.json", get(openapi::serve))
        .nest("/api/v1", protected)
        .fallback(static_files::fallback)
        .layer(middleware::from_fn(server_middleware::security_headers))
        .layer(middleware::from_fn(server_middleware::api_logging))
        .with_state(state)
}
