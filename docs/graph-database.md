# Graph Database Pattern Guide

This guide explains the **SimpleGraph** pattern — a lightweight graph database layered on SQLite that powers all three flavors of crud-creator.

## Overview

The SimpleGraph pattern is a generic CRUD + graph traversal interface implemented identically across Rust, Go, and TypeScript. It stores:

- **Nodes** — Domain entities (Item, Organization, Task, etc.)
- **Edges** — Relationships between entities (Organization owns Item, User belongs to Organization)

All data is persisted in **SQLite** (locally) or **Turso** (remote), enabling:
- Type-safe queries in each language
- Multi-tenancy via organization_id in node bodies
- Graph traversal (get all items owned by an org)
- Full ACID transactions

## Schema

The database has two tables plus indexes.

### Nodes Table

Stores all entities as rows:

```sql
CREATE TABLE IF NOT EXISTS nodes (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    kind            TEXT NOT NULL,
    body            JSONB,
    organization_id INTEGER,
    created_at      TEXT,
    updated_at      TEXT
);

CREATE INDEX IF NOT EXISTS idx_nodes_kind ON nodes(kind);
CREATE INDEX IF NOT EXISTS idx_nodes_org ON nodes(organization_id);
```

**Columns:**
- `id` — Auto-incrementing primary key
- `kind` — Entity type (e.g., "item", "task", "organization")
- `body` — JSON blob storing all entity data
- `organization_id` — For efficient org-scoped queries (optional, denormalized)
- `created_at`, `updated_at` — Timestamps

**Example rows:**
```
id | kind         | body
1  | organization | {"id": 1, "name": "Acme Corp", ...}
2  | item         | {"id": 2, "name": "Widget", "organization_id": 1, ...}
3  | item         | {"id": 3, "name": "Gadget", "organization_id": 1, ...}
```

### Edges Table

Stores relationships between nodes:

```sql
CREATE TABLE IF NOT EXISTS edges (
    kind        TEXT NOT NULL,
    source_id   INTEGER NOT NULL,
    target_id   INTEGER NOT NULL,
    properties  JSONB,
    UNIQUE(kind, source_id, target_id, properties) ON CONFLICT REPLACE,
    FOREIGN KEY(source_id) REFERENCES nodes(id) ON DELETE CASCADE,
    FOREIGN KEY(target_id) REFERENCES nodes(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_edges_source ON edges(source_id);
CREATE INDEX IF NOT EXISTS idx_edges_target ON edges(target_id);
CREATE INDEX IF NOT EXISTS idx_edges_kind ON edges(kind);
```

**Columns:**
- `kind` — Edge type (e.g., "has_item", "has_user", "belongs_to")
- `source_id` — ID of source node
- `target_id` — ID of target node
- `properties` — Optional metadata (e.g., role, permission level)

**Example rows:**
```
kind     | source_id | target_id | properties
has_item | 1         | 2         | {}
has_item | 1         | 3         | {}
has_user | 1         | 42        | {"role": "admin"}
```

## The json_set Pattern

When inserting a node, the ID doesn't exist yet (it's auto-generated). Deserialization expects the ID in the body. The solution uses `json_set`:

### Problem

```rust
// Before insertion, CreateItem has no ID
let create = CreateItem { name: "Widget", ... };  // No ID field!

// After insertion in DB, the row has an ID
// But the Rust struct needs to be deserialized with ID included
```

### Solution

During deserialization, inject the ID back into the JSON body:

```sql
-- Insert the node
INSERT INTO nodes (kind, body) VALUES ('item', ?)
-- Result: id=2, body={"name": "Widget", ...}

-- Query back with ID injected into JSON
SELECT json_set(body, '$.id', id) AS body FROM nodes WHERE id = 2
-- Result: {"id": 2, "name": "Widget", ...}

-- Now the JSON includes the ID, so deserialization succeeds
```

### Rust Example

```rust
// In db/repository.rs
pub async fn insert<C: CreateNode, N: Node>(&self, create: &C) -> Result<N> {
    let body = create.body();
    let kind = C::KIND;

    let mut stmt = self.db.prepare(
        "INSERT INTO nodes (kind, body) VALUES (?, json(?)) RETURNING id"
    )?;
    let id: u64 = stmt.query_row([kind, &body.to_string()], |row| row.get(0))?;

    // Fetch with ID injected
    let mut stmt = self.db.prepare(
        "SELECT json_set(body, '$.id', ?) FROM nodes WHERE id = ?"
    )?;
    let body_with_id: String = stmt.query_row([id, id], |row| row.get(0))?;

    // Deserialize to Node type
    let node: N = serde_json::from_str(&body_with_id)?;
    Ok(node)
}
```

### TypeScript Example

```typescript
// In db/repository.ts
async insert<C, N>(kind: string, create: C): Promise<N> {
    const body = JSON.stringify(create);

    const result = await this.db.execute(
        'INSERT INTO nodes (kind, body) VALUES (?, json(?)) RETURNING id',
        [kind, body]
    );
    const id = result.lastID;

    // Fetch with ID injected
    const rows = await this.db.execute(
        "SELECT json_set(body, '$.id', ?) AS body FROM nodes WHERE id = ?",
        [id, id]
    );

    // Deserialize to Node type
    return JSON.parse(rows.rows[0].body) as N;
}
```

## Node Trait/Interface

Each language defines Node differently but with the same concept:

### Rust

```rust
// db/traits/node.rs
pub trait Node: Serialize + Deserialize<'a> {
    const KIND: &'static str;
    fn id(&self) -> u64;
    fn body(&self) -> Value;
}

// domain/entities/item.rs
impl Node for Item {
    const KIND: &'static str = "item";
    fn id(&self) -> u64 { self.id }
    fn body(&self) -> Value { serde_json::to_value(self).unwrap() }
}
```

### Go

```go
// internal/db/types.go
type Node interface {
    Kind() string
    ID() uint64
    Body() map[string]interface{}
}

// internal/domain/entities/item.go
func (i *Item) Kind() string { return "item" }
func (i *Item) ID() uint64 { return i.ID }
func (i *Item) Body() map[string]interface{} {
    return map[string]interface{}{ "id": i.ID, "name": i.Name, ... }
}
```

### TypeScript

```typescript
// src/db/types.ts
export interface Node {
  KIND: string;
  id(): number;
  body(): Record<string, unknown>;
}

// src/domain/entities/item.ts
export const ITEM_KIND = 'item';
export interface Item extends Node {
  KIND: 'item';
  id(): number;
  body(): Record<string, unknown>;
}
```

### CreateNode Trait/Interface

For insertion (entity without ID yet):

#### Rust
```rust
pub trait CreateNode: Serialize {
    const KIND: &'static str;
    fn body(&self) -> Value;
}
```

#### Go
```go
type CreateNode interface {
    Kind() string
    Body() map[string]interface{}
}
```

#### TypeScript
```typescript
export interface CreateNode {
  KIND: string;
  body(): Record<string, unknown>;
}
```

## Edge Trait/Interface

Edges are typed relationships. The generic parameter specifies source and target node types.

### Rust

```rust
// db/traits/edge.rs
pub trait Edge<S: Node, T: Node> {
    const KIND: &'static str;
    fn source_id(&self) -> u64;
    fn target_id(&self) -> u64;
}

// domain/entities/item.rs
pub struct HasItem {
    pub organization_id: u64,
    pub item_id: u64,
}

impl Edge<Organization, Item> for HasItem {
    const KIND: &'static str = "has_item";
    fn source_id(&self) -> u64 { self.organization_id }
    fn target_id(&self) -> u64 { self.item_id }
}
```

### Go

```go
// internal/db/types.go
type Edge interface {
    Kind() string
    SourceID() uint64
    TargetID() uint64
}

// internal/domain/entities/edges.go
type HasItem struct {
    OrganizationID uint64
    ItemID         uint64
}

func (e *HasItem) Kind() string { return "has_item" }
func (e *HasItem) SourceID() uint64 { return e.OrganizationID }
func (e *HasItem) TargetID() uint64 { return e.ItemID }
```

### TypeScript

```typescript
// src/db/types.ts
export interface Edge {
  KIND: string;
  sourceId(): number;
  targetId(): number;
}

// src/domain/entities/index.ts
export interface HasItem extends Edge {
  KIND: 'has_item';
  organization_id: number;
  item_id: number;
  sourceId(): number;
  targetId(): number;
}
```

## CRUD Operations

All three languages implement the same CRUD interface.

### Insert Node

```rust
// Rust
let create = CreateItem { name: "Widget", ... };
let item = repo.insert::<CreateItem, Item>(&create).await?;

// Go
create := &CreateItem{Name: "Widget", ...}
item, err := svc.Create(ctx, create)

// TypeScript
const create = { name: 'Widget', ... };
const item = await repo.insert('item', create);
```

**SQL:**
```sql
INSERT INTO nodes (kind, body) VALUES ('item', json(?))
```

### Get Node by ID

```rust
// Rust
let item = repo.get::<Item>(item_id).await?;

// Go
item, err := svc.Get(ctx, itemID)

// TypeScript
const item = await repo.get<Item>(itemId);
```

**SQL:**
```sql
SELECT json_set(body, '$.id', id) FROM nodes WHERE id = ?
```

### List All Nodes of a Kind

```rust
// Rust
let items = repo.list::<Item>().await?;

// Go
items, err := repo.List(ctx, "item", &Item{})

// TypeScript
const items = await repo.list<Item>('item');
```

**SQL:**
```sql
SELECT json_set(body, '$.id', id) FROM nodes WHERE kind = 'item'
```

### Count Nodes of a Kind

```rust
let count = repo.count::<Item>().await?;
```

**SQL:**
```sql
SELECT COUNT(*) FROM nodes WHERE kind = 'item'
```

### Update Node

```rust
let updated_item = Item { id: 2, name: "New Name", ... };
repo.update(&updated_item).await?;

// Go
item.Name = "New Name"
item.UpdatedAt = time.Now().Format(time.RFC3339)
err := svc.Update(ctx, &item)

// TypeScript
item.name = 'New Name';
await repo.update('item', item);
```

**SQL:**
```sql
UPDATE nodes SET body = json(?), updated_at = ? WHERE id = ? AND kind = ?
```

### Delete Node

```rust
repo.delete::<Item>(item_id).await?;
```

**SQL:**
```sql
DELETE FROM nodes WHERE id = ? AND kind = ?
```

Edges are cascade-deleted via foreign key constraint.

## Graph Traversal

The real power: traverse relationships.

### Get Targets (outgoing edges)

"Get all items owned by organization 1"

```rust
// Rust: Organization --has_item--> Item
let items = repo.get_targets::<Item>(org_id, "has_item").await?;

// Go
items, err := svc.List(ctx, orgID) // Internally calls get_targets

// TypeScript
const items = await repo.getTargets<Item>(orgId, 'has_item');
```

**SQL:**
```sql
SELECT json_set(n.body, '$.id', n.id) FROM nodes n
WHERE n.id IN (
    SELECT target_id FROM edges WHERE source_id = ? AND kind = 'has_item'
)
```

### Get Sources (incoming edges)

"Get all organizations that have user 42"

```rust
let orgs = repo.get_sources::<Organization>(user_id, "belongs_to").await?;
```

**SQL:**
```sql
SELECT json_set(n.body, '$.id', n.id) FROM nodes n
WHERE n.id IN (
    SELECT source_id FROM edges WHERE target_id = ? AND kind = 'belongs_to'
)
```

### Get Single Target (shorthand)

"Get the organization that owns item 5"

```rust
let org = repo.get_target::<Organization>(item_id, "has_item").await?;
```

### Insert Edge

```rust
let edge = HasItem {
    organization_id: 1,
    item_id: 5,
};
repo.insert_edge(&edge).await?;

// Go
err := repo.InsertEdge(ctx, &HasItem{...})

// TypeScript
await repo.insertEdge('has_item', orgId, itemId);
```

**SQL:**
```sql
INSERT INTO edges (kind, source_id, target_id) VALUES (?, ?, ?)
```

### Delete Edge

```rust
repo.delete_edge("has_item", org_id, item_id).await?;

// TypeScript
await repo.deleteEdge('has_item', orgId, itemId);
```

**SQL:**
```sql
DELETE FROM edges WHERE kind = ? AND source_id = ? AND target_id = ?
```

## Multi-Tenancy

The pattern enables org-scoped queries by storing `organization_id` in the node body.

### Entity Structure

```rust
pub struct Item {
    pub id: u64,
    pub name: String,
    pub organization_id: u64,  // ← Multi-tenancy key
    // ...
}
```

### Service Layer

Services always filter by `organization_id`:

```rust
pub async fn list(repo: &Repository, org_id: u64) -> Result<Vec<Item>> {
    // Fetch via edge: Organization --has_item--> Item
    // Only items in this org are returned
    repo.get_targets::<Item>(org_id, "has_item").await
}
```

### Query Example

```sql
-- Get all items for organization 5
SELECT json_set(n.body, '$.id', n.id) FROM nodes n
WHERE n.id IN (
    SELECT target_id FROM edges
    WHERE source_id = 5 AND kind = 'has_item'
)
-- Only returns items with organization_id = 5
```

## Adding a New Entity

Generic steps (language-agnostic) for adding an entity to the graph:

1. **Define the entity struct** with JSON serialization
   - Include `id`, `organization_id`, `created_at`, `updated_at`
   - Implement Node trait/interface with `KIND` constant

2. **Create CreateEntity variant** (for insertion)
   - Omit `id` (auto-generated)
   - Implement CreateNode trait/interface

3. **Define edge types** (e.g., HasEntity, BelongsTo)
   - Implement Edge trait/interface

4. **Add service methods**
   - `list(org_id)` → `get_targets(org_id, "has_entity")`
   - `get(id)` → `get(id)`
   - `create(org_id, ...)` → `insert()` then `insert_edge()`
   - `update(id, ...)` → fetch, modify, `update()`
   - `delete(id)` → `delete()`

5. **Create route handlers** that call service methods

6. **Create HTML views** to display entities

7. **Register routes** in the main router

See the individual flavor guides (rust.md, go.md, typescript.md) for language-specific examples.

## Migration Pattern

Each repository runs an idempotent migration on startup, creating schema if it doesn't exist.

### Rust

```rust
// db/repository.rs
impl Repository {
    pub async fn new(db_path: &str) -> Result<Self> {
        let db = rusqlite::Connection::open(db_path)?;

        // Idempotent: CREATE TABLE IF NOT EXISTS
        db.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS nodes (id INTEGER PRIMARY KEY, ...);
            CREATE TABLE IF NOT EXISTS edges (...);
            CREATE INDEX IF NOT EXISTS idx_edges_source ON edges(source_id);
            -- ...
            "#
        )?;

        Ok(Repository { db: Arc::new(Mutex::new(db)) })
    }
}
```

### Go

```go
// internal/db/repository.go
func NewRepository(dbPath string) (*Repository, error) {
    db, err := libsql.Open("file:" + dbPath)
    if err != nil {
        return nil, err
    }

    // Idempotent migration
    if _, err := db.Exec(context.Background(), `
        CREATE TABLE IF NOT EXISTS nodes (id INTEGER PRIMARY KEY, ...);
        CREATE TABLE IF NOT EXISTS edges (...);
        ...
    `); err != nil {
        return nil, err
    }

    return &Repository{db: db}, nil
}
```

### TypeScript

```typescript
// src/db/repository.ts
export class Repository {
    async initialize(): Promise<void> {
        // Idempotent migration
        await this.db.execute(`
            CREATE TABLE IF NOT EXISTS nodes (id INTEGER PRIMARY KEY, ...);
            CREATE TABLE IF NOT EXISTS edges (...);
            ...
        `);
    }
}
```

## Transactions

For multi-step operations (insert node + insert edge), wrap in a transaction:

```rust
// Rust
db.transaction(|tx| {
    tx.execute("INSERT INTO nodes ...")?;
    tx.execute("INSERT INTO edges ...")?;
    Ok(())
})?;
```

```go
// Go
err := db.Exec(ctx, "BEGIN TRANSACTION")
defer db.Exec(ctx, "ROLLBACK")
// ... perform operations
db.Exec(ctx, "COMMIT")
```

```typescript
// TypeScript (if using raw SQL)
await db.execute('BEGIN TRANSACTION');
try {
    await db.execute('INSERT INTO nodes ...');
    await db.execute('INSERT INTO edges ...');
    await db.execute('COMMIT');
} catch (err) {
    await db.execute('ROLLBACK');
    throw err;
}
```

## Summary

The SimpleGraph pattern provides:

- **Type safety** — Entities define their structure; graph operations are strongly typed
- **Flexibility** — Any entity type can be added without schema changes (just adds nodes)
- **Multi-tenancy** — Organization-scoped queries via edges and node bodies
- **Simplicity** — Two tables, no ORM, raw SQL under the hood
- **Language parity** — Same pattern across Rust, Go, TypeScript

It's ideal for rapid prototyping and small-to-medium applications where a full graph database or ORM is overkill.
