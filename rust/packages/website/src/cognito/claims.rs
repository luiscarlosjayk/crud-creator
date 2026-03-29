use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use tracing::debug;

use super::errors::CognitoError;
use crate::{environment, state::AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserClaims {
    pub sub: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub cognito_groups: Vec<String>,
    #[serde(rename = "cognito:groups", default)]
    pub cognito_groups_alt: Option<Vec<String>>,
    pub exp: u64,
}

impl UserClaims {
    /// Best display name: email > username > sub
    pub fn display_name(&self) -> &str {
        self.email
            .as_deref()
            .or(self.username.as_deref())
            .unwrap_or(&self.sub)
    }

    pub fn groups(&self) -> Vec<String> {
        self.cognito_groups
            .clone()
            .into_iter()
            .chain(
                self.cognito_groups_alt
                    .clone()
                    .unwrap_or_default()
                    .into_iter(),
            )
            .collect()
    }
}

/// Extract access token from either Authorization header or access_token cookie
fn extract_access_token(parts: &Parts) -> Option<String> {
    // Try Authorization header first
    if let Some(auth_header) = parts.headers.get(header::AUTHORIZATION) {
        if let Ok(header_str) = auth_header.to_str() {
            if let Some(token) = header_str.strip_prefix("Bearer ") {
                return Some(token.to_string());
            }
        }
    }

    // Fall back to access_token cookie
    if let Some(cookie_header) = parts.headers.get(header::COOKIE) {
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

impl FromRequestParts<AppState> for UserClaims {
    type Rejection = CognitoError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Auth disabled bypass: if no token provided, use mock claims
        if environment::is_auth_disabled() {
            let token = extract_access_token(parts);

            if token.is_none() {
                return Ok(UserClaims {
                    sub: "local-dev-user".to_string(),
                    email: Some("dev@localhost".to_string()),
                    username: Some("dev".to_string()),
                    cognito_groups: vec!["default".to_string()],
                    cognito_groups_alt: None,
                    exp: u64::MAX,
                });
            }
        }

        let token = extract_access_token(parts)
            .ok_or(CognitoError::Unauthorized)?;

        debug!("Validating token");

        let jwks = state.jwks_cache.get_keys().await.map_err(|e| {
            CognitoError::JwksFetchFailed(e.to_string())
        })?;

        let header = jsonwebtoken::decode_header(&token).map_err(|e| {
            CognitoError::InvalidToken(e.to_string())
        })?;

        let kid = header.kid.ok_or(CognitoError::InvalidToken(
            "No kid in token header".to_string(),
        ))?;

        let jwk = jwks
            .find(&kid)
            .ok_or(CognitoError::InvalidToken(
                "Key not found in JWKS".to_string(),
            ))?;

        let decoding_key = DecodingKey::from_jwk(jwk).map_err(|e| {
            CognitoError::InvalidToken(format!("Failed to create decoding key: {}", e))
        })?;

        let token_data = decode::<UserClaims>(
            &token,
            &decoding_key,
            &Validation::new(jsonwebtoken::Algorithm::RS256),
        )
        .map_err(|e| CognitoError::InvalidToken(e.to_string()))?;

        Ok(token_data.claims)
    }
}
