use axum::{
    body::Body,
    extract::State,
    http::{header, Request},
    middleware::Next,
    response::Response,
};
use tracing::debug;

use crate::state::AppState;

const PUBLIC_EXACT: &[&str] = &["/", "/health"];
const PUBLIC_PREFIXES: &[&str] = &["/auth/", "/assets/"];

fn is_public_path(path: &str) -> bool {
    if PUBLIC_EXACT.contains(&path) {
        return true;
    }
    PUBLIC_PREFIXES.iter().any(|prefix| path.starts_with(prefix))
}

/// Axum middleware for authentication.
/// Extracts access_token from cookies or Authorization header
/// and makes it available to downstream extractors.
pub async fn auth_middleware(
    State(_state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    debug!("Auth middleware processing: {}", path);

    // Skip auth for public paths
    if is_public_path(&path) {
        debug!("Public path, skipping auth");
        return next.run(req).await;
    }

    // Extract token from cookies or Authorization header
    let token = extract_access_token(&req);

    if let Some(ref _token) = token {
        debug!("Access token found, proceeding with validation in extractors");
    } else {
        debug!("No access token found, proceeding (validation happens in extractors)");
    }

    next.run(req).await
}

/// Extract access token from either Authorization header or access_token cookie
fn extract_access_token(req: &Request<Body>) -> Option<String> {
    // Try Authorization header first
    if let Some(auth_header) = req.headers().get(header::AUTHORIZATION) {
        if let Ok(header_str) = auth_header.to_str() {
            if let Some(token) = header_str.strip_prefix("Bearer ") {
                return Some(token.to_string());
            }
        }
    }

    // Fall back to access_token cookie
    if let Some(cookie_header) = req.headers().get(header::COOKIE) {
        if let Ok(cookie_str) = cookie_header.to_str() {
            for cookie in cookie_str.split(';') {
                let cookie = cookie.trim();
                if let Some((key, val)) = cookie.split_once('=') {
                    if key.trim() == "access_token" {
                        return Some(val.trim().to_string());
                    }
                }
            }
        }
    }

    None
}
