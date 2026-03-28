use async_trait::async_trait;
use libsql::{params, Connection};
use tracing::debug;

use crate::errors::Error;
use crate::traits::{CreateNode, Edge, Node, SimpleGraph};
use crate::Result;

/// Repository is the main interface to the graph database.
#[derive(Clone, Debug)]
pub struct Repository {
    conn: libsql::Connection,
}

impl Repository {
    /// Create a new Repository from a libsql Connection.
    pub fn new(conn: Connection) -> Self {
        Self { conn }
    }

    /// Initialize the database schema.
    pub async fn init(&self) -> Result<()> {
        debug!("Initializing database schema");

        // Create nodes table
        self.conn
            .execute(
                r#"
                CREATE TABLE IF NOT EXISTS nodes (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    kind TEXT NOT NULL,
                    body JSONB NOT NULL,
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
                )
                "#,
                (),
            )
            .await?;

        // Create edges table
        self.conn
            .execute(
                r#"
                CREATE TABLE IF NOT EXISTS edges (
                    kind TEXT NOT NULL,
                    source_id INTEGER NOT NULL,
                    target_id INTEGER NOT NULL,
                    properties JSONB DEFAULT '{}',
                    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                    PRIMARY KEY (kind, source_id, target_id),
                    FOREIGN KEY (source_id) REFERENCES nodes(id) ON DELETE CASCADE,
                    FOREIGN KEY (target_id) REFERENCES nodes(id) ON DELETE CASCADE
                )
                "#,
                (),
            )
            .await?;

        // Create indices
        self.conn
            .execute("CREATE INDEX IF NOT EXISTS idx_nodes_kind ON nodes(kind)", ())
            .await?;

        self.conn
            .execute(
                "CREATE INDEX IF NOT EXISTS idx_edges_source ON edges(source_id)",
                (),
            )
            .await?;

        self.conn
            .execute(
                "CREATE INDEX IF NOT EXISTS idx_edges_target ON edges(target_id)",
                (),
            )
            .await?;

        // Seed default organization if it doesn't exist
        let existing = self.conn
            .query(
                "SELECT COUNT(*) as cnt FROM nodes WHERE kind = ?",
                params!["organization"],
            )
            .await?
            .next()
            .await?;

        if let Some(row) = existing {
            let count: i64 = row.get(0)?;
            if count == 0 {
                debug!("Creating default organization");
                self.conn
                    .execute(
                        r#"
                        INSERT INTO nodes (kind, body)
                        VALUES (?, ?)
                        "#,
                        params![
                            "organization",
                            r#"{"name":"Default Organization","cognito_group":"default"}"#
                        ],
                    )
                    .await?;
            }
        }

        debug!("Database initialization complete");
        Ok(())
    }
}

#[async_trait]
impl SimpleGraph for Repository {
    async fn get_node<T: Node>(&self, id: u64) -> Result<T> {
        debug!("Getting node of kind {} with id {}", T::KIND, id);

        let mut rows = self
            .conn
            .query(
                "SELECT json_set(body, '$.id', id) as body FROM nodes WHERE id = ? AND kind = ?",
                params![id as i64, T::KIND],
            )
            .await?;

        if let Some(row) = rows.next().await? {
            let body_str: String = row.get(0)?;
            let node = serde_json::from_str::<T>(&body_str)?;
            Ok(node)
        } else {
            Err(Error::NotFound(format!(
                "{} with id {}",
                T::KIND,
                id
            )))
        }
    }

    async fn get_nodes<T: Node>(&self) -> Result<Vec<T>> {
        debug!("Getting all nodes of kind {}", T::KIND);

        let mut rows = self
            .conn
            .query(
                "SELECT json_set(body, '$.id', id) as body FROM nodes WHERE kind = ? ORDER BY id DESC",
                params![T::KIND],
            )
            .await?;

        let mut nodes = Vec::new();
        while let Some(row) = rows.next().await? {
            let body_str: String = row.get(0)?;
            let node = serde_json::from_str::<T>(&body_str)?;
            nodes.push(node);
        }

        Ok(nodes)
    }

    async fn query_nodes<T: Node>(&self, where_clause: &str) -> Result<Vec<T>> {
        debug!("Querying nodes of kind {} with where clause: {}", T::KIND, where_clause);

        let sql = format!(
            "SELECT json_set(body, '$.id', id) as body FROM nodes WHERE kind = ? AND {}",
            where_clause
        );

        let mut rows = self.conn.query(&sql, params![T::KIND]).await?;

        let mut nodes = Vec::new();
        while let Some(row) = rows.next().await? {
            let body_str: String = row.get(0)?;
            let node = serde_json::from_str::<T>(&body_str)?;
            nodes.push(node);
        }

        Ok(nodes)
    }

    async fn create_node<T: CreateNode>(&self, node: T) -> Result<u64> {
        debug!("Creating node of kind {}", T::KIND);

        let body = node.body();
        let body_str = serde_json::to_string(&body)?;

        self.conn
            .execute(
                "INSERT INTO nodes (kind, body) VALUES (?, ?)",
                params![T::KIND, body_str],
            )
            .await?;

        // Get the last inserted row id
        let mut rows = self.conn.query("SELECT last_insert_rowid()", ()).await?;
        let row = rows.next().await?.ok_or_else(|| {
            Error::Database("Failed to get last_insert_rowid".to_string())
        })?;
        let id: i64 = row.get(0)?;

        debug!("Created node {} with id {}", T::KIND, id);
        Ok(id as u64)
    }

    async fn update_node<T: Node>(&self, node: T) -> Result<()> {
        debug!("Updating node {} with id {}", T::KIND, node.id());

        let body = node.body();
        let body_str = serde_json::to_string(&body)?;

        self.conn
            .execute(
                "UPDATE nodes SET body = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ? AND kind = ?",
                params![body_str, node.id() as i64, T::KIND],
            )
            .await?;

        Ok(())
    }

    async fn delete_node<T: Node>(&self, id: u64) -> Result<()> {
        debug!("Deleting node {} with id {}", T::KIND, id);

        self.conn
            .execute(
                "DELETE FROM nodes WHERE id = ? AND kind = ?",
                params![id as i64, T::KIND],
            )
            .await?;

        Ok(())
    }

    async fn get_targets<S: Node, T: Node, E: Edge<S, T>>(
        &self,
        source_id: u64,
    ) -> Result<Vec<T>> {
        debug!("Getting targets for source {} via edge {}", source_id, E::KIND);

        let mut rows = self
            .conn
            .query(
                r#"
                SELECT json_set(n.body, '$.id', n.id) as body
                FROM nodes n
                INNER JOIN edges e ON e.target_id = n.id
                WHERE e.source_id = ? AND e.kind = ? AND n.kind = ?
                "#,
                params![source_id as i64, E::KIND, T::KIND],
            )
            .await?;

        let mut targets = Vec::new();
        while let Some(row) = rows.next().await? {
            let body_str: String = row.get(0)?;
            let node = serde_json::from_str::<T>(&body_str)?;
            targets.push(node);
        }

        Ok(targets)
    }

    async fn get_sources<S: Node, T: Node, E: Edge<S, T>>(
        &self,
        target_id: u64,
    ) -> Result<Vec<S>> {
        debug!("Getting sources for target {} via edge {}", target_id, E::KIND);

        let mut rows = self
            .conn
            .query(
                r#"
                SELECT json_set(n.body, '$.id', n.id) as body
                FROM nodes n
                INNER JOIN edges e ON e.source_id = n.id
                WHERE e.target_id = ? AND e.kind = ? AND n.kind = ?
                "#,
                params![target_id as i64, E::KIND, S::KIND],
            )
            .await?;

        let mut sources = Vec::new();
        while let Some(row) = rows.next().await? {
            let body_str: String = row.get(0)?;
            let node = serde_json::from_str::<S>(&body_str)?;
            sources.push(node);
        }

        Ok(sources)
    }

    async fn create_edge<S: Node, T: Node, E: Edge<S, T>>(&self, edge: E) -> Result<()> {
        debug!(
            "Creating edge {} from {} to {}",
            E::KIND,
            edge.source_id(),
            edge.target_id()
        );

        let properties = edge.properties();
        let properties_str = serde_json::to_string(&properties)?;

        self.conn
            .execute(
                "INSERT INTO edges (kind, source_id, target_id, properties) VALUES (?, ?, ?, ?)",
                params![
                    E::KIND,
                    edge.source_id() as i64,
                    edge.target_id() as i64,
                    properties_str
                ],
            )
            .await?;

        Ok(())
    }

    async fn delete_edge<S: Node, T: Node, E: Edge<S, T>>(
        &self,
        source_id: u64,
        target_id: u64,
    ) -> Result<()> {
        debug!(
            "Deleting edge {} from {} to {}",
            E::KIND,
            source_id,
            target_id
        );

        self.conn
            .execute(
                "DELETE FROM edges WHERE kind = ? AND source_id = ? AND target_id = ?",
                params![E::KIND, source_id as i64, target_id as i64],
            )
            .await?;

        Ok(())
    }

    async fn execute_raw(&self, sql: &str) -> Result<Vec<serde_json::Value>> {
        debug!("Executing raw SQL: {}", sql);

        let mut rows = self.conn.query(sql, ()).await?;

        let mut results = Vec::new();
        while let Some(row) = rows.next().await? {
            // For raw queries, we return the first column as the value
            if let Ok(val) = row.get::<String>(0) {
                results.push(serde_json::json!(val));
            }
        }

        Ok(results)
    }
}
