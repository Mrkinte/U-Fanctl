use axum::extract::Request;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::api::error::Problem;

pub const USER_ID_HEADER: &str = "X-Trim-Userid";
pub const IS_ADMIN_HEADER: &str = "X-Trim-Isadmin";

pub async fn require_gateway_admin(request: Request, next: Next) -> Response {
    let user_id = request
        .headers()
        .get(USER_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");

    if user_id.is_empty() {
        return Problem::unauthorized("gateway_required", "请从飞牛 fnOS 桌面打开应用")
            .into_response();
    }

    let is_admin = request
        .headers()
        .get(IS_ADMIN_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    if !is_admin {
        return Problem::forbidden("admin_required", "仅管理员可执行该操作").into_response();
    }

    next.run(request).await
}
