use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;

pub async fn health() -> impl IntoResponse {
    ([(CONTENT_TYPE, "text/plain")], "ok")
}
