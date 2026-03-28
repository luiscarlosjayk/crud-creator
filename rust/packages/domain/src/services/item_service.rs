use chrono::Utc;
use db::traits::SimpleGraph;
use db::Result;
use tracing::debug;

use crate::entities::{CreateItem, Item, ItemStatus};

/// ItemService handles all Item-related business logic.
pub struct ItemService;

impl ItemService {
    /// List all items for an organization.
    pub async fn list_by_org(
        repo: &impl SimpleGraph,
        org_id: u64,
    ) -> Result<Vec<Item>> {
        debug!("Listing items for organization {}", org_id);

        let where_clause = format!(r#"json_extract(body, '$.organization_id') = {}"#, org_id);
        repo.query_nodes::<Item>(&where_clause).await
    }

    /// Get a single item by ID.
    pub async fn get_by_id(repo: &impl SimpleGraph, id: u64) -> Result<Item> {
        debug!("Getting item {}", id);
        repo.get_node::<Item>(id).await
    }

    /// Create a new item.
    pub async fn create(
        repo: &impl SimpleGraph,
        org_id: u64,
        name: String,
        description: String,
        status: ItemStatus,
    ) -> Result<Item> {
        debug!("Creating item for organization {}", org_id);

        let now = Utc::now().to_rfc3339();
        let create_item = CreateItem {
            name: name.clone(),
            description: description.clone(),
            status: status.clone(),
            organization_id: org_id,
            created_at: now.clone(),
            updated_at: now,
        };

        let id = repo.create_node(create_item).await?;

        repo.get_node::<Item>(id).await
    }

    /// Update an existing item.
    pub async fn update(
        repo: &impl SimpleGraph,
        id: u64,
        name: Option<String>,
        description: Option<String>,
        status: Option<ItemStatus>,
    ) -> Result<Item> {
        debug!("Updating item {}", id);

        let mut item = repo.get_node::<Item>(id).await?;

        if let Some(n) = name {
            item.name = n;
        }
        if let Some(d) = description {
            item.description = d;
        }
        if let Some(s) = status {
            item.status = s;
        }
        item.updated_at = Utc::now().to_rfc3339();

        repo.update_node(item.clone()).await?;

        Ok(item)
    }

    /// Delete an item by ID.
    pub async fn delete(repo: &impl SimpleGraph, id: u64) -> Result<()> {
        debug!("Deleting item {}", id);
        repo.delete_node::<Item>(id).await
    }
}
