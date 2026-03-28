package entities

// Item represents a generic item (CRUD example entity)
type Item struct {
	ID             uint64 `json:"id"`
	Name           string `json:"name"`
	Description    string `json:"description"`
	Status         string `json:"status"` // "active" or "archived"
	OrganizationID uint64 `json:"organization_id"`
	CreatedAt      string `json:"created_at"`
	UpdatedAt      string `json:"updated_at"`
}

// Kind returns the node kind for Item
func (i *Item) Kind() string {
	return "item"
}

// ItemID returns the item ID
func (i *Item) ItemID() uint64 {
	return i.ID
}

// Body returns the item as a map
func (i *Item) Body() map[string]interface{} {
	return map[string]interface{}{
		"name":              i.Name,
		"description":       i.Description,
		"status":            i.Status,
		"organization_id":   i.OrganizationID,
		"created_at":        i.CreatedAt,
		"updated_at":        i.UpdatedAt,
	}
}

// CreateItem represents a new item to be created
type CreateItem struct {
	Name            string
	Description     string
	Status          string
	OrganizationID  uint64
}

// Kind returns the node kind
func (ci *CreateItem) Kind() string {
	return "item"
}

// Body returns the item as a map
func (ci *CreateItem) Body() map[string]interface{} {
	return map[string]interface{}{
		"name":              ci.Name,
		"description":       ci.Description,
		"status":            ci.Status,
		"organization_id":   ci.OrganizationID,
	}
}
