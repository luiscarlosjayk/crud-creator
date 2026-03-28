use axum::{
    extract::FromRequestParts,
    http::request::Parts,
};
use domain::OrganizationService;
use tracing::debug;

use super::{errors::CognitoError, UserClaims};
use crate::{environment, state::AppState};
use domain::Organization;

#[derive(Debug, Clone)]
pub struct OrgContext {
    pub organization: Organization,
    pub user_claims: UserClaims,
}

impl FromRequestParts<AppState> for OrgContext {
    type Rejection = CognitoError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user_claims = UserClaims::from_request_parts(parts, state).await?;

        debug!("Loading organization context for user: {}", user_claims.sub);

        let groups = user_claims.groups();
        let cognito_group = groups.first().cloned().ok_or(
            CognitoError::OrganizationNotFound,
        )?;

        // If auth disabled, if no org found by cognito group, try the default org
        let organization = match OrganizationService::get_by_cognito_group(&state.repository, &cognito_group).await {
            Ok(org) => org,
            Err(_) if environment::is_auth_disabled() => {
                // Fallback: get default organization (id=1)
                OrganizationService::get_by_cognito_group(&state.repository, "default")
                    .await
                    .map_err(|_| CognitoError::OrganizationNotFound)?
            }
            Err(_) => return Err(CognitoError::OrganizationNotFound),
        };

        Ok(OrgContext {
            organization,
            user_claims,
        })
    }
}
