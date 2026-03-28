use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CognitoError {
    #[error("Invalid token: {0}")]
    InvalidToken(String),

    #[error("Token expired")]
    TokenExpired,

    #[error("JWKS fetch failed: {0}")]
    JwksFetchFailed(String),

    #[error("Invalid claims")]
    InvalidClaims,

    #[error("Organization not found")]
    OrganizationNotFound,

    #[error("Unauthorized")]
    Unauthorized,
}

impl IntoResponse for CognitoError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            CognitoError::InvalidToken(msg) => (StatusCode::UNAUTHORIZED, msg),
            CognitoError::TokenExpired => (
                StatusCode::UNAUTHORIZED,
                "Token expired".to_string(),
            ),
            CognitoError::JwksFetchFailed(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            CognitoError::InvalidClaims => (
                StatusCode::UNAUTHORIZED,
                "Invalid claims".to_string(),
            ),
            CognitoError::OrganizationNotFound => (
                StatusCode::NOT_FOUND,
                "Organization not found".to_string(),
            ),
            CognitoError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
        };

        (status, message).into_response()
    }
}
