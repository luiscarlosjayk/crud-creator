use db::traits::SimpleGraph;
use db::Result;
use tracing::debug;

use crate::entities::{CreateOrganization, Organization};

/// OrganizationService handles organization-related operations.
pub struct OrganizationService;

impl OrganizationService {
    /// Get organization by cognito group.
    pub async fn get_by_cognito_group(
        repo: &impl SimpleGraph,
        cognito_group: &str,
    ) -> Result<Organization> {
        debug!("Getting organization by cognito_group: {}", cognito_group);

        let where_clause = format!(
            r#"json_extract(body, '$.cognito_group') = '{}'"#,
            cognito_group
        );

        let mut orgs = repo.query_nodes::<Organization>(&where_clause).await?;

        orgs.pop()
            .ok_or_else(|| db::errors::Error::NotFound(format!(
                "Organization with cognito_group {}",
                cognito_group
            )))
    }

    /// Create a new organization and return it.
    pub async fn create_and_return(
        repo: &impl SimpleGraph,
        name: String,
        cognito_group: String,
    ) -> Result<Organization> {
        debug!("Creating organization: {}", name);

        let create_org = CreateOrganization {
            name: name.clone(),
            cognito_group: cognito_group.clone(),
        };

        let id = repo.create_node(create_org).await?;

        repo.get_node::<Organization>(id).await
    }

    /// Get all organizations.
    pub async fn list(repo: &impl SimpleGraph) -> Result<Vec<Organization>> {
        debug!("Listing all organizations");
        repo.get_nodes::<Organization>().await
    }
}
