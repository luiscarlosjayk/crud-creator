use axum::{
    body::Body,
    extract::State,
    http::Request,
    middleware::Next,
    response::Response,
};
use tracing::debug;

use crate::state::AppState;

/// Axum middleware for authentication.
/// This can be applied to routes that require authentication.
pub async fn auth_middleware(
    State(_state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Response {
    debug!("Processing request through auth middleware");

    // Extract and validate token from Authorization header
    let headers = req.headers();
    if let Some(auth_header) = headers.get("authorization") {
        if let Ok(header_str) = auth_header.to_str() {
            if header_str.starts_with("Bearer ") {
                debug!("Valid Bearer token found");
                return next.run(req).await;
            }
        }
    }

    debug!("No valid Bearer token found, proceeding anyway (validation happens in extractors)");
    next.run(req).await
}
