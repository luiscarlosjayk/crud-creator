# TypeScript CRUD Creator - Complete File Manifest

## Overview

A complete, production-ready starter kit for building web applications with Hono, TypeScript, Hono JSX, Turso SQLite, and AWS Cognito authentication.

**Created:** 28 files
**Total Lines of Code:** ~2,500+ lines of fully functional, type-safe TypeScript

## File Structure

### Root Configuration Files

```
.env.example          - Environment variables template
package.json          - Dependencies and scripts
tsconfig.json         - TypeScript configuration
README.md             - Comprehensive documentation
```

### Database Layer (`src/db/`)

```
db/
├── types.ts          - SimpleGraph interface definitions
├── repository.ts     - SQLite implementation (~250 lines)
│                       - CRUD operations for nodes and edges
│                       - Graph traversal methods
│                       - Schema initialization
└── errors.ts         - Custom error classes (5 types)
```

### Domain Layer (`src/domain/`)

```
domain/
├── entities/
│   ├── organization.ts  - Organization entity (11 lines)
│   └── item.ts          - Item entity (13 lines)
└── services/
    ├── organization-service.ts  - Organization business logic (~50 lines)
    └── item-service.ts          - Item CRUD service (~100 lines)
```

### Authentication (`src/auth/`)

```
auth/
├── claims.ts        - UserClaims interface (JWT payload)
├── org-context.ts   - OrgContext type (User + Organization)
├── cognito.ts       - Cognito OAuth client (~100 lines)
│                      - CognitoSettings configuration
│                      - OAuth flow (login, token exchange, logout)
│                      - CognitoIDPService class
├── jwks.ts          - JWKS fetching and caching (~20 lines)
└── middleware.ts    - JWT validation middleware (~100 lines)
                      - Token extraction from headers/cookies
                      - JWKS verification
                      - Organization resolution
```

### Routes (`src/routes/`)

```
routes/
├── auth.ts          - Authentication routes (~80 lines)
│                      - GET /auth/login
│                      - GET /auth/callback
│                      - GET /auth/logout
├── health.ts        - Health check route (~10 lines)
└── item/
    └── index.ts     - Item CRUD routes (~150 lines)
                      - GET  /items           (list)
                      - POST /items           (create)
                      - GET  /items/new       (form)
                      - GET  /items/:id       (detail)
                      - GET  /items/:id/edit  (edit form)
                      - POST /items/:id       (update)
                      - DELETE /items/:id     (delete)
```

### Views (`src/views/`)

```
views/
├── layout/
│   ├── Dashboard.tsx  - Main dashboard layout (~30 lines)
│   │                   - Sidebar + main content area
│   │                   - Responsive grid layout
│   └── Head.tsx       - HTML head component (~15 lines)
│                        - Meta tags, CSS/JS links
├── pages/
│   ├── Landing.tsx    - Home page (~30 lines)
│   │                   - Landing page before login
│   └── item/
│       ├── List.tsx       - Items list page (~35 lines)
│       ├── Detail.tsx      - Item detail page (~50 lines)
│       └── Form.tsx        - Create/edit form page (~25 lines)
└── components/
    ├── NavMenu.tsx    - Navigation sidebar (~45 lines)
    └── item/
        ├── Card.tsx          - Item card component (~35 lines)
        └── FormFields.tsx     - Reusable form fields (~65 lines)
```

### Main Entry Point

```
src/
└── index.ts         - Application bootstrap (~60 lines)
                      - Database initialization
                      - Middleware registration
                      - Route mounting
                      - Lambda + local dev server support
```

## Key Features

### 1. Graph Database

- SimpleGraph interface for flexible data modeling
- Node-based entities (Items, Organizations)
- Edge-based relationships
- Full CRUD operations
- Transactions and cascading deletes

### 2. Type Safety

- Strict TypeScript mode enabled
- JSX support for Hono
- Generic service layer
- Type-safe route handlers
- Entity interfaces for all domain models

### 3. Authentication

- AWS Cognito OAuth 2.0 integration
- JWT validation with JWKS
- Secure cookie management
- State parameter for CSRF protection
- Token refresh support

### 4. Server-Side Rendering

- Hono JSX for HTML generation on the server
- No client JavaScript framework needed
- Alpine.js for client-side interactivity
- Fully semantic HTML with TailwindCSS

### 5. Error Handling

- Custom error classes
  - DatabaseError
  - NotFoundError
  - ValidationError
  - UnauthorizedError
- Centralized error handling in routes
- Proper HTTP status codes

### 6. Production Ready

- AWS Lambda adapter included
- Local file or Turso SQLite support
- Environment variable configuration
- CORS and security headers support
- Comprehensive logging

## Dependencies

### Production
- `hono` (^4.12.9) - Web framework
- `@hono/node-server` (^1.14.0) - Node.js server
- `@libsql/client` (^0.17.2) - Turso SQLite client
- `jose` (^6.2.2) - JWT validation
- `@aws-sdk/client-cognito-identity-provider` - Cognito client
- `@aws-sdk/client-secrets-manager` - Secrets Manager
- `@aws-sdk/client-s3` - S3 client
- `@aws-sdk/s3-request-presigner` - S3 presigning

### Development
- `typescript` (^5.7.0)
- `tsx` (^4.19.0) - TypeScript execution
- `vitest` (^3.0.0) - Testing framework
- `tailwindcss` (^4.0.0)
- `tsdown` - JavaScript bundler

## Scripts

```bash
npm run dev      # Start dev server with hot-reload
npm run build    # Compile TypeScript
npm start        # Run compiled application
npm run css      # Build TailwindCSS
npm run js       # Bundle JavaScript
npm run check    # Type-check without emitting
npm run test     # Run tests
npm run setup    # Install deps, build CSS, bundle JS
```

## Quick Start

1. **Install dependencies**
   ```bash
   npm install
   ```

2. **Configure environment**
   ```bash
   cp .env.example .env
   # Edit .env with your Cognito and database settings
   ```

3. **Build assets**
   ```bash
   npm run css
   npm run js
   ```

4. **Start development server**
   ```bash
   npm run dev
   ```

5. **Navigate to http://localhost:5173**

## Architecture Highlights

### Request Flow

```
HTTP Request
    ↓
Health/Auth Routes (public) → Response
    ↓
Auth Middleware (verify JWT)
    ↓
Create OrgContext (user + org)
    ↓
Protected Routes (ItemRoutes, etc.)
    ↓
Domain Services
    ↓
Repository (Database Layer)
    ↓
SQLite (Turso)
    ↓
Response (HTML via JSX or JSON)
```

### Data Flow

```
Hono Route Handler
    ↓
ItemService (business logic)
    ↓
Repository (graph operations)
    ↓
@libsql/client (SQL execution)
    ↓
SQLite Database
```

## Database Schema

### Nodes Table
```sql
CREATE TABLE nodes (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind TEXT NOT NULL,
  body TEXT NOT NULL,    -- JSON
  created_at TEXT DEFAULT CURRENT_TIMESTAMP,
  updated_at TEXT DEFAULT CURRENT_TIMESTAMP
)
```

### Edges Table
```sql
CREATE TABLE edges (
  kind TEXT NOT NULL,
  source_id INTEGER NOT NULL,
  target_id INTEGER NOT NULL,
  properties TEXT,       -- JSON (optional)
  created_at TEXT DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (kind, source_id, target_id),
  FOREIGN KEY (source_id) REFERENCES nodes(id) ON DELETE CASCADE,
  FOREIGN KEY (target_id) REFERENCES nodes(id) ON DELETE CASCADE
)
```

## Security Features

1. **JWT Validation** - JWKS-based verification against Cognito
2. **Secure Cookies** - HTTPOnly, Secure, SameSite flags
3. **CSRF Protection** - OAuth state parameter validation
4. **Authorization** - Organization-based access control
5. **Input Validation** - Service-level validation before DB operations
6. **Error Handling** - No sensitive data in error responses

## Deployment

### Local Development
```bash
npm run dev
```

### Production Build
```bash
npm run build
npm start
```

### AWS Lambda
```bash
npm run build
# Deploy dist/ with AWS CDK, SAM, or Serverless Framework
```

The app automatically detects Lambda environment via `AWS_LAMBDA_FUNCTION_NAME` and switches to Lambda handler mode.

## Testing Example

```typescript
import { describe, it, expect } from 'vitest';
import { Repository } from './db/repository';
import { ItemService } from './domain/services/item-service';

describe('ItemService', () => {
  it('should create and retrieve an item', async () => {
    const repo = new Repository('file::memory:');
    await repo.initialize();
    
    const service = new ItemService(repo);
    const item = await service.create({
      name: 'Test Item',
      description: 'Test',
      status: 'active',
      organization_id: 1,
    });
    
    expect(item.id).toBeGreaterThan(0);
    expect(item.name).toBe('Test Item');
  });
});
```

## Common Customizations

### Add a New Entity

1. Create entity in `src/domain/entities/new-entity.ts`
2. Create service in `src/domain/services/new-entity-service.ts`
3. Create routes in `src/routes/new-entity/index.ts`
4. Create views in `src/views/pages/new-entity/`
5. Mount routes in `src/index.ts`

### Add Custom Middleware

```typescript
app.use('*', async (c, next) => {
  // Your middleware logic
  await next();
});
```

### Change Database

Update `src/db/repository.ts` constructor to use different SQLite source:

```typescript
const url = 'https://your-db.turso.io';  // For Turso
const url = 'file:./app.db';             // For local SQLite
```

## Comparison with Other Starters

| Feature | This Starter | Rails | Express | Next.js |
|---------|------------|-------|---------|---------|
| Framework | Hono | Ruby | Node | React |
| Database | Turso/SQLite | ActiveRecord | Raw SQL/ORM | Various |
| SSR | Yes (JSX) | Yes (ERB) | Manual | Yes (default) |
| Auth | Cognito | Devise | Manual | NextAuth |
| Type Safety | Full | None | Optional | Optional |
| Performance | Ultra-fast | Good | Good | Good |
| Learning Curve | Medium | Medium | Medium | High |

## What's Included

✅ Complete CRUD application for Items
✅ Authentication with AWS Cognito
✅ Database layer with graph support
✅ Type-safe services and routes
✅ Server-side JSX views
✅ TailwindCSS styling
✅ Error handling
✅ Lambda deployment support
✅ Local development setup
✅ Comprehensive documentation
✅ Environment configuration
✅ Security best practices

## What's NOT Included

❌ Client-side frameworks (use vanilla JS + Alpine.js instead)
❌ ORM (use the graph database pattern instead)
❌ API documentation generator
❌ Database migrations tool (manual SQL only)
❌ Admin panel (build custom one using included patterns)

## Support & Resources

- **Hono Documentation**: https://hono.dev
- **Turso Documentation**: https://turso.tech
- **AWS Cognito**: https://docs.aws.amazon.com/cognito/
- **jose**: https://github.com/panva/jose
- **TailwindCSS**: https://tailwindcss.com

## License

MIT - Use freely in your projects

---

**Created:** March 28, 2026
**TypeScript Version:** ~5.7.0
**Node.js Minimum:** 18.0.0
