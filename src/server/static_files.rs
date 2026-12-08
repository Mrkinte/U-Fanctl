use std::path::{Component, Path, PathBuf};

use axum::body::Body;
use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{HeaderValue, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};

use crate::state::AppState;

const INDEX_FILE: &str = "index.html";
const INDEX_CACHE: &str = "no-cache";
const ASSET_CACHE: &str = "public, max-age=31536000, immutable";

pub async fn fallback(State(state): State<AppState>, method: Method, uri: Uri) -> Response {
    let path = uri.path();

    if path == "/api" || path.starts_with("/api/") {
        return StatusCode::NOT_FOUND.into_response();
    }

    if method != Method::GET && method != Method::HEAD {
        return StatusCode::METHOD_NOT_ALLOWED.into_response();
    }

    let relative = path.trim_start_matches('/');
    let requested = if relative.is_empty() {
        INDEX_FILE
    } else {
        relative
    };

    let Some(root) = safe_join(&state.wwwroot, requested) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let mut target = root;
    let mut is_index = requested == INDEX_FILE;

    if !target.is_file() {
        if Path::new(requested).extension().is_some() {
            return StatusCode::NOT_FOUND.into_response();
        }

        let Some(index) = safe_join(&state.wwwroot, INDEX_FILE) else {
            return StatusCode::NOT_FOUND.into_response();
        };

        target = index;
        is_index = true;
    }

    let cache = if is_index {
        INDEX_CACHE
    } else if requested.starts_with("assets/") {
        ASSET_CACHE
    } else {
        INDEX_CACHE
    };

    serve_file(&target, cache, is_index, method == Method::HEAD).await
}

async fn serve_file(path: &Path, cache: &'static str, is_index: bool, head: bool) -> Response {
    let Ok(contents) = tokio::fs::read(path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let mime = if is_index {
        "text/html; charset=utf-8"
    } else {
        mime_guess::from_path(path)
            .first_raw()
            .unwrap_or("application/octet-stream")
    };

    let body = if head { Vec::new() } else { contents };
    let mut response = Response::new(Body::from(body));
    let headers = response.headers_mut();

    headers.insert(CONTENT_TYPE, HeaderValue::from_static(mime));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache));

    response
}

fn safe_join(root: &Path, relative: &str) -> Option<PathBuf> {
    let mut result = root.to_path_buf();

    for component in Path::new(relative).components() {
        match component {
            Component::Normal(part) => result.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }

    Some(result)
}
