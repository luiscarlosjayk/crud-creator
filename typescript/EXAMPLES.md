# TypeScript CRUD Creator - Usage Examples

## 1. Basic CRUD Operations

### Create an Item

```typescript
import { ItemService } from './domain/services/item-service';
import { Repository } from './db/repository';

const repo = new Repository();
const service = new ItemService(repo);

const item = await service.create({
  name: 'My First Item',
  description: 'A test item',
  status: 'active',
  organization_id: 1,
});

console.log(item);
// Output: { id: 1, name: 'My First Item', ... }
```

### Read an Item

```typescript
const item = await service.getById(1);
if (item) {
  console.log(item.name);
}
```

### Update an Item

```typescript
const updated = await service.update(1, {
  name: 'Updated Name',
  status: 'archived',
});

console.log(updated);
```

### Delete an Item

```typescript
await service.delete(1);
```

### List Items by Organization

```typescript
const items = await service.listByOrg(1);
console.log(`Found ${items.length} items`);

items.forEach((item) => {
  console.log(`- ${item.name}: ${item.status}`);
});
```

## 2. Working with the Graph Database

### Create Nodes Directly

```typescript
const repo = new Repository();
await repo.initialize();

// Insert a node
const id = await repo.insertNode('custom_entity', {
  title: 'My Entity',
  value: 42,
});

console.log(`Created node with ID: ${id}`);
```

### Retrieve Nodes

```typescript
// Get a single node
const node = await repo.getNodeById<any>(1);
console.log(node);

// List all nodes of a kind
const allItems = await repo.listNodes<Item>('item');
console.log(`Total items: ${allItems.length}`);

// Count nodes
const count = await repo.countNodes('item');
console.log(`Items in database: ${count}`);
```

### Update Nodes

```typescript
await repo.updateNodeBody(1, {
  name: 'Updated Name',
  status: 'archived',
  updated_at: new Date().toISOString(),
});
```

### Delete Nodes

```typescript
await repo.deleteNodeById(1);
```

### Create Edges (Relationships)

```typescript
// Create a many-to-many relationship
await repo.insertEdge('has_items', organizationId, itemId, {
  addedAt: new Date().toISOString(),
});

// Create an edge with metadata
await repo.insertEdge('assigned_to', itemId, userId, {
  role: 'owner',
  permissions: ['read', 'write'],
});
```

### Traverse Edges

```typescript
// Get all items owned by an organization
const items = await repo.getTargets<Item>(
  organizationId,     // source node ID
  'has_items',        // edge kind
  'item'              // target node kind
);

// Get a single target
const primaryItem = await repo.getTarget<Item>(
  organizationId,
  'primary_item',
  'item'
);
```

## 3. Authentication Flow

### Login

```typescript
// User navigates to /auth/login
// They're redirected to Cognito
// After authorization, redirect to /auth/callback
// Access token is stored in httpOnly cookie
```

### Access Token in Routes

```typescript
app.get('/protected', async (c) => {
  const claims = c.get('userClaims');

  console.log(`User: ${claims.username}`);
  console.log(`Email: ${claims.email}`);
  console.log(`Groups: ${claims['cognito:groups']}`);

  const orgContext = c.get('orgContext');
  console.log(`Organization: ${orgContext.organization.name}`);

  return c.json({ authenticated: true });
});
```

### Logout

```typescript
// GET /auth/logout
// Clears cookies and redirects to Cognito logout
// Returns to redirect_uri after logout
```

## 4. Creating Views with JSX

### Simple Component

```typescript
import type { FC } from 'hono/jsx';

interface WelcomeProps {
  name: string;
  count: number;
}

export const Welcome: FC<WelcomeProps> = ({ name, count }) => (
  <div class="p-6">
    <h1>Welcome, {name}!</h1>
    <p>You have {count} items.</p>
  </div>
);
```

### Rendering in Routes

```typescript
app.get('/dashboard', async (c) => {
  const name = 'Alice';
  const count = 42;

  return c.html(<Welcome name={name} count={count} />);
});
```

### Layout with Children

```typescript
interface LayoutProps {
  title: string;
  children: any;
}

export const Layout: FC<LayoutProps> = ({ title, children }) => (
  <html>
    <head>
      <title>{title}</title>
    </head>
    <body>
      <nav>Navigation</nav>
      <main>{children}</main>
      <footer>Footer</footer>
    </body>
  </html>
);
```

### Conditional Rendering

```typescript
interface ItemListProps {
  items: Item[];
  isEmpty?: boolean;
}

export const ItemList: FC<ItemListProps> = ({ items, isEmpty }) => (
  <div>
    {isEmpty ? (
      <p>No items found</p>
    ) : (
      <ul>
        {items.map((item) => (
          <li key={item.id}>{item.name}</li>
        ))}
      </ul>
    )}
  </div>
);
```

## 5. Error Handling

### Database Errors

```typescript
import { NotFoundError, ValidationError, DatabaseError } from './db/errors';

try {
  const item = await service.getById(999);
  if (!item) {
    throw new NotFoundError('Item not found');
  }
} catch (error) {
  if (error instanceof NotFoundError) {
    return c.json({ error: error.message }, 404);
  } else if (error instanceof ValidationError) {
    return c.json({ error: error.message }, 400);
  } else if (error instanceof DatabaseError) {
    return c.json({ error: 'Database error' }, 500);
  }
}
```

### Route Error Handling

```typescript
app.post('/items', async (c) => {
  try {
    const formData = await c.req.formData();
    const item = await service.create({
      name: String(formData.get('name')),
      description: String(formData.get('description')),
      status: 'active',
      organization_id: 1,
    });

    return c.redirect(`/items/${item.id}`);
  } catch (error) {
    console.error('Error creating item:', error);
    return c.json(
      { error: 'Failed to create item' },
      500
    );
  }
});
```

## 6. Middleware Examples

### Custom Logging

```typescript
app.use('*', async (c, next) => {
  const start = Date.now();
  await next();
  const duration = Date.now() - start;

  console.log(
    `${c.req.method} ${c.req.path} ${duration}ms`
  );
});
```

### Request Validation

```typescript
app.use('/api/*', async (c, next) => {
  const contentType = c.req.header('content-type');

  if (!contentType?.includes('application/json')) {
    return c.json(
      { error: 'Content-Type must be application/json' },
      400
    );
  }

  await next();
});
```

### Rate Limiting

```typescript
const requestCounts = new Map<string, number>();

app.use('*', async (c, next) => {
  const ip = c.req.header('x-forwarded-for') || 'unknown';
  const count = (requestCounts.get(ip) || 0) + 1;

  if (count > 100) {
    return c.json({ error: 'Rate limit exceeded' }, 429);
  }

  requestCounts.set(ip, count);
  await next();
});
```

## 7. Form Handling

### GET Form (Display)

```typescript
app.get('/items/new', (c) => {
  return c.html(
    <form method="post" action="/items">
      <input
        type="text"
        name="name"
        placeholder="Item name"
        required
      />
      <textarea
        name="description"
        placeholder="Description"
      />
      <select name="status">
        <option value="active">Active</option>
        <option value="archived">Archived</option>
      </select>
      <button type="submit">Create</button>
    </form>
  );
});
```

### POST Form (Process)

```typescript
app.post('/items', async (c) => {
  const formData = await c.req.formData();

  const name = String(formData.get('name'));
  const description = String(formData.get('description'));
  const status = String(formData.get('status')) as 'active' | 'archived';

  // Validate
  if (!name.trim()) {
    return c.json({ error: 'Name is required' }, 400);
  }

  // Create
  const item = await service.create({
    name: name.trim(),
    description,
    status,
    organization_id: 1,
  });

  // Redirect to detail page
  return c.redirect(`/items/${item.id}`);
});
```

## 8. JSON API Examples

### GET JSON

```typescript
app.get('/api/items', async (c) => {
  const orgContext = c.get('orgContext');
  const items = await service.listByOrg(orgContext.organization.id);

  return c.json({
    success: true,
    data: items,
    count: items.length,
  });
});
```

### POST JSON

```typescript
app.post('/api/items', async (c) => {
  const body = await c.req.json();

  const item = await service.create({
    name: body.name,
    description: body.description,
    status: body.status || 'active',
    organization_id: body.organization_id,
  });

  return c.json(
    {
      success: true,
      data: item,
    },
    201
  );
});
```

### PATCH JSON

```typescript
app.patch('/api/items/:id', async (c) => {
  const id = parseInt(c.req.param('id'));
  const body = await c.req.json();

  const updated = await service.update(id, {
    name: body.name,
    description: body.description,
    status: body.status,
  });

  return c.json({
    success: true,
    data: updated,
  });
});
```

### DELETE JSON

```typescript
app.delete('/api/items/:id', async (c) => {
  const id = parseInt(c.req.param('id'));

  await service.delete(id);

  return c.json({ success: true });
});
```

## 9. Client-Side with Alpine.js

### Interactive Form

```typescript
export const ItemForm = () => (
  <form
    x-data="{
      name: '',
      description: '',
      status: 'active',
      submitting: false,
      errors: [],
      async submit() {
        this.submitting = true;
        try {
          const resp = await fetch('/api/items', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              name: this.name,
              description: this.description,
              status: this.status,
            }),
          });
          if (resp.ok) {
            window.location.href = '/items';
          }
        } catch (e) {
          this.errors = [String(e)];
        }
        this.submitting = false;
      },
    }"
    @submit.prevent="submit()"
  >
    <input
      type="text"
      x-model="name"
      placeholder="Item name"
      required
    />
    <textarea
      x-model="description"
      placeholder="Description"
    />
    <select x-model="status">
      <option value="active">Active</option>
      <option value="archived">Archived</option>
    </select>

    <div x-show="errors.length > 0">
      {errors.map((err) => (
        <p class="error">{err}</p>
      ))}
    </div>

    <button type="submit" x-bind:disabled="submitting">
      Create
    </button>
  </form>
);
```

## 10. Environment Variables

### In Code

```typescript
const port = parseInt(process.env.APP_PORT || '5173');
const dbUrl = process.env.TURSO_CONNECTION_URL || 'file:./app.db';
const isProduction = process.env.NODE_ENV === 'production';
```

### Configuration Pattern

```typescript
export interface AppConfig {
  port: number;
  dbUrl: string;
  cognitoSettings: CognitoSettings;
  isProduction: boolean;
}

export function loadConfig(): AppConfig {
  return {
    port: parseInt(process.env.APP_PORT || '5173'),
    dbUrl: process.env.TURSO_CONNECTION_URL || 'file:./app.db',
    cognitoSettings: getCognitoSettings(),
    isProduction: process.env.NODE_ENV === 'production',
  };
}

// In index.ts
const config = loadConfig();
const repo = new Repository(config.dbUrl);
```

## 11. Testing Examples

### Unit Test

```typescript
import { describe, it, expect, beforeEach } from 'vitest';
import { Repository } from './db/repository';
import { ItemService } from './domain/services/item-service';

describe('ItemService', () => {
  let repo: Repository;
  let service: ItemService;

  beforeEach(async () => {
    repo = new Repository('file::memory:');
    await repo.initialize();
    service = new ItemService(repo);
  });

  it('should create an item', async () => {
    const item = await service.create({
      name: 'Test',
      description: 'Test item',
      status: 'active',
      organization_id: 1,
    });

    expect(item.id).toBeGreaterThan(0);
    expect(item.name).toBe('Test');
  });

  it('should validate item name', async () => {
    await expect(
      service.create({
        name: '',
        description: 'Test',
        status: 'active',
        organization_id: 1,
      })
    ).rejects.toThrow('Item name is required');
  });
});
```

### Route Test

```typescript
import { describe, it, expect } from 'vitest';
import { Hono } from 'hono';

describe('Item Routes', () => {
  it('should list items', async () => {
    const app = new Hono();

    // Register routes...

    const response = await app.request('/api/items');
    expect(response.status).toBe(200);

    const data = await response.json();
    expect(Array.isArray(data.data)).toBe(true);
  });
});
```

---

These examples cover common patterns. Combine them to build complex applications!
