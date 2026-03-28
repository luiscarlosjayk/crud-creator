package db

import (
	"context"
)

// Node represents an entity that can be stored and retrieved
type Node interface {
	Kind() string
	ID() uint64
	Body() map[string]interface{}
}

// CreateNode represents an entity to be inserted (without ID)
type CreateNode interface {
	Kind() string
	Body() map[string]interface{}
}

// Edge represents a relationship between two nodes
type Edge interface {
	Kind() string
	SourceID() uint64
	TargetID() uint64
	Properties() map[string]interface{}
}

// SimpleGraph defines CRUD and graph traversal operations
type SimpleGraph interface {
	// Node operations
	InsertNode(ctx context.Context, node CreateNode) (uint64, error)
	GetNodeByID(ctx context.Context, id uint64, kind string) (map[string]interface{}, error)
	ListNodes(ctx context.Context, kind string) ([]map[string]interface{}, error)
	CountNodes(ctx context.Context, kind string) (uint64, error)
	UpdateNodeBody(ctx context.Context, id uint64, body map[string]interface{}) error
	DeleteNodeByID(ctx context.Context, id uint64) error

	// Edge operations
	InsertEdge(ctx context.Context, kind string, sourceID, targetID uint64, properties map[string]interface{}) error
	DeleteEdge(ctx context.Context, kind string, sourceID, targetID uint64) error

	// Graph traversal
	GetTargets(ctx context.Context, sourceID uint64, edgeKind string, nodeKind string) ([]map[string]interface{}, error)
	GetTarget(ctx context.Context, sourceID uint64, edgeKind string, nodeKind string) (map[string]interface{}, error)
}
