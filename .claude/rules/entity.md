---
description: Graph database entity and edge patterns used across all flavors
globs: ["rust/packages/domain/**", "go/internal/domain/**", "typescript/src/domain/**"]
---

# Entity & Edge Patterns

## Graph Database Schema

All entities are stored in two tables — the same across all flavors:

```sql
-- nodes: stores all entities
CREATE TABLE nodes (
    id    INTEGER PRIMARY KEY AUTOINCREMENT,
    kind  TEXT NOT NULL,
    body  JSONB NOT NULL
);

-- edges: stores relationships between entities
CREATE TABLE edges (
    kind        TEXT NOT NULL,
    source_id   INTEGER NOT NULL REFERENCES nodes(id),
    target_id   INTEGER NOT NULL REFERENCES nodes(id),
    properties  JSONB DEFAULT '{}',
    PRIMARY KEY (kind, source_id, target_id)
);
```

Key: `json_set(body, '$.id', id)` injects the row ID into the body when reading nodes. Multi-tenancy via `organization_id` in node body + `has_*` edges from Organization → Entity.

## SimpleGraph Interface

All flavors implement the same interface for node/edge CRUD:

| Operation | Rust | Go | TypeScript |
|-----------|------|----|------------|
| Insert node | `repo.create_node::<T>(body)` | `repo.InsertNode(ctx, node)` | `repo.insertNode(kind, body)` |
| Get node | `repo.get_node::<T>(id)` | `repo.GetNodeByID(ctx, id, kind)` | `repo.getNodeById<T>(id)` |
| List nodes | `repo.query_nodes::<T>(kind)` | `repo.ListNodes(ctx, kind)` | `repo.listNodes<T>(kind)` |
| Update node | `repo.update_node::<T>(id, body)` | `repo.UpdateNodeBody(ctx, id, body)` | `repo.updateNodeBody(id, body)` |
| Delete node | `repo.delete_node::<T>(id)` | `repo.DeleteNodeByID(ctx, id)` | `repo.deleteNodeById(id)` |
| Insert edge | `repo.create_edge(kind, src, tgt, props)` | `repo.InsertEdge(ctx, kind, src, tgt, props)` | `repo.insertEdge(kind, src, tgt, props)` |
| Get targets | `repo.get_targets::<T>(src, edge_kind, node_kind)` | `repo.GetTargets(ctx, src, edgeKind, nodeKind)` | `repo.getTargets<T>(src, edgeKind, nodeKind)` |

## Entity Definition Pattern

### Rust
```rust
// Entity struct with serde derives
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub status: ItemStatus,
    pub organization_id: String,
    pub created_at: String,
    pub updated_at: String,
}

// Status enum (serde rename_all lowercase)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemStatus { Active, Archived }

// Node trait — KIND is the string stored in nodes.kind
impl Node for Item {
    const KIND: &'static str = "item";
    fn id(&self) -> u64 { self.id }
    fn body(&self) -> Value { serde_json::to_value(self).unwrap() }
}

// CreateNode for insertion (no id, no timestamps)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateItem { pub name: String, pub description: Option<String>, pub status: ItemStatus, pub organization_id: String }
impl CreateNode for CreateItem {
    const KIND: &'static str = "item";
    fn body(&self) -> Value { serde_json::to_value(self).unwrap() }
}

// Edge: Organization → Item relationship
pub struct HasItem { pub source_id: u64, pub target_id: u64 }
impl Edge<Organization, Item> for HasItem {
    const KIND: &'static str = "has_item";
    fn source_id(&self) -> u64 { self.source_id }
    fn target_id(&self) -> u64 { self.target_id }
}
```

### Go
```go
// Entity struct with JSON tags
type Item struct {
    ID             uint64 `json:"id"`
    Name           string `json:"name"`
    Description    string `json:"description"`
    Status         string `json:"status"`
    OrganizationID string `json:"organization_id"`
    CreatedAt      string `json:"created_at"`
    UpdatedAt      string `json:"updated_at"`
}

// Node interface implementation
func (i Item) Kind() string                  { return "item" }
func (i Item) ID() uint64                    { return i.ID }
func (i Item) Body() map[string]interface{} { /* marshal to map */ }

// CreateItem for insertion
type CreateItem struct {
    Name           string `json:"name"`
    Description    string `json:"description"`
    Status         string `json:"status"`
    OrganizationID string `json:"organization_id"`
}
func (c CreateItem) Kind() string                  { return "item" }
func (c CreateItem) Body() map[string]interface{} { /* marshal to map */ }
```

### TypeScript
```typescript
export const ITEM_KIND = 'item';

export interface Item {
    id: number;
    name: string;
    description?: string;
    status: 'active' | 'archived';
    organization_id: string;
    created_at: string;
    updated_at: string;
}

export interface CreateItem {
    name: string;
    description?: string;
    status?: 'active' | 'archived';
    organization_id: string;
}
```

## Service Layer Pattern

Every entity service follows the same CRUD contract:

| Method | Input | Output | Notes |
|--------|-------|--------|-------|
| `listByOrg(orgId)` | organization ID | `Entity[]` | Filter nodes by `organization_id` in body |
| `getById(id)` | node ID | `Entity` | Direct node lookup |
| `create(data, orgId)` | CreateEntity + org | `Entity` | Set timestamps, insert node + edge |
| `update(id, partial)` | node ID + partial fields | `Entity` | Merge with existing body, update `updated_at` |
| `delete(id)` | node ID | void | Delete node (edges cascade or cleanup) |

Key patterns:
- **Timestamps**: `created_at` and `updated_at` set as ISO 8601 strings on create; `updated_at` updated on every update
- **Organization isolation**: List filters by org; Get/Update/Delete verify org match before proceeding
- **Edge creation**: On create, also insert `has_<entity>` edge from Organization node to new Entity node

## Edge Naming Convention

Edges follow the pattern `has_<entity_snake_case>`:
- Organization → Item: `has_item`
- Organization → Project: `has_project`
- Organization → Invoice: `has_invoice`

## CRUD Route Pattern

All flavors use the same URL structure:

| Method | Path | Handler | Description |
|--------|------|---------|-------------|
| GET | `/{entities}` | list | List page |
| GET | `/{entities}/new` | new form | Create form (BEFORE `/:id`) |
| POST | `/{entities}` | create | Create handler → redirect |
| GET | `/{entities}/:id` | detail | Detail page |
| GET | `/{entities}/:id/edit` | edit form | Edit form |
| POST | `/{entities}/:id/edit` | update | Update handler → redirect |
| POST | `/{entities}/:id/delete` | delete | Delete → redirect (Rust/Go) |
| DELETE | `/{entities}/:id` | delete | Delete via fetch (TypeScript) |

**Critical**: Register `/new` and `/:id/edit` routes BEFORE `/:id` in Axum and Hono (Chi handles this automatically).

## HTML Form Constraints

- HTML forms only support GET and POST methods
- Rust and Go use `POST /{entities}/{id}/delete` with a form + confirm dialog
- TypeScript uses `fetch('/{entities}/{id}', { method: 'DELETE' })` via JavaScript
- All mutations follow POST-Redirect-GET to prevent duplicate submissions
