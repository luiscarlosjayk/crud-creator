package services

import (
	"context"
	"encoding/json"
	"fmt"

	"github.com/crud-creator/go/internal/db"
	"github.com/crud-creator/go/internal/domain/entities"
)

// OrganizationService handles organization operations
type OrganizationService struct {
	repo db.SimpleGraph
}

// NewOrganizationService creates a new OrganizationService
func NewOrganizationService(repo db.SimpleGraph) *OrganizationService {
	return &OrganizationService{repo: repo}
}

// GetByCognitoGroup retrieves an organization by Cognito group name
func (s *OrganizationService) GetByCognitoGroup(ctx context.Context, groupName string) (*entities.Organization, error) {
	// In a full implementation, this would query by a cognito_group edge
	// For now, return the first organization (default)
	orgs, err := s.repo.ListNodes(ctx, "organization")
	if err != nil {
		return nil, fmt.Errorf("failed to list organizations: %w", err)
	}

	if len(orgs) == 0 {
		return nil, db.ErrNotFound
	}

	org := &entities.Organization{}
	if err := mapToEntity(orgs[0], org); err != nil {
		return nil, err
	}

	return org, nil
}

// CreateAndReturn creates a new organization and returns it
func (s *OrganizationService) CreateAndReturn(ctx context.Context, name string) (*entities.Organization, error) {
	id, err := s.repo.InsertNode(ctx, &entities.CreateOrganization{
		Name: name,
	})
	if err != nil {
		return nil, fmt.Errorf("failed to create organization: %w", err)
	}

	return s.GetByID(ctx, id)
}

// GetByID retrieves an organization by ID
func (s *OrganizationService) GetByID(ctx context.Context, id uint64) (*entities.Organization, error) {
	body, err := s.repo.GetNodeByID(ctx, id, "organization")
	if err != nil {
		return nil, err
	}

	org := &entities.Organization{
		ID: id,
	}

	if err := mapToEntity(body, org); err != nil {
		return nil, err
	}

	return org, nil
}

// ListAll returns all organizations
func (s *OrganizationService) ListAll(ctx context.Context) ([]*entities.Organization, error) {
	bodies, err := s.repo.ListNodes(ctx, "organization")
	if err != nil {
		return nil, fmt.Errorf("failed to list organizations: %w", err)
	}

	var orgs []*entities.Organization
	for _, body := range bodies {
		org := &entities.Organization{}
		if err := mapToEntity(body, org); err != nil {
			return nil, err
		}
		orgs = append(orgs, org)
	}

	return orgs, nil
}

// mapToEntity maps a map to an entity
func mapToEntity(data map[string]interface{}, v interface{}) error {
	// Convert map to JSON and back to ensure proper unmarshaling
	jsonBytes, err := json.Marshal(data)
	if err != nil {
		return fmt.Errorf("failed to marshal data: %w", err)
	}

	if err := json.Unmarshal(jsonBytes, v); err != nil {
		return fmt.Errorf("failed to unmarshal data: %w", err)
	}

	return nil
}
