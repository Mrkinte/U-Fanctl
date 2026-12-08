use axum::extract::Request;

use crate::version::PREFIX;

pub fn normalize_uri(request: &mut Request) {
    let uri = request.uri();
    let path = uri.path();
    let query = uri.query().map(str::to_string);

    let mut normalized = match path.strip_prefix(PREFIX) {
        Some("") => "/".to_string(),
        Some(rest) if rest.starts_with('/') => rest.to_string(),
        _ => path.to_string(),
    };

    while normalized.len() > 1 && normalized.ends_with('/') {
        normalized.pop();
    }

    let target = match query {
        Some(query) => format!("{normalized}?{query}"),
        None => normalized,
    };

    if let Ok(uri) = target.parse::<axum::http::Uri>() {
        *request.uri_mut() = uri;
    }
}
