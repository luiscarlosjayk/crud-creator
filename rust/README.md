# CRUD Creator - Rust AXUM Starter Kit

A complete, production-ready CRUD application starter kit built with:
- **AXUM** web framework (replacing Actix-web)
- **dotenvy** for environment configuration
- **Maud** for HTML templating
- **libsql** for SQLite database
- **AWS Cognito** for authentication
- **Graph database layer** for flexible data modeling

## Project Structure

```
rust/
├── Cargo.toml                 # Workspace root configuration
├── bacon.toml                 # Development commands
├── .env.example               # Environment variables template
└── packages/
    ├── db/                    # Database layer
    │   └── src/
    │       ├── lib.rs
    │       ├── errors.rs
    │       ├── repository.rs  # SimpleGraph implementation
    │       └── traits/
    │           ├── mod.rs
    │           ├── node.rs    # Node trait
    │           ├── edge.rs    # Edge trait
    │           └── simple_graph.rs  # Core graph interface
    │
    ├── domain/                # Business logic & entities
    │   └── src/
    │       ├── lib.rs
    │       ├── entities/
    │       │   ├── mod.rs
    │       │   ├── organization.rs
    │       │   └── item.rs
    │       └── services/
    │           ├── mod.rs
    │           ├── item_service.rs
    │           └── organization_service.rs
    │
    ├── helpers/               # Shared utilities
    │   └── src/
    │       └── lib.rs         # time helpers
    │
    └── website/               # AXUM web server
        └── src/
            ├── main.rs                 # Server entry point
            ├── lib.rs
            ├── state.rs                # AppState
            ├── environment.rs          # Configuration
            ├── error.rs                # Error handling
            ├── cognito/                # Authentication
            │   ├── mod.rs
            │   ├── settings.rs
            │   ├── claims.rs
            │   ├── org_context.rs
            │   ├── jwks.rs
            │   ├── idp_service.rs
            │   ├── errors.rs
            │   └── middleware.rs
            ├── routes/                 # API endpoints
            │   ├── mod.rs
            │   ├── landing.rs
            │   ├── health.rs
            │   ├── auth.rs
            │   └── item/
            │       ├── mod.rs
            │       ├── list.rs
            │       ├── get.rs
            │       ├── create.rs
            │       ├── update.rs
            │       └── delete.rs
            └── html/                   # Templates & components
                ├── mod.rs
                ├── layout/
                │   ├── mod.rs
                │   ├── dashboard.rs
                │   ├── head.rs
                │   └── script.rs
                ├── pages/
                │   ├── mod.rs
                │   ├── landing.rs
                │   ├── dashboard.rs
                │   └── item/
                │       ├── mod.rs
                │       ├── list.rs
                │       ├── detail.rs
                │       └── form.rs
                └── components/
                    ├── mod.rs
                    ├── nav_menu.rs
                    └── item/
                        ├── mod.rs
                        ├── card.rs
                        └── form_fields.rs
```

## Architecture

### Graph Database Layer (db package)

The `Repository` implements a simple graph database on top of SQLite using libsql:

- **Nodes Table**: Stores all entities as `(id, kind, body JSONB)`
- **Edges Table**: Stores relationships as `(kind, source_id, target_id, properties JSONB)`

All domain entities implement the `Node` and `CreateNode` traits:
```rust
pub trait Node {
    const KIND: &'static str;
    fn id(&self) -> u64;
    fn body(&self) -> Value;
}
```

Relationships are typed via the `Edge<S, T>` trait:
```rust
pub trait Edge<S: Node, T: Node> {
    const KIND: &'static str;
    fn source_id(&self) -> u64;
    fn target_id(&self) -> u64;
}
```

### Domain Layer (domain package)

Provides:
- **Entities**: `Organization`, `Item` with enums like `ItemStatus`
- **Services**: `ItemService`, `OrganizationService` with CRUD operations
- All services take `&Repository` (implements `SimpleGraph`) as a dependency

### Website (AXUM Web Server)

Built with AXUM web framework, featuring:
- **State Management**: `AppState` holds repository, Cognito settings, JWKS cache, S3 client
- **Authentication**: AWS Cognito integration with JWT token validation
- **Extractors**: `UserClaims` and `OrgContext` auto-extract and validate from requests
- **Routes**: REST API with proper authorization checks
- **Templates**: Maud-based HTML components for server-rendered pages
- **Middleware**: Tower-based middleware for auth, tracing, path normalization

## Key Dependencies

**Root Workspace** (defined in `Cargo.toml`):
- `tokio` - Async runtime
- `axum` - Web framework
- `tower` / `tower-http` - HTTP utilities and middleware
- `libsql` - SQLite driver
- `maud` - HTML templating
- `dotenvy` - Environment loading
- `aws-sdk-*` - AWS service SDKs
- `jsonwebtoken` - JWT validation
- `reqwest` - HTTP client

## Development Commands

All commands run from the `rust/` directory:

```bash
# Check for compile errors (default bacon command)
bacon check

# Watch mode - auto-recompile and check
bacon run          # Starts the website server

# Run website server directly
cargo run --bin website

# Run tests
cargo test

# Run a single test
cargo test <test_name>

# Build CSS (requires yarn/tailwindcss setup)
bacon css

# Build JS/TypeScript (requires yarn/tsdown setup)
bacon js
```

## Environment Configuration

Copy `.env.example` to `.env` and configure:

```bash
cp .env.example .env
```

Required variables:
- `APP_ENV`: `local` or `deployed`
- `APP_PORT`: Server port (default: 5173)
- `DATABASE_PATH`: Path to SQLite database (default: app.db)
- `COGNITO_USER_POOL_ID`: AWS Cognito User Pool ID
- `COGNITO_CLIENT_ID`: Cognito App Client ID
- `COGNITO_DOMAIN`: Cognito domain
- `COGNITO_REDIRECT_URI`: OAuth callback URL
- `COGNITO_LOGOUT_URI`: Logout redirect URL
- `COGNITO_REGION`: AWS region (default: us-east-1)
- `MEDIA_BUCKET_NAME`: S3 bucket for media (optional)

## Running the Application

### Local Development

```bash
# 1. Load environment
cp .env.example .env
# Edit .env with your Cognito credentials

# 2. Run the server
cargo run --bin website

# Or with watch mode (requires bacon)
bacon run

# 3. Visit http://localhost:5173
```

### Deployment

The application runs on port 5173 by default. In production with AWS Lambda:
- Use the [AWS Lambda Web Adapter](https://github.com/awslabs/aws-lambda-web-adapter) layer
- The adapter proxies HTTP requests to the AXUM server
- Deploy via CDK (separate infrastructure code)

## Authentication Flow

1. User clicks "Login" → redirected to Cognito
2. User authenticates → redirected to `/auth/callback`
3. Application exchanges code for ID token
4. Token stored (typically in secure cookie)
5. Subsequent requests include `Authorization: Bearer <token>` header
6. `UserClaims` extractor validates token against JWKS
7. `OrgContext` extractor loads organization from database based on cognito_groups

## Adding New Entities

To add a new CRUD entity (e.g., `Product`):

### 1. Define in domain package

Create `packages/domain/src/entities/product.rs`:
```rust
use db::traits::{CreateNode, Node};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub type ProductId = u64;

#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
pub struct Product {
    pub id: ProductId,
    pub name: String,
    pub organization_id: u64,
    // ... other fields
}

impl Node for Product {
    const KIND: &'static str = "product";
    fn id(&self) -> u64 { self.id }
    fn body(&self) -> Value { serde_json::to_value(self).unwrap() }
}

#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
pub struct CreateProduct {
    pub name: String,
    pub organization_id: u64,
    // ...
}

impl CreateNode for CreateProduct {
    const KIND: &'static str = "product";
    fn body(&self) -> Value { serde_json::to_value(self).unwrap() }
}
```

### 2. Create service

Create `packages/domain/src/services/product_service.rs`:
```rust
use db::traits::SimpleGraph;
use db::Result;

pub struct ProductService;

impl ProductService {
    pub async fn list_by_org(repo: &impl SimpleGraph, org_id: u64) -> Result<Vec<Product>> {
        let where_clause = format!(r#"json_extract(body, '$.organization_id') = {}"#, org_id);
        repo.query_nodes::<Product>(&where_clause).await
    }
    // ... other CRUD methods
}
```

### 3. Create routes

Create `packages/website/src/routes/product/mod.rs` with similar structure to `item/`.

### 4. Update exports

- Add to `packages/domain/src/entities/mod.rs`
- Add to `packages/domain/src/services/mod.rs`
- Merge product routes in `main.rs`

## Notable Features

- **Zero-copy JSON storage**: Uses SQLite JSONB to store rich entities
- **Graph queries**: Traverse relationships with `get_targets()`, `get_sources()`
- **Organization isolation**: All queries scoped to authenticated user's organization
- **Composable middleware**: Tower-based auth, tracing, error handling
- **Strong typing**: Entity kinds are `&'static str` constants, preventing typos
- **Async throughout**: tokio-based async/await
- **HTML templating**: Maud provides compile-time HTML safety

## Testing

```bash
# Run all tests
cargo test --all

# Run tests for a specific package
cargo test --package domain

# Run with output
cargo test -- --nocapture
```

## Build for Production

```bash
# Optimized release build
cargo build --release

# Binary location: target/release/website
```

## Common Issues

### JWKS Cache Fails in Local Mode
The JWKS cache will try to fetch JWT keys from Cognito on startup. In local development without valid credentials, this is logged as debug output but doesn't fail.

### Database Lock
SQLite can have locking issues with concurrent writes. In local dev, this is typically not a problem. For production, consider Turso (remote SQLite).

### Port Already in Use
Change `APP_PORT` in `.env` or use:
```bash
APP_PORT=5174 cargo run --bin website
```

## License

MIT
