# CRUD Creator - Rust AXUM Starter Kit - File Index

Complete starter kit for building CRUD applications with AXUM, dotenvy, and a graph database layer.

## Quick Navigation

Start here based on your need:

- **Getting Started?** → Read `QUICKSTART.md` (5 minutes)
- **Understanding Architecture?** → Read `README.md` (comprehensive)
- **Checking Deliverables?** → See `DELIVERY_REPORT.txt`
- **File Checklist?** → See `MANIFEST.txt`
- **Implementation Details?** → See `SUMMARY.txt`

## Root Configuration Files

| File | Purpose |
|------|---------|
| `Cargo.toml` | Workspace manifest with all dependencies |
| `bacon.toml` | Development task runner (check, run, css, js) |
| `.env.example` | Configuration template - copy to `.env` to start |
| `README.md` | Full architecture and development guide |
| `QUICKSTART.md` | 5-minute setup and testing guide |
| `SUMMARY.txt` | Implementation summary and architecture |
| `MANIFEST.txt` | Complete file checklist |
| `DELIVERY_REPORT.txt` | Detailed delivery verification |

## Package Structure

### 1. Database Package (`packages/db/`)

SQLite graph database abstraction with JSONB support.

| File | Purpose |
|------|---------|
| `Cargo.toml` | Package manifest |
| `src/lib.rs` | Module exports |
| `src/errors.rs` | Error types |
| `src/repository.rs` | Repository (SimpleGraph implementation) |
| `src/traits/mod.rs` | Trait exports |
| `src/traits/node.rs` | Node and CreateNode traits |
| `src/traits/edge.rs` | Edge<S,T> trait for relationships |
| `src/traits/simple_graph.rs` | Core CRUD and graph operations |

**Key Types**: `Node`, `CreateNode`, `Edge<S,T>`, `SimpleGraph`, `Repository`

### 2. Domain Package (`packages/domain/`)

Business entities and services with CRUD operations.

| File | Purpose |
|------|---------|
| `Cargo.toml` | Package manifest |
| `src/lib.rs` | Module exports |
| `src/entities/mod.rs` | Entity exports |
| `src/entities/organization.rs` | Organization entity |
| `src/entities/item.rs` | Item entity with ItemStatus enum |
| `src/services/mod.rs` | Service exports |
| `src/services/item_service.rs` | ItemService (CRUD operations) |
| `src/services/organization_service.rs` | OrganizationService |

**Key Types**: `Organization`, `Item`, `ItemStatus`, `HasItem` (edge)

**Services**:
- `ItemService::list_by_org()`, `get_by_id()`, `create()`, `update()`, `delete()`
- `OrganizationService::get_by_cognito_group()`, `create_and_return()`, `list()`

### 3. Helpers Package (`packages/helpers/`)

Shared utilities and helper functions.

| File | Purpose |
|------|---------|
| `Cargo.toml` | Package manifest |
| `src/lib.rs` | Time utilities (days_in_month) |

### 4. Website Package (`packages/website/`)

AXUM web server with routes, auth, and HTML templating.

#### Core Files

| File | Purpose |
|------|---------|
| `Cargo.toml` | Package manifest with AXUM and AWS SDK deps |
| `src/main.rs` | Server entry point, startup, routing |
| `src/lib.rs` | Module exports |
| `src/state.rs` | AppState definition |
| `src/error.rs` | AppError type for HTTP responses |
| `src/environment.rs` | Environment loading, local vs deployed modes |

#### Authentication (`src/cognito/`)

AWS Cognito OAuth2 and JWT validation.

| File | Purpose |
|------|---------|
| `mod.rs` | Module exports |
| `settings.rs` | CognitoSettings from environment |
| `claims.rs` | UserClaims extractor (FromRequestParts) |
| `org_context.rs` | OrgContext extractor (loads org from DB) |
| `jwks.rs` | JwksCache for key management |
| `idp_service.rs` | CognitoIDPService for OAuth2 flow |
| `errors.rs` | CognitoError type |
| `middleware.rs` | auth_middleware (tower layer) |

#### Routes (`src/routes/`)

HTTP request handlers.

| File | Purpose |
|------|---------|
| `mod.rs` | Route registration |
| `landing.rs` | GET / (landing page) |
| `health.rs` | GET /health (health check) |
| `auth.rs` | Auth routes (login, callback, logout) |
| `item/mod.rs` | Item route registration |
| `item/list.rs` | GET /items (list items) |
| `item/get.rs` | GET /items/:id (get item) |
| `item/create.rs` | POST /items (create item) |
| `item/update.rs` | PUT /items/:id (update item) |
| `item/delete.rs` | DELETE /items/:id (delete item) |

#### HTML Templates (`src/html/`)

Maud-based server-rendered templates.

**Layouts** (`layout/`):
| File | Purpose |
|------|---------|
| `mod.rs` | Module exports |
| `dashboard.rs` | DashboardLayout (sidebar + main) |
| `head.rs` | HeadComponent (meta, CSS) |
| `script.rs` | ScriptComponent (JS includes) |

**Pages** (`pages/`):
| File | Purpose |
|------|---------|
| `mod.rs` | Module exports |
| `landing.rs` | LandingPage (welcome) |
| `dashboard.rs` | DashboardPage (user dashboard) |
| `item/mod.rs` | Item page exports |
| `item/list.rs` | ItemListPage (items table) |
| `item/detail.rs` | ItemDetailPage (single item) |
| `item/form.rs` | ItemFormPage (create/edit forms) |

**Components** (`components/`):
| File | Purpose |
|------|---------|
| `mod.rs` | Module exports |
| `nav_menu.rs` | NavMenu (navigation bar) |
| `item/mod.rs` | Item component exports |
| `item/card.rs` | ItemCard (reusable card) |
| `item/form_fields.rs` | ItemFormFields (form inputs) |

## Getting Started

### 1. First Time Setup

```bash
cd rust/
cp .env.example .env
cargo run --bin website
```

Visit `http://localhost:5173`

### 2. Understanding the Code

Start with these files in order:
1. `README.md` - Architecture overview
2. `packages/db/src/traits/simple_graph.rs` - Graph DB interface
3. `packages/domain/src/entities/item.rs` - Entity definition
4. `packages/domain/src/services/item_service.rs` - Service pattern
5. `packages/website/src/main.rs` - Server setup
6. `packages/website/src/routes/item/list.rs` - Route example

### 3. Adding a New Entity

Follow the Item pattern:
1. Create entity in `packages/domain/src/entities/your_entity.rs`
2. Create service in `packages/domain/src/services/your_entity_service.rs`
3. Create routes in `packages/website/src/routes/your_entity/`
4. Register routes in `main.rs`

See `QUICKSTART.md` for detailed example.

### 4. Running Commands

```bash
# Development
cargo run --bin website          # Run once
bacon run                         # Watch mode (requires bacon)

# Testing
cargo test --all                 # All tests
cargo test --package domain      # Single package

# Building
cargo build --release            # Release build

# Checking
cargo check                       # Fast syntax check
cargo clippy                      # Lint suggestions
```

## Documentation Map

| Document | Best For |
|----------|----------|
| `QUICKSTART.md` | Getting started in 5 minutes |
| `README.md` | Understanding architecture |
| `SUMMARY.txt` | Implementation overview |
| `MANIFEST.txt` | File checklist |
| `DELIVERY_REPORT.txt` | Verification details |
| `INDEX.md` | Navigating the project (this file) |

## Key Concepts

### Graph Database Layer

- Nodes: `(id, kind, body JSONB)` - entities stored as JSON
- Edges: `(kind, source_id, target_id, properties)` - relationships
- Traits: `Node`, `CreateNode`, `Edge<S,T>`, `SimpleGraph`
- Implementation: `Repository` with libsql/SQLite

### Domain-Driven Design

- Entities define data structure
- Services define operations
- Services parameterized on `SimpleGraph` trait
- No database details leak into domain layer

### AXUM Web Framework

- `Router` with route registration
- `AppState` carries request dependencies
- Extractors (`UserClaims`, `OrgContext`) auto-validate from headers
- Tower middleware for auth, tracing, normalization
- Error types (`AppError`, `CognitoError`) implement `IntoResponse`

### Authentication

- OAuth2 with AWS Cognito
- JWT tokens validated via JWKS
- User claims extracted from token
- Organization loaded from DB based on user's cognito_groups
- All operations scoped to user's organization

## Architecture Diagram

```
Request
   ↓
[Tower Middleware - auth, tracing, normalization]
   ↓
AXUM Router
   ├─ GET / → landing_page()
   ├─ GET /health → health_check()
   ├─ /auth/* → auth routes
   └─ /items/* → item routes
        ↓
[Extract State, UserClaims, OrgContext]
   ↓
Route Handlers
   ├─ Extract AppState
   ├─ Call domain services (ItemService)
   ├─ Return Maud HTML
   └─ IntoResponse
        ↓
HTTP Response
```

## Dependencies at a Glance

- **async runtime**: tokio
- **web framework**: axum
- **middleware**: tower, tower-http
- **database**: libsql (SQLite)
- **templates**: maud
- **config**: dotenvy
- **auth**: jsonwebtoken, aws-sdk-cognitoidentityprovider
- **serialization**: serde, serde_json
- **logging**: tracing, tracing-subscriber

## Support

- **Questions about setup?** → `QUICKSTART.md`
- **Questions about architecture?** → `README.md`
- **Need to verify deliverables?** → `DELIVERY_REPORT.txt`
- **Looking for a specific file?** → `MANIFEST.txt`
- **Understanding the design?** → `SUMMARY.txt`

## Quick Reference

### Common Commands

```bash
cargo run --bin website              # Start server
cargo check                          # Fast syntax check
cargo test --all                     # Run tests
cargo build --release                # Release build
bacon run                            # Watch mode
```

### File Locations

```bash
# Source code
packages/db/src/               # Database layer
packages/domain/src/           # Business logic
packages/website/src/          # Web server

# Configuration
.env.example                   # Settings template
Cargo.toml                     # Dependencies
bacon.toml                     # Development tasks

# Documentation
README.md                      # Full guide
QUICKSTART.md                  # Getting started
```

### Key Patterns

- **Add Entity**: `packages/domain/src/entities/` + service
- **Add Route**: `packages/website/src/routes/` + template
- **Add Service**: `packages/domain/src/services/` + trait impl
- **Custom Error**: Implement `IntoResponse` in `src/error.rs`

---

**Location**: `/sessions/hopeful-ecstatic-franklin/mnt/crud-creator/rust/`
**Status**: Complete and ready for development
**Framework**: AXUM (not Actix)
**Config**: dotenvy (not dotenv)
**Database**: SQLite with graph layer
