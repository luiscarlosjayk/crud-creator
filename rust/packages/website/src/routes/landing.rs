use axum::{
    extract::State,
    http::header,
    response::{Html, IntoResponse},
    routing::get,
    Router,
};

use crate::{
    environment,
    html::pages::LandingPage,
    state::AppState,
};

pub fn landing_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(landing_page))
}

async fn landing_page(
    State(_state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> impl IntoResponse {
    // Try to extract user email from id_token cookie (base64 decode, no verification)
    let user_email = extract_user_email(&headers);
    let is_auth_disabled = environment::is_auth_disabled();

    Html(LandingPage::render(user_email.as_deref(), is_auth_disabled))
}

/// Extract user email from id_token cookie payload (base64 decode, no crypto verification)
fn extract_user_email(headers: &axum::http::HeaderMap) -> Option<String> {
    let cookie_header = headers.get(header::COOKIE)?.to_str().ok()?;

    let id_token = cookie_header
        .split(';')
        .find_map(|cookie| {
            let cookie = cookie.trim();
            let (key, val) = cookie.split_once('=')?;
            if key.trim() == "id_token" {
                Some(val.trim().to_string())
            } else {
                None
            }
        })?;

    // JWT is header.payload.signature — decode the payload
    let parts: Vec<&str> = id_token.split('.').collect();
    if parts.len() != 3 {
        return None;
    }

    use base64::Engine;
    let payload_bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(parts[1])
        .ok()?;
    let payload: serde_json::Value = serde_json::from_slice(&payload_bytes).ok()?;
    payload["email"].as_str().map(|s| s.to_string())
}
