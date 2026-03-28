package db

import (
	"context"
	"database/sql"
	"encoding/json"
	"fmt"
	"time"
)

// Repository implements SimpleGraph using SQLite via libsql
type Repository struct {
	db *sql.DB
}

// NewRepository creates a new Repository
func NewRepository(db *sql.DB) *Repository {
	return &Repository{db: db}
}

// InitSchema creates the necessary tables and performs migrations
func (r *Repository) InitSchema(ctx context.Context) error {
	// Create nodes table
	nodesSQL := `
	CREATE TABLE IF NOT EXISTS nodes (
		id INTEGER PRIMARY KEY AUTOINCREMENT,
		kind TEXT NOT NULL,
		body TEXT NOT NULL,
		created_at TEXT NOT NULL,
		updated_at TEXT NOT NULL
	);
	CREATE INDEX IF NOT EXISTS idx_nodes_kind ON nodes(kind);
	`

	// Create edges table
	edgesSQL := `
	CREATE TABLE IF NOT EXISTS edges (
		kind TEXT NOT NULL,
		source_id INTEGER NOT NULL,
		target_id INTEGER NOT NULL,
		properties TEXT,
		created_at TEXT NOT NULL,
		PRIMARY KEY (kind, source_id, target_id),
		FOREIGN KEY (source_id) REFERENCES nodes(id) ON DELETE CASCADE,
		FOREIGN KEY (target_id) REFERENCES nodes(id) ON DELETE CASCADE
	);
	CREATE INDEX IF NOT EXISTS idx_edges_source ON edges(source_id);
	CREATE INDEX IF NOT EXISTS idx_edges_target ON edges(target_id);
	`

	tx, err := r.db.BeginTx(ctx, nil)
	if err != nil {
		return fmt.Errorf("failed to begin transaction: %w", err)
	}
	defer tx.Rollback()

	for _, sql := range []string{nodesSQL, edgesSQL} {
		if _, err := tx.ExecContext(ctx, sql); err != nil {
			return fmt.Errorf("failed to execute schema SQL: %w", err)
		}
	}

	if err := tx.Commit(); err != nil {
		return fmt.Errorf("failed to commit transaction: %w", err)
	}

	// Run migrations
	if err := r.migrate(ctx); err != nil {
		return fmt.Errorf("failed to run migrations: %w", err)
	}

	return nil
}

// migrate performs database migrations
func (r *Repository) migrate(ctx context.Context) error {
	// Check if default organization exists
	var count int
	err := r.db.QueryRowContext(
		ctx,
		`SELECT COUNT(*) FROM nodes WHERE kind = 'organization'`,
	).Scan(&count)

	if err != nil && err != sql.ErrNoRows {
		return err
	}

	if count == 0 {
		// Create default organization
		now := time.Now().UTC().Format(time.RFC3339)
		orgBody := map[string]interface{}{
			"name": "Default Organization",
		}
		bodyJSON, _ := json.Marshal(orgBody)

		_, err := r.db.ExecContext(
			ctx,
			`INSERT INTO nodes (kind, body, created_at, updated_at) VALUES (?, ?, ?, ?)`,
			"organization", string(bodyJSON), now, now,
		)
		if err != nil {
			return fmt.Errorf("failed to create default organization: %w", err)
		}
	}

	return nil
}

// InsertNode inserts a new node and returns its ID
func (r *Repository) InsertNode(ctx context.Context, node CreateNode) (uint64, error) {
	now := time.Now().UTC().Format(time.RFC3339)
	bodyJSON, err := json.Marshal(node.Body())
	if err != nil {
		return 0, fmt.Errorf("failed to marshal body: %w", err)
	}

	result, err := r.db.ExecContext(
		ctx,
		`INSERT INTO nodes (kind, body, created_at, updated_at) VALUES (?, ?, ?, ?)`,
		node.Kind(), string(bodyJSON), now, now,
	)
	if err != nil {
		return 0, fmt.Errorf("failed to insert node: %w", err)
	}

	id, err := result.LastInsertId()
	if err != nil {
		return 0, fmt.Errorf("failed to get last insert id: %w", err)
	}

	return uint64(id), nil
}

// GetNodeByID retrieves a node by ID
func (r *Repository) GetNodeByID(ctx context.Context, id uint64, kind string) (map[string]interface{}, error) {
	var bodyJSON string
	err := r.db.QueryRowContext(
		ctx,
		`SELECT json_set(body, '$.id', ?) FROM nodes WHERE id = ? AND kind = ?`,
		id, id, kind,
	).Scan(&bodyJSON)

	if err == sql.ErrNoRows {
		return nil, ErrNotFound
	}
	if err != nil {
		return nil, fmt.Errorf("failed to query node: %w", err)
	}

	var body map[string]interface{}
	if err := json.Unmarshal([]byte(bodyJSON), &body); err != nil {
		return nil, fmt.Errorf("failed to unmarshal body: %w", err)
	}

	return body, nil
}

// ListNodes retrieves all nodes of a given kind
func (r *Repository) ListNodes(ctx context.Context, kind string) ([]map[string]interface{}, error) {
	rows, err := r.db.QueryContext(
		ctx,
		`SELECT json_set(body, '$.id', id) FROM nodes WHERE kind = ? ORDER BY id DESC`,
		kind,
	)
	if err != nil {
		return nil, fmt.Errorf("failed to query nodes: %w", err)
	}
	defer rows.Close()

	var results []map[string]interface{}
	for rows.Next() {
		var bodyJSON string
		if err := rows.Scan(&bodyJSON); err != nil {
			return nil, fmt.Errorf("failed to scan node: %w", err)
		}

		var body map[string]interface{}
		if err := json.Unmarshal([]byte(bodyJSON), &body); err != nil {
			return nil, fmt.Errorf("failed to unmarshal body: %w", err)
		}

		results = append(results, body)
	}

	if err := rows.Err(); err != nil {
		return nil, fmt.Errorf("failed to iterate rows: %w", err)
	}

	return results, nil
}

// CountNodes counts nodes of a given kind
func (r *Repository) CountNodes(ctx context.Context, kind string) (uint64, error) {
	var count uint64
	err := r.db.QueryRowContext(
		ctx,
		`SELECT COUNT(*) FROM nodes WHERE kind = ?`,
		kind,
	).Scan(&count)
	if err != nil {
		return 0, fmt.Errorf("failed to count nodes: %w", err)
	}
	return count, nil
}

// UpdateNodeBody updates a node's body
func (r *Repository) UpdateNodeBody(ctx context.Context, id uint64, body map[string]interface{}) error {
	now := time.Now().UTC().Format(time.RFC3339)
	bodyJSON, err := json.Marshal(body)
	if err != nil {
		return fmt.Errorf("failed to marshal body: %w", err)
	}

	result, err := r.db.ExecContext(
		ctx,
		`UPDATE nodes SET body = ?, updated_at = ? WHERE id = ?`,
		string(bodyJSON), now, id,
	)
	if err != nil {
		return fmt.Errorf("failed to update node: %w", err)
	}

	rows, err := result.RowsAffected()
	if err != nil {
		return fmt.Errorf("failed to get rows affected: %w", err)
	}

	if rows == 0 {
		return ErrNotFound
	}

	return nil
}

// DeleteNodeByID deletes a node by ID
func (r *Repository) DeleteNodeByID(ctx context.Context, id uint64) error {
	result, err := r.db.ExecContext(
		ctx,
		`DELETE FROM nodes WHERE id = ?`,
		id,
	)
	if err != nil {
		return fmt.Errorf("failed to delete node: %w", err)
	}

	rows, err := result.RowsAffected()
	if err != nil {
		return fmt.Errorf("failed to get rows affected: %w", err)
	}

	if rows == 0 {
		return ErrNotFound
	}

	return nil
}

// InsertEdge inserts an edge between two nodes
func (r *Repository) InsertEdge(ctx context.Context, kind string, sourceID, targetID uint64, properties map[string]interface{}) error {
	now := time.Now().UTC().Format(time.RFC3339)
	propsJSON, err := json.Marshal(properties)
	if err != nil {
		return fmt.Errorf("failed to marshal properties: %w", err)
	}

	_, err = r.db.ExecContext(
		ctx,
		`INSERT OR REPLACE INTO edges (kind, source_id, target_id, properties, created_at)
		 VALUES (?, ?, ?, ?, ?)`,
		kind, sourceID, targetID, string(propsJSON), now,
	)
	if err != nil {
		return fmt.Errorf("failed to insert edge: %w", err)
	}

	return nil
}

// DeleteEdge deletes an edge
func (r *Repository) DeleteEdge(ctx context.Context, kind string, sourceID, targetID uint64) error {
	result, err := r.db.ExecContext(
		ctx,
		`DELETE FROM edges WHERE kind = ? AND source_id = ? AND target_id = ?`,
		kind, sourceID, targetID,
	)
	if err != nil {
		return fmt.Errorf("failed to delete edge: %w", err)
	}

	rows, err := result.RowsAffected()
	if err != nil {
		return fmt.Errorf("failed to get rows affected: %w", err)
	}

	if rows == 0 {
		return ErrNotFound
	}

	return nil
}

// GetTargets retrieves all target nodes for a given source and edge kind
func (r *Repository) GetTargets(ctx context.Context, sourceID uint64, edgeKind string, nodeKind string) ([]map[string]interface{}, error) {
	rows, err := r.db.QueryContext(
		ctx,
		`SELECT json_set(n.body, '$.id', n.id) FROM edges e
		 JOIN nodes n ON e.target_id = n.id
		 WHERE e.source_id = ? AND e.kind = ? AND n.kind = ?
		 ORDER BY n.id DESC`,
		sourceID, edgeKind, nodeKind,
	)
	if err != nil {
		return nil, fmt.Errorf("failed to query targets: %w", err)
	}
	defer rows.Close()

	var results []map[string]interface{}
	for rows.Next() {
		var bodyJSON string
		if err := rows.Scan(&bodyJSON); err != nil {
			return nil, fmt.Errorf("failed to scan target: %w", err)
		}

		var body map[string]interface{}
		if err := json.Unmarshal([]byte(bodyJSON), &body); err != nil {
			return nil, fmt.Errorf("failed to unmarshal body: %w", err)
		}

		results = append(results, body)
	}

	if err := rows.Err(); err != nil {
		return nil, fmt.Errorf("failed to iterate rows: %w", err)
	}

	return results, nil
}

// GetTarget retrieves a single target node (expects exactly one)
func (r *Repository) GetTarget(ctx context.Context, sourceID uint64, edgeKind string, nodeKind string) (map[string]interface{}, error) {
	var bodyJSON string
	err := r.db.QueryRowContext(
		ctx,
		`SELECT json_set(n.body, '$.id', n.id) FROM edges e
		 JOIN nodes n ON e.target_id = n.id
		 WHERE e.source_id = ? AND e.kind = ? AND n.kind = ?
		 LIMIT 1`,
		sourceID, edgeKind, nodeKind,
	).Scan(&bodyJSON)

	if err == sql.ErrNoRows {
		return nil, ErrNotFound
	}
	if err != nil {
		return nil, fmt.Errorf("failed to query target: %w", err)
	}

	var body map[string]interface{}
	if err := json.Unmarshal([]byte(bodyJSON), &body); err != nil {
		return nil, fmt.Errorf("failed to unmarshal body: %w", err)
	}

	return body, nil
}
