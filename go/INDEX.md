# Go CRUD Creator - Project Index

## Quick Navigation

### Getting Started
1. Start here: [QUICK_START.md](QUICK_START.md) - 5-minute setup
2. Full docs: [README.md](README.md) - Complete documentation
3. Details: [IMPLEMENTATION.md](IMPLEMENTATION.md) - Technical details
4. Status: [CHECKLIST.md](CHECKLIST.md) - Implementation status

### Entry Point
- [cmd/server/main.go](cmd/server/main.go) - Application startup

### Database Layer
| File | Purpose |
|------|---------|
| [internal/db/traits.go](internal/db/traits.go) | SimpleGraph interface definitions |
| [internal/db/connection.go](internal/db/connection.go) | Database connection handling |
| [internal/db/repository.go](internal/db/repository.go) | SQLite repository (280+ lines) |
| [internal/db/errors.go](internal/db/errors.go) | Custom error types |

### Authentication
| File | Purpose |
|------|---------|
| [internal/auth/cognito.go](internal/auth/cognito.go) | Cognito OAuth2 integration |
| [internal/auth/jwks.go](internal/auth/jwks.go) | JWKS caching & JWT validation |
| [internal/auth/claims.go](internal/auth/claims.go) | JWT claims struct |
| [internal/auth/middleware.go](internal/auth/middleware.go) | Chi middleware for auth |
| [internal/auth/org_context.go](internal/auth/org_context.go) | Organization context helpers |

### Domain Layer

#### Entities
| File | Purpose |
|------|---------|
| [internal/domain/entities/item.go](internal/domain/entities/item.go) | Item entity (CRUD example) |
| [internal/domain/entities/organization.go](internal/domain/entities/organization.go) | Organization entity |

#### Services
| File | Purpose |
|------|---------|
| [internal/domain/services/item_service.go](internal/domain/services/item_service.go) | Item CRUD operations |
| [internal/domain/services/organization_service.go](internal/domain/services/organization_service.go) | Organization operations |

### Routes (HTTP Handlers)
| File | Endpoints |
|------|-----------|
| [internal/routes/health.go](internal/routes/health.go) | `GET /health` |
| [internal/routes/auth.go](internal/routes/auth.go) | `/auth/*` (login, callback, logout) |
| [internal/routes/landing.go](internal/routes/landing.go) | `GET /` |
| [internal/routes/item_list.go](internal/routes/item_list.go) | `GET /items`, `POST /items` |
| [internal/routes/item_get.go](internal/routes/item_get.go) | `GET /items/{id}` |
| [internal/routes/item_create.go](internal/routes/item_create.go) | `GET /items/new`, `POST /items` |
| [internal/routes/item_update.go](internal/routes/item_update.go) | `GET /items/{id}/edit`, `PUT /items/{id}` |
| [internal/routes/item_delete.go](internal/routes/item_delete.go) | `DELETE /items/{id}` |

### Server Setup
| File | Purpose |
|------|---------|
| [internal/server/server.go](internal/server/server.go) | Chi router configuration |
| [internal/server/state.go](internal/server/state.go) | AppState struct & context |
| [internal/server/environment.go](internal/server/environment.go) | Environment type |

### Templates

#### Layouts
| File | Purpose |
|------|---------|
| [templates/layout/head.templ](templates/layout/head.templ) | HTML head section |
| [templates/layout/dashboard.templ](templates/layout/dashboard.templ) | Dashboard page shell |

#### Pages
| File | Purpose |
|------|---------|
| [templates/pages/landing.templ](templates/pages/landing.templ) | Landing page |
| [templates/pages/item_list.templ](templates/pages/item_list.templ) | Item list page |
| [templates/pages/item_detail.templ](templates/pages/item_detail.templ) | Item detail page |
| [templates/pages/item_form.templ](templates/pages/item_form.templ) | Item create/edit form |

#### Components
| File | Purpose |
|------|---------|
| [templates/components/nav_menu.templ](templates/components/nav_menu.templ) | Sidebar navigation |
| [templates/components/item_card.templ](templates/components/item_card.templ) | Item grid card |
| [templates/components/item_form_fields.templ](templates/components/item_form_fields.templ) | Form fields |

### Configuration & Build

| File | Purpose |
|------|---------|
| [go.mod](go.mod) | Go module with dependencies |
| [.env.example](.env.example) | Environment variables template |
| [.gitignore](.gitignore) | Git exclusions |
| [air.toml](air.toml) | Hot-reload configuration |
| [air.toml](air.toml) | Hot-reload configuration |

## Architecture Overview

```
Request Flow:
  Chi Router
  ↓
  Middleware (auth, logging, recovery)
  ↓
  Route Handler
  ↓
  Service (business logic)
  ↓
  Repository (database)
  ↓
  SQLite Database
```

## Data Flow

```
HTTP Request
  ↓
Route Handler (gets AppState from context)
  ↓
Service Method (calls repository)
  ↓
Repository (executes SQL, returns JSON)
  ↓
Entity Unmarshaling (JSON → struct)
  ↓
Template Rendering (struct → HTML)
  ↓
HTTP Response
```

## Authentication Flow

```
1. GET /auth/login
   ↓
2. Redirect to Cognito OAuth URL
   ↓
3. User authenticates with Cognito
   ↓
4. Redirect to /auth/callback?code=...&state=...
   ↓
5. Exchange code for tokens (Cognito API)
   ↓
6. Store access_token in secure cookie
   ↓
7. Redirect to /items
   ↓
8. Auth middleware validates JWT from cookie
   ↓
9. Extract UserClaims and OrgContext
   ↓
10. Request processed with authorization
```

## Common Tasks

### Add New Entity Type
1. Create entity: `internal/domain/entities/myentity.go`
2. Create service: `internal/domain/services/myentity_service.go`
3. Create routes: `internal/routes/myentity_*.go`
4. Create templates: `templates/pages/myentity_*.templ`
5. Register routes: `internal/server/server.go`

### Modify Database Schema
1. Edit schema: `internal/db/repository.go` (InitSchema method)
2. Update entity: `internal/domain/entities/`
3. Restart server (schema auto-creates)

### Update UI/Templates
1. Edit Templ files: `templates/`
2. Components auto-regenerate
3. Browser hot-reloads

### Deploy to Lambda
1. Run: `CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server`
2. Upload: `bootstrap` binary
3. Configure: environment variables
4. Test: function URL endpoint

## Key Concepts

### SimpleGraph
Graph database abstraction that stores:
- Nodes: Entities (items, organizations)
- Edges: Relationships between entities
- Both stored as JSON in SQLite

### Context-Based DI
All dependencies passed through `context.Context`:
- AppState (repository, settings)
- UserClaims (JWT data)
- OrgContext (organization scope)

### Templ Components
Type-safe HTML generation:
- Components: Reusable UI pieces
- Pages: Full page templates
- Layouts: Page shells
- Zero runtime overhead

### Services
Business logic layer:
- CRUD operations
- Data validation
- Domain rules
- Repository integration

## File Sizes & Complexity

| File | Type | Size | Complexity |
|------|------|------|-----------|
| repository.go | Core | 280+ lines | High |
| item_service.go | Service | 120+ lines | Medium |
| server.go | Router | 50+ lines | Low |
| cognito.go | Auth | 100+ lines | Medium |
| jwks.go | Auth | 150+ lines | High |

## Testing Suggestions

### Unit Tests
- Service methods (item_service_test.go)
- Repository operations (repository_test.go)
- Entity helpers (claims_test.go)

### Integration Tests
- Auth flow with mocked Cognito
- Database CRUD operations
- Route handlers

### E2E Tests
- Full login flow
- Item CRUD flow
- Error handling paths

## Performance Tips

1. JWKS cached for 1 hour (minimize API calls)
2. SQLite indexes on kind & edges
3. Templ compiles to efficient HTML
4. Context injection (no global state)
5. Chi middleware stack optimized

## Security Checklist

- [x] JWT validation
- [x] JWKS verification
- [x] State parameter for CSRF
- [x] HttpOnly cookies
- [x] Organization-scoped queries
- [x] Error message sanitization
- [x] Input validation (forms)
- [x] No SQL injection (parameterized queries)

## Monitoring Points

- [x] Slog logging (debug/info levels)
- [x] Error tracking
- [x] Auth failures
- [x] Database errors
- [x] Handler panics (recoverer middleware)

---

**Last Updated**: 2026-03-28
**Status**: Production Ready
**Files**: 41
**Packages**: 8
