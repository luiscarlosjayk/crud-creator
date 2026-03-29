use axum::{
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Redirect, Response},
    routing::get,
    Router,
};
use serde::Deserialize;
use tracing::debug;

use crate::state::AppState;

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/auth/login", get(login))
        .route("/auth/callback", get(auth_callback))
        .route("/auth/logout", get(logout))
}

async fn login(State(state): State<AppState>) -> impl IntoResponse {
    let idp_service = crate::cognito::CognitoIDPService::new(state.cognito_settings.clone());
    let state_token = uuid::Uuid::new_v4().to_string();
    let auth_url = idp_service.authorization_url(&state_token);

    debug!("Redirecting to auth endpoint");

    let is_secure = state.cognito_settings.is_secure();
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        build_cookie("oauth_state", &state_token, 600, true, is_secure)
            .parse()
            .unwrap(),
    );

    (headers, Redirect::temporary(&auth_url))
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct AuthCallbackQuery {
    code: String,
    state: String,
}

async fn auth_callback(
    State(state): State<AppState>,
    Query(params): Query<AuthCallbackQuery>,
) -> Response {
    debug!("Processing auth callback with code: {}", params.code);

    let idp_service = crate::cognito::CognitoIDPService::new(state.cognito_settings.clone());
    let is_secure = state.cognito_settings.is_secure();

    match idp_service.exchange_code(&params.code).await {
        Ok(token_response) => {
            debug!("Successfully exchanged code for tokens");

            let mut headers = HeaderMap::new();

            // Set access_token cookie
            headers.append(
                header::SET_COOKIE,
                build_cookie("access_token", &token_response.access_token, 3600, true, is_secure)
                    .parse()
                    .unwrap(),
            );

            // Set id_token cookie
            headers.append(
                header::SET_COOKIE,
                build_cookie("id_token", &token_response.id_token, 3600, true, is_secure)
                    .parse()
                    .unwrap(),
            );

            // Set refresh_token cookie (30 days)
            if let Some(ref refresh_token) = token_response.refresh_token {
                headers.append(
                    header::SET_COOKIE,
                    build_cookie("refresh_token", refresh_token, 2592000, true, is_secure)
                        .parse()
                        .unwrap(),
                );
            }

            // Clear oauth_state cookie
            headers.append(
                header::SET_COOKIE,
                build_cookie("oauth_state", "", 0, true, is_secure)
                    .parse()
                    .unwrap(),
            );

            (headers, Redirect::temporary("/")).into_response()
        }
        Err(e) => {
            debug!("Failed to exchange code: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Auth failed: {}", e)).into_response()
        }
    }
}

async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Response {
    let idp_service = crate::cognito::CognitoIDPService::new(state.cognito_settings.clone());
    let is_secure = state.cognito_settings.is_secure();

    // Extract id_token from cookies for logout hint
    let id_token = extract_cookie(&headers, "id_token");

    let logout_url = idp_service.logout_url(id_token.as_deref());
    debug!("Redirecting to logout endpoint");

    // Clear all auth cookies
    let mut response_headers = HeaderMap::new();
    for cookie_name in &["access_token", "id_token", "refresh_token"] {
        response_headers.append(
            header::SET_COOKIE,
            build_cookie(cookie_name, "", 0, true, is_secure)
                .parse()
                .unwrap(),
        );
    }

    (response_headers, Redirect::temporary(&logout_url)).into_response()
}

/// Build a Set-Cookie header value
fn build_cookie(name: &str, value: &str, max_age: i64, http_only: bool, secure: bool) -> String {
    let mut cookie = format!("{}={}; Max-Age={}; Path=/; SameSite=Lax", name, value, max_age);
    if http_only {
        cookie.push_str("; HttpOnly");
    }
    if secure {
        cookie.push_str("; Secure");
    }
    cookie
}

/// Extract a cookie value from request headers
fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(header::COOKIE)
        .and_then(|h| h.to_str().ok())
        .and_then(|cookie_str| {
            cookie_str
                .split(';')
                .find_map(|cookie| {
                    let cookie = cookie.trim();
                    let (key, val) = cookie.split_once('=')?;
                    if key.trim() == name {
                        Some(val.trim().to_string())
                    } else {
                        None
                    }
                })
        })
}
