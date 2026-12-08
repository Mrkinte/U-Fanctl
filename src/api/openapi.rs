use axum::http::header::CONTENT_TYPE;
use axum::http::HeaderValue;
use axum::response::{IntoResponse, Response};

// 文档含手写的整数/字符串联合 schema，utoipa 无法等价生成；直接内嵌冻结文档，保证前端 codegen 结果稳定
const OPENAPI: &str = include_str!("../../openapi.json");

pub async fn serve() -> Response {
    let mut response = OPENAPI.into_response();
    response.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/json;charset=utf-8"),
    );
    response
}
