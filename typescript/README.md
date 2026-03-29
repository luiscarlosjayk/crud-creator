# CRUD Creator - TypeScript Edition

A complete, production-ready starter kit for building web applications with:

- **Hono** - Ultra-fast web framework with built-in support for Lambda
- **Hono JSX** - Server-side rendering with JSX (no client framework required)
- **@libsql/client** - Turso SQLite client (works with local files or cloud)
- **jose** - JWT/JWKS validation for secure authentication
- **AWS Cognito** - Authentication and authorization
- **TailwindCSS** - Utility-first CSS framework
- **TypeScript** - Full type safety

## Quick Start

### Setup

```bash
npm run setup
```

This installs dependencies, builds CSS, and bundles JavaScript.

### Development

```bash
# Start the dev server (auto-reload via tsx watch)
npm run dev
```

The server will start on http://localhost:5173

### Production Build

```bash
# Compile TypeScript
npm run build

# Start the compiled application
npm start
```

## Environment Setup

Copy `.env.example` to `.env` and configure:

```bash
cp .env.example .env
```

Required variables:

- `TURSO_CONNECTION_URL` - Turso database URL (or local SQLite path)
- `TURSO_AUTH_TOKEN` - Turso auth token (if using cloud)
- `COGNITO_USER_POOL_ID` - Your Cognito User Pool ID
- `COGNITO_CLIENT_ID` - OAuth client ID
- `COGNITO_CLIENT_SECRET` - OAuth client secret
- `COGNITO_DOMAIN` - Cognito authentication domain
- `COGNITO_REDIRECT_URI` - Where Cognito redirects after login

## Architecture

### Database Layer (`src/db/`)

The `Repository` class implements a graph database pattern on top of SQLite:

- **Nodes** - Entities (Items, Organizations)
- **Edges** - Relationships between entities
- **Traits** - `Node`, `CreateNode`, `Edge` implementations required

See `src/domain/entities/` for examples.

### Domain Layer (`src/domain/`)

Services (ItemService, OrganizationService) encapsulate business logic:

```typescript
const itemService = new ItemService(repo);
const item = await itemService.create({ name: 'Widget', ... });
```

### Routes & Views (`src/routes/`, `src/views/`)

Routes handle HTTP requests and return HTML via JSX:

```typescript
router.get('/items', async (c) => {
  const items = await itemService.listByOrg(orgId);
  return c.html(<List items={items} />);
});
```

### Authentication (`src/auth/`)

JWT validation against Cognito's JWKS endpoint. Middleware extracts claims and organization from tokens.

```typescript
const claims = c.get('userClaims');
const orgContext = c.get('orgContext');
```

## File Structure

```
src/
├── index.ts              # Main entry point
├── db/
│   ├── types.ts         # SimpleGraph interfaces
│   ├── repository.ts    # SQLite implementation
│   └── errors.ts        # Custom errors
├── domain/
│   ├── entities/        # Data models (Item, Organization)
│   └── services/        # Business logic (ItemService, OrganizationService)
├── auth/
│   ├── cognito.ts       # Cognito OAuth + IDP
│   ├── middleware.ts    # JWT validation middleware
│   ├── claims.ts        # JWT payload types
│   ├── jwks.ts          # JWKS fetching & caching
│   └── org-context.ts   # User + Organization context
├── routes/
│   ├── auth.ts          # Login/logout/callback
│   ├── health.ts        # Health check
│   └── item/
│       └── index.ts     # Item CRUD routes
└── views/
    ├── layout/
    │   ├── Dashboard.tsx # Main layout
    │   └── Head.tsx      # HTML head
    ├── pages/
    │   ├── Landing.tsx   # Home page
    │   └── item/
    │       ├── List.tsx      # Items list
    │       ├── Detail.tsx     # Item detail
    │       └── Form.tsx       # Create/edit form
    └── components/
        ├── NavMenu.tsx       # Sidebar navigation
        └── item/
            ├── Card.tsx          # Item card component
            └── FormFields.tsx     # Form fields component
```

## Features

### Graph Database

The `SimpleGraph` interface provides:

- `insertNode(kind, body)` - Create a node
- `getNodeById<T>(id)` - Fetch by ID
- `listNodes<T>(kind)` - List all nodes of a kind
- `insertEdge(kind, sourceId, targetId)` - Create a relationship
- `getTargets<T>(sourceId, edgeKind, nodeKind)` - Traverse edges

### Server-Side JSX

Hono's JSX support renders directly to HTML on the server:

```typescript
export const ItemCard: FC<{ item: Item }> = ({ item }) => (
  <div class="...">
    <h3>{item.name}</h3>
    <p>{item.description}</p>
  </div>
);
```

### Type-Safe Routes

All route handlers are fully typed:

```typescript
const router = new Hono<{ Variables: { userClaims: UserClaims } }>();
```

### JWT Validation

Middleware validates tokens against Cognito's JWKS:

```typescript
const claims = await verifyAccessToken(token, cognitoSettings);
```

## Deployment

### AWS Lambda

The app uses `hono/aws-lambda` adapter. Deploy with:

```bash
npm run build
# Then use CDK, SAM, or serverless framework to deploy dist/
```

Lambda cold starts are minimized by:

- Bundling dependencies upfront
- Lazy-loading Cognito clients
- Caching JWKS after first fetch

### Environment Variables

Set these on your Lambda function:

- All `TURSO_*` and `COGNITO_*` variables (see `.env.example`)
- Optionally fetch secrets from AWS Secrets Manager

## Scripts

| Command | Purpose |
|---------|---------|
| `npm run dev` | Start dev server with hot-reload |
| `npm run build` | Compile TypeScript to `dist/` |
| `npm start` | Run compiled application |
| `npm run css` | Build TailwindCSS |
| `npm run js` | Bundle JavaScript (TypeScript IIFE) |
| `npm run check` | Type-check without emitting |
| `npm run test` | Run tests (vitest) |
| `npm run setup` | Install deps, build CSS, bundle JS |

## Testing

Unit tests use Vitest:

```typescript
import { describe, it, expect } from 'vitest';
import { ItemService } from './domain/services/item-service';

describe('ItemService', () => {
  it('should create an item', async () => {
    const service = new ItemService(repo);
    const item = await service.create({ ... });
    expect(item.name).toBe('Widget');
  });
});
```

## Best Practices

1. **Always use the Repository** - Don't write raw SQL
2. **Type your domain models** - Use strict TypeScript
3. **Validate in services** - Catch errors early
4. **Organize by feature** - Group related routes, components, services
5. **Keep JSX focused** - One component per feature
6. **Cache JWKS** - Minimize Cognito requests

## Troubleshooting

### "No access token provided"

Ensure you're passing the token in:

- `Authorization: Bearer <token>` header, or
- `access_token` cookie

### "Organization not found"

The token's `cognito:groups` claim must match an organization's `cognito_group`. Check:

1. User is in a group in Cognito
2. Organization exists in the database
3. Group names match exactly

### Build errors with JSX

Ensure `tsconfig.json` has:

```json
{
  "jsx": "react-jsx",
  "jsxImportSource": "hono/jsx"
}
```

## License

MIT
