use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect},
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
    Redirect::temporary(&auth_url)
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
) -> impl IntoResponse {
    debug!("Processing auth callback with code: {}", params.code);

    let idp_service = crate::cognito::CognitoIDPService::new(state.cognito_settings.clone());

    match idp_service.exchange_code(&params.code).await {
        Ok(_token_response) => {
            debug!("Successfully exchanged code for tokens");
            // In a real application, you would:
            // 1. Set the token in a secure cookie
            // 2. Redirect to the dashboard
            // 3. Validate the ID token and extract claims

            (StatusCode::OK, "Auth successful").into_response()
        }
        Err(e) => {
            debug!("Failed to exchange code: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Auth failed").into_response()
        }
    }
}

async fn logout(State(state): State<AppState>) -> impl IntoResponse {
    let idp_service = crate::cognito::CognitoIDPService::new(state.cognito_settings.clone());
    let logout_url = idp_service.logout_url(None);

    debug!("Redirecting to logout endpoint");
    Redirect::temporary(&logout_url)
}
