use axum::{
    extract::FromRequestParts,
    http::request::Parts,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use tracing::debug;

use super::errors::CognitoError;
use crate::{environment, state::AppState};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserClaims {
    pub sub: String,
    pub email: String,
    pub cognito_groups: Vec<String>,
    #[serde(rename = "cognito:groups")]
    pub cognito_groups_alt: Option<Vec<String>>,
    pub exp: u64,
}

impl UserClaims {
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

impl FromRequestParts<AppState> for UserClaims {
    type Rejection = CognitoError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // Auth disabled bypass: if no token provided, use mock claims
        if environment::is_auth_disabled() {
            let has_auth = parts
                .headers
                .get("authorization")
                .and_then(|h| h.to_str().ok())
                .map(|h| h.starts_with("Bearer "))
                .unwrap_or(false);

            if !has_auth {
                return Ok(UserClaims {
                    sub: "local-dev-user".to_string(),
                    email: "dev@localhost".to_string(),
                    cognito_groups: vec!["default".to_string()],
                    cognito_groups_alt: None,
                    exp: u64::MAX,
                });
            }
        }

        let auth_header = parts
            .headers
            .get("authorization")
            .and_then(|h| h.to_str().ok())
            .ok_or(CognitoError::Unauthorized)?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or(CognitoError::InvalidToken(
                "Invalid authorization header".to_string(),
            ))?;

        debug!("Validating token");

        let jwks = state.jwks_cache.get_keys().await.map_err(|e| {
            CognitoError::JwksFetchFailed(e.to_string())
        })?;

        let header = jsonwebtoken::decode_header(token).map_err(|e| {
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
            token,
            &decoding_key,
            &Validation::new(jsonwebtoken::Algorithm::RS256),
        )
        .map_err(|e| CognitoError::InvalidToken(e.to_string()))?;

        Ok(token_data.claims)
    }
}
