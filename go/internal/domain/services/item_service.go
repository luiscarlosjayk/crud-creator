package services

import (
	"context"
	"fmt"
	"time"

	"github.com/crud-creator/go/internal/db"
	"github.com/crud-creator/go/internal/domain/entities"
)

// ItemService handles item CRUD operations
type ItemService struct {
	repo db.SimpleGraph
}

// NewItemService creates a new ItemService
func NewItemService(repo db.SimpleGraph) *ItemService {
	return &ItemService{repo: repo}
}

// ListByOrg returns all items for an organization
func (s *ItemService) ListByOrg(ctx context.Context, orgID uint64) ([]*entities.Item, error) {
	bodies, err := s.repo.ListNodes(ctx, "item")
	if err != nil {
		return nil, fmt.Errorf("failed to list items: %w", err)
	}

	var items []*entities.Item
	for _, body := range bodies {
		item := &entities.Item{}
		if err := mapToEntity(body, item); err != nil {
			return nil, err
		}

		// Filter by organization
		if item.OrganizationID == orgID {
			items = append(items, item)
		}
	}

	return items, nil
}

// GetByID retrieves an item by ID
func (s *ItemService) GetByID(ctx context.Context, id uint64) (*entities.Item, error) {
	body, err := s.repo.GetNodeByID(ctx, id, "item")
	if err != nil {
		return nil, err
	}

	item := &entities.Item{
		ID: id,
	}

	if err := mapToEntity(body, item); err != nil {
		return nil, err
	}

	return item, nil
}

// Create creates a new item
func (s *ItemService) Create(ctx context.Context, name, description string, orgID uint64) (*entities.Item, error) {
	now := time.Now().UTC().Format(time.RFC3339)

	id, err := s.repo.InsertNode(ctx, &entities.CreateItem{
		Name:            name,
		Description:     description,
		Status:          "active",
		OrganizationID:  orgID,
	})
	if err != nil {
		return nil, fmt.Errorf("failed to create item: %w", err)
	}

	// Update the node to include timestamps
	body := map[string]interface{}{
		"name":              name,
		"description":       description,
		"status":            "active",
		"organization_id":   orgID,
		"created_at":        now,
		"updated_at":        now,
	}

	if err := s.repo.UpdateNodeBody(ctx, id, body); err != nil {
		// Clean up if update fails
		s.repo.DeleteNodeByID(ctx, id)
		return nil, fmt.Errorf("failed to update item: %w", err)
	}

	return s.GetByID(ctx, id)
}

// Update updates an existing item
func (s *ItemService) Update(ctx context.Context, id uint64, name, description, status string) (*entities.Item, error) {
	// Verify item exists
	item, err := s.GetByID(ctx, id)
	if err != nil {
		return nil, err
	}

	now := time.Now().UTC().Format(time.RFC3339)

	body := map[string]interface{}{
		"name":              name,
		"description":       description,
		"status":            status,
		"organization_id":   item.OrganizationID,
		"created_at":        item.CreatedAt,
		"updated_at":        now,
	}

	if err := s.repo.UpdateNodeBody(ctx, id, body); err != nil {
		return nil, fmt.Errorf("failed to update item: %w", err)
	}

	return s.GetByID(ctx, id)
}

// Delete deletes an item
func (s *ItemService) Delete(ctx context.Context, id uint64) error {
	return s.repo.DeleteNodeByID(ctx, id)
}
