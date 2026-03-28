use db::traits::{CreateNode, Node};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub type OrganizationId = u64;

#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
pub struct Organization {
    pub id: OrganizationId,
    pub name: String,
    pub cognito_group: String,
}

impl Node for Organization {
    const KIND: &'static str = "organization";

    fn id(&self) -> u64 {
        self.id
    }

    fn body(&self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}

#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
pub struct CreateOrganization {
    pub name: String,
    pub cognito_group: String,
}

impl CreateNode for CreateOrganization {
    const KIND: &'static str = "organization";

    fn body(&self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}
