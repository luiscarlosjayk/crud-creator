package db

import (
	"context"
	"database/sql"
	"fmt"
	"strings"

	_ "github.com/tursodatabase/go-libsql"
)

// OpenConnection opens a database connection via libsql (supports both local SQLite and remote Turso)
func OpenConnection(ctx context.Context, dbURL, tursoToken string) (*sql.DB, error) {
	// For Turso (remote), append auth token to URL
	if strings.Contains(dbURL, "libsql://") && tursoToken != "" {
		dbURL = fmt.Sprintf("%s?authToken=%s", dbURL, tursoToken)
	}

	conn, err := sql.Open("libsql", dbURL)
	if err != nil {
		return nil, fmt.Errorf("failed to open database: %w", err)
	}

	// Test connection
	if err := conn.PingContext(ctx); err != nil {
		conn.Close()
		return nil, fmt.Errorf("failed to ping database: %w", err)
	}

	return conn, nil
}
