package entities

// Organization represents an organization
type Organization struct {
	ID        uint64 `json:"id"`
	Name      string `json:"name"`
	CreatedAt string `json:"created_at"`
	UpdatedAt string `json:"updated_at"`
}

// Kind returns the node kind for Organization
func (o *Organization) Kind() string {
	return "organization"
}

// GetID returns the organization ID
func (o *Organization) GetID() uint64 {
	return o.ID
}

// Body returns the organization as a map
func (o *Organization) Body() map[string]interface{} {
	return map[string]interface{}{
		"name":       o.Name,
		"created_at": o.CreatedAt,
		"updated_at": o.UpdatedAt,
	}
}

// CreateOrganization represents a new organization to be created
type CreateOrganization struct {
	Name string
}

// Kind returns the node kind
func (co *CreateOrganization) Kind() string {
	return "organization"
}

// Body returns the organization as a map
func (co *CreateOrganization) Body() map[string]interface{} {
	return map[string]interface{}{
		"name": co.Name,
	}
}
