use async_trait::async_trait;
use crate::Result;
use super::{Node, CreateNode, Edge};

/// SimpleGraph trait provides CRUD and graph traversal operations.
#[async_trait]
pub trait SimpleGraph: Send + Sync {
    /// Get a node by kind and id
    async fn get_node<T: Node>(&self, id: u64) -> Result<T>;

    /// Get all nodes of a given kind
    async fn get_nodes<T: Node>(&self) -> Result<Vec<T>>;

    /// Get nodes filtered by a where clause
    async fn query_nodes<T: Node>(&self, where_clause: &str) -> Result<Vec<T>>;

    /// Create a new node
    async fn create_node<T: CreateNode>(&self, node: T) -> Result<u64>;

    /// Update a node
    async fn update_node<T: Node>(&self, node: T) -> Result<()>;

    /// Delete a node
    async fn delete_node<T: Node>(&self, id: u64) -> Result<()>;

    /// Get nodes connected via an outgoing edge
    async fn get_targets<S: Node, T: Node, E: Edge<S, T>>(
        &self,
        source_id: u64,
    ) -> Result<Vec<T>>;

    /// Get nodes connected via an incoming edge
    async fn get_sources<S: Node, T: Node, E: Edge<S, T>>(
        &self,
        target_id: u64,
    ) -> Result<Vec<S>>;

    /// Create an edge between two nodes
    async fn create_edge<S: Node, T: Node, E: Edge<S, T>>(&self, edge: E) -> Result<()>;

    /// Delete an edge between two nodes
    async fn delete_edge<S: Node, T: Node, E: Edge<S, T>>(
        &self,
        source_id: u64,
        target_id: u64,
    ) -> Result<()>;

    /// Raw SQL query execution (for custom queries)
    async fn execute_raw(&self, sql: &str) -> Result<Vec<serde_json::Value>>;
}
