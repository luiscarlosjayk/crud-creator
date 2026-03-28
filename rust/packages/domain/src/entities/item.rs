use db::traits::{CreateNode, Edge, Node};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::organization::Organization;

pub type ItemId = u64;

#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub name: String,
    pub description: String,
    pub status: ItemStatus,
    pub organization_id: u64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemStatus {
    Active,
    Archived,
}

impl Node for Item {
    const KIND: &'static str = "item";

    fn id(&self) -> u64 {
        self.id
    }

    fn body(&self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}

#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
pub struct CreateItem {
    pub name: String,
    pub description: String,
    pub status: ItemStatus,
    pub organization_id: u64,
    pub created_at: String,
    pub updated_at: String,
}

impl CreateNode for CreateItem {
    const KIND: &'static str = "item";

    fn body(&self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}

/// Edge: Organization --has_item--> Item
#[derive(Debug, Clone, Hash)]
pub struct HasItem {
    pub organization_id: u64,
    pub item_id: u64,
}

impl Edge<Organization, Item> for HasItem {
    const KIND: &'static str = "has_item";

    fn source_id(&self) -> u64 {
        self.organization_id
    }

    fn target_id(&self) -> u64 {
        self.item_id
    }
}
