use axum::{
    extract::FromRequestParts,
    http::request::Parts,
};
use domain::OrganizationService;
use tracing::{debug, info};

use super::{errors::CognitoError, UserClaims};
use crate::state::AppState;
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

        // If user has no groups, fall back to "default"
        let cognito_group = groups.first().cloned().unwrap_or_else(|| {
            debug!("User has no cognito groups, falling back to 'default'");
            "default".to_string()
        });

        // Try to find existing organization by cognito group
        let organization = match OrganizationService::get_by_cognito_group(&state.repository, &cognito_group).await {
            Ok(org) => org,
            Err(_) => {
                // Auto-create the organization for this cognito group
                info!("Organization for group '{}' not found, auto-creating", cognito_group);
                let org_name = format!("{} Organization", capitalize(&cognito_group));
                OrganizationService::create_and_return(
                    &state.repository,
                    org_name,
                    cognito_group.clone(),
                )
                .await
                .map_err(|e| {
                    debug!("Failed to auto-create organization: {}", e);
                    CognitoError::OrganizationNotFound
                })?
            }
        };

        Ok(OrgContext {
            organization,
            user_claims,
        })
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
    }
}
