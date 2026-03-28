# Rust Flavor Guide

This guide covers the Rust flavor of crud-creator: an Axum web server with Maud HTML templating, libsql (Turso) graph database, and multi-tenancy via Cognito.

## Overview

The Rust flavor uses:

- **Axum 0.7+** — Async HTTP framework built on tower
- **Maud** — Compile-time HTML DSL for type-safe templates
- **libsql** — Embedded SQLite client for local development; remote Turso in production
- **dotenvy** — Environment variable loading from .env
- **jsonwebtoken** — JWT validation with JWKS support
- **tower** — Middleware ecosystem (auth, logging, etc.)

The workspace consists of 4 packages:
- `db` — Graph database layer implementing SimpleGraph trait
- `domain` — Domain entities and services
- `helpers` — Shared utilities
- `website` — Axum HTTP server and HTML rendering

## Prerequisites

Install the following before starting:

```bash
# Rust toolchain (via rustup)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Bacon (Rust file watcher; like nodemon for Rust)
cargo install bacon

# TailwindCSS CLI (for CSS compilation)
npm install -D tailwindcss
# Or via standalone binary: https://tailwindcss.com/blog/standalone-cli

# tsdown (TypeScript to IIFE bundle for frontend scripts)
npm install -g @puretech/tsdown
```

## Project Structure

```
rust/
├── Cargo.toml                    # Workspace root, defines all packages
├── Cargo.lock
├── bacon.toml                    # Bacon config for hot-reload tasks
├── .env.example                  # Environment variables template
│
└── packages/
    │
    ├── db/                       # ── Graph Database Layer ──
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs            # Public exports
    │       ├── repository.rs      # Repository: CRUD + graph traversal
    │       ├── errors.rs         # Custom error types
    │       └── traits/
    │           ├── mod.rs
    │           ├── node.rs       # Node trait (id, KIND, body)
    │           ├── edge.rs       # Edge<S, T> trait (relationships)
    │           └── simple_graph.rs # SimpleGraph trait interface
    │
    ├── domain/                   # ── Business Logic ──
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs            # Public exports
    │       ├── entities/
    │       │   ├── mod.rs        # Re-export Item, Organization
    │       │   ├── item.rs       # Item node + HasItem edge
    │       │   └── organization.rs # Organization node
    │       └── services/
    │           ├── mod.rs
    │           ├── item_service.rs     # ItemService (CRUD via repo)
    │           └── organization_service.rs
    │
    ├── helpers/                  # ── Utilities ──
    │   ├── Cargo.toml
    │   └── src/
    │       └── lib.rs            # time::ndays_in_month, etc.
    │
    └── website/                  # ── HTTP Server (Axum) ──
        ├── Cargo.toml            # Depends on db, domain, helpers
        └── src/
            ├── main.rs           # Entry point: listen, setup state
            ├── lib.rs
            ├── state.rs          # AppState with Repository
            ├── environment.rs    # Config from .env
            ├── error.rs          # AppError type for responses
            │
            ├── cognito/          # ── Authentication ──
            │   ├── mod.rs
            │   ├── settings.rs   # CognitoSettings from env
            │   ├── middleware.rs # Tower middleware for JWT validation
            │   ├── claims.rs     # UserClaims struct from JWT
            │   ├── jwks.rs       # JWKS fetching & caching
            │   ├── org_context.rs # OrgContext extraction
            │   ├── idp_service.rs # IdP service for token exchange
            │   └── errors.rs
            │
            ├── routes/           # ── Route Handlers ──
            │   ├── mod.rs        # Router registration
            │   ├── auth.rs       # /auth/login, /auth/callback, /auth/logout
            │   ├── health.rs     # GET /health
            │   ├── dashboard.rs  # GET / (dashboard page)
            │   └── item/         # Item CRUD routes
            │       ├── mod.rs    # sub-router setup
            │       ├── list.rs   # GET /item → list all items
            │       ├── get.rs    # GET /item/:id → detail page
            │       ├── create.rs # GET/POST /item/new → create form + handler
            │       ├── update.rs # POST /item/:id → update handler
            │       └── delete.rs # POST /item/:id/delete → delete handler
            │
            ├── html/             # ── Maud Templates ──
            │   ├── layout/
            │   │   ├── mod.rs
            │   │   ├── dashboard.rs # DashboardLayout wrapper
            │   │   ├── head.rs      # <head> with styles, Alpine.js
            │   │   └── script.rs    # <script> tag loading bundle
            │   ├── pages/
            │   │   ├── mod.rs
            │   │   ├── landing.rs   # Landing page (if not authenticated)
            │   │   ├── dashboard.rs # Dashboard page
            │   │   └── item/
            │   │       ├── list.rs      # Item list page
            │   │       ├── detail.rs    # Item detail page
            │   │       └── form.rs      # Reusable create/edit form
            │   └── components/
            │       ├── mod.rs
            │       ├── nav_menu.rs     # Sidebar navigation
            │       └── item/
            │           ├── card.rs     # Item card component
            │           └── form_fields.rs # Form inputs for item
            │
            ├── assets/           # ── Compiled Output ──
            │   ├── styles.css    # Compiled TailwindCSS
            │   └── input.iife.js # Bundled TypeScript
            │
            └── scripts/          # ── Frontend Source ──
                └── input.ts      # Alpine.js interactions
```

## Getting Started (Local)

```bash
cd rust
cp .env.example .env       # AUTH_DISABLED=true by default
cargo run --bin website    # http://localhost:5173
```

The `.env.example` ships with `AUTH_DISABLED=true`, which injects a mock user for all protected routes — no Cognito setup needed. To use real auth, set `AUTH_DISABLED=false` and fill in the `COGNITO_*` variables.

## Development Commands

Run all Rust commands from the `rust/` directory (where `Cargo.toml` is located).

### Hot-Reload Development

```bash
# Start the website with hot-reload (recommended)
bacon run
```

This watches Rust source files and restarts the server on changes. The site is served at `http://localhost:5173`.

### Type-Checking (without rebuilding)

```bash
# Quick type-check without running
bacon check

# Or just run bacon with no args (default is check)
bacon
```

### CSS & JavaScript

```bash
# Rebuild TailwindCSS from shared input.css
bacon css

# Build TypeScript to IIFE bundle
bacon js

# Both at once
bacon build
```

### Testing

```bash
# Run all tests
cargo test

# Run a specific test
cargo test item_service::tests::test_create_item

# Run tests with output
cargo test -- --nocapture
```

### Direct Execution (without bacon)

```bash
# Run without hot-reload (useful in CI)
RUST_LOG=debug cargo run --bin website

# Check for compile errors
cargo check

# Format code
cargo fmt

# Lint
cargo clippy
```

## Adding a New Entity

Follow this step-by-step guide to add a new domain entity (e.g., a "Task" entity).

### 1. Create the Entity Struct

In `packages/domain/src/entities/task.rs`:

```rust
use db::traits::{CreateNode, Edge, Node};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub type TaskId = u64;

#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub title: String,
    pub assigned_to: String,
    pub organization_id: u64,
    pub created_at: String,
    pub updated_at: String,
}

impl Node for Task {
    const KIND: &'static str = "task";

    fn id(&self) -> u64 {
        self.id
    }

    fn body(&self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}

#[derive(Debug, Clone, Hash, Serialize, Deserialize)]
pub struct CreateTask {
    pub title: String,
    pub assigned_to: String,
    pub organization_id: u64,
    pub created_at: String,
    pub updated_at: String,
}

impl CreateNode for CreateTask {
    const KIND: &'static str = "task";

    fn body(&self) -> Value {
        serde_json::to_value(self).unwrap()
    }
}

// Edge: Organization --has_task--> Task
#[derive(Debug, Clone, Hash)]
pub struct HasTask {
    pub organization_id: u64,
    pub task_id: u64,
}

impl Edge<Organization, Task> for HasTask {
    const KIND: &'static str = "has_task";

    fn source_id(&self) -> u64 {
        self.organization_id
    }

    fn target_id(&self) -> u64 {
        self.task_id
    }
}
```

Export it in `packages/domain/src/entities/mod.rs`:

```rust
pub mod task;
pub use task::{Task, CreateTask, HasTask};
```

### 2. Create the Service

In `packages/domain/src/services/task_service.rs`:

```rust
use crate::entities::{Task, CreateTask, HasTask};
use db::repository::Repository;
use chrono::Utc;

pub struct TaskService;

impl TaskService {
    pub async fn list(repo: &Repository, org_id: u64) -> Result<Vec<Task>, Box<dyn std::error::Error>> {
        repo.get_targets::<Task>(org_id, "has_task").await
    }

    pub async fn get(repo: &Repository, task_id: u64) -> Result<Task, Box<dyn std::error::Error>> {
        repo.get::<Task>(task_id).await
    }

    pub async fn create(
        repo: &Repository,
        org_id: u64,
        title: String,
        assigned_to: String,
    ) -> Result<Task, Box<dyn std::error::Error>> {
        let now = Utc::now().to_rfc3339();
        let create = CreateTask {
            title,
            assigned_to,
            organization_id: org_id,
            created_at: now.clone(),
            updated_at: now,
        };

        let task = repo.insert::<CreateTask, Task>(&create).await?;
        let has_task = HasTask {
            organization_id: org_id,
            task_id: task.id,
        };
        repo.insert_edge(&has_task).await?;
        Ok(task)
    }

    pub async fn update(
        repo: &Repository,
        task_id: u64,
        title: String,
        assigned_to: String,
    ) -> Result<Task, Box<dyn std::error::Error>> {
        // Fetch, update, replace in DB
        // Similar pattern to item_service
        todo!()
    }

    pub async fn delete(repo: &Repository, task_id: u64) -> Result<(), Box<dyn std::error::Error>> {
        repo.delete::<Task>(task_id).await
    }
}
```

Export in `packages/domain/src/services/mod.rs`:

```rust
pub mod task_service;
pub use task_service::TaskService;
```

### 3. Create Route Handlers

In `packages/website/src/routes/task/list.rs`:

```rust
use axum::{
    extract::{State, Path},
    response::IntoResponse,
    http::StatusCode,
};
use domain::services::TaskService;
use crate::state::AppState;
use crate::html::pages::task::List;

pub async fn list(
    State(state): State<AppState>,
    Path(org_id): Path<u64>,
) -> Result<impl IntoResponse, StatusCode> {
    let tasks = TaskService::list(&state.repo, org_id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(List { tasks }.into_response())
}
```

Create `packages/website/src/routes/task/mod.rs`:

```rust
pub mod list;
pub mod get;
pub mod create;
pub mod update;
pub mod delete;

use axum::{
    routing::{get, post},
    Router,
};
use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list::list))
        .route("/new", get(create::form).post(create::create))
        .route("/:id", get(get::get))
        .route("/:id", post(update::update))
        .route("/:id/delete", post(delete::delete))
}
```

### 4. Register Routes in main.rs

In `packages/website/src/main.rs`, add to the main router:

```rust
let app = Router::new()
    // ... existing routes
    .nest("/task", task::router())
    .layer(middleware::from_fn(cognito::middleware::auth_middleware))
    .with_state(state);
```

Note: Register **more specific paths before parameterized paths** (e.g., `/task/new` before `/task/:id`).

### 5. Create HTML Pages and Components

In `packages/website/src/html/pages/task/list.rs`:

```rust
use maud::{html, Markup};
use crate::html::layout::DashboardLayout;
use domain::entities::Task;

pub struct List {
    pub tasks: Vec<Task>,
}

impl std::fmt::Display for List {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let content = html! {
            h1 { "Tasks" }
            a href="/task/new" { "New Task" }
            div {
                @for task in &self.tasks {
                    div class="card" {
                        h3 { (task.title) }
                        p { (task.assigned_to) }
                    }
                }
            }
        };
        let page = DashboardLayout {
            title: "Tasks".to_string(),
            content,
        };
        write!(f, "{}", page)
    }
}
```

Export in `packages/website/src/html/pages/mod.rs`:

```rust
pub mod task;
pub use task::List as TaskList;
```

## Axum Patterns

### Auth Middleware & Extractors

The auth middleware validates JWT from cookies:

```rust
// In routes/auth.rs or any protected handler
use crate::cognito::claims::UserClaims;
use crate::cognito::org_context::OrgContext;
use axum::extract::FromRequestParts;

pub async fn protected_handler(
    claims: UserClaims,           // Extracted from JWT in cookie
    org_context: OrgContext,      // Extracted from Cognito groups
    State(state): State<AppState>,
) -> impl IntoResponse {
    println!("User: {}", claims.sub);
    println!("Org: {}", org_context.org_id);
    // ...
}
```

The middleware uses `tower::ServiceExt` to chain extraction:

```rust
// cognito/middleware.rs
pub async fn auth_middleware(
    req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let token = extract_token_from_cookie(&req)?;
    let claims = validate_jwt(token).await?;

    // Insert claims into request extensions for extractors
    req.extensions_mut().insert(claims);

    Ok(next.run(req).await)
}
```

### State Management

`AppState` holds the repository and is cloned for each request:

```rust
// state.rs
#[derive(Clone)]
pub struct AppState {
    pub repo: Arc<Repository>,
    pub cognito_settings: Arc<CognitoSettings>,
}

// main.rs
let repo = Arc::new(Repository::new(...).await?);
let state = AppState {
    repo,
    cognito_settings: Arc::new(settings),
};
let app = Router::new()
    // ...
    .with_state(state);
```

### JWKS Caching

JWKS (JSON Web Key Set) is fetched once and cached with kid-based lookup:

```rust
// cognito/jwks.rs
pub struct JwksCache {
    keys: HashMap<String, JsonWebKey>,
}

impl JwksCache {
    pub async fn validate_token(&self, token: &str) -> Result<UserClaims, JwkError> {
        let header = decode_header(token)?;
        let key = self.keys.get(&header.kid)?;
        // Verify RS256 signature with key
        Ok(claims)
    }
}
```

Pre-warm the cache at startup in `main.rs`:

```rust
let jwks = JwksCache::fetch_and_cache(&cognito_settings).await?;
app_state.jwks = Arc::new(jwks);
```

## Maud Templates

Maud is a Rust HTML DSL — templates are written in Rust code with compile-time safety.

### Basic Syntax

```rust
use maud::{html, Markup};

let name = "Alice";
let markup = html! {
    div class="container" {
        h1 { "Hello, " (name) }
        p { "This is a paragraph" }
        a href="/home" { "Go home" }
    }
};
// markup.0 is the rendered HTML string
```

### Loops and Conditionals

```rust
let items = vec!["Apple", "Banana", "Cherry"];
let markup = html! {
    ul {
        @for item in items {
            li { (item) }
        }
    }
    @if items.len() > 5 {
        p { "Many items" }
    } @else {
        p { "Few items" }
    }
};
```

### Layouts and Composition

Maud components are typically structs that implement `std::fmt::Display` or `maud::Render`:

```rust
// html/layout/dashboard.rs
pub struct DashboardLayout {
    pub title: String,
    pub content: Markup,
}

impl std::fmt::Display for DashboardLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let markup = html! {
            (Head { title: self.title.clone() })
            body {
                (NavMenu)
                main { (self.content) }
                (Script)
            }
        };
        write!(f, "{}", markup)
    }
}

// Usage in a route handler
let page = DashboardLayout {
    title: "Item Detail".to_string(),
    content: html! { h1 { "Item XYZ" } },
};
Ok(page.into_response())
```

### Reusable Components

Components in Maud are just structs:

```rust
// html/components/item/card.rs
pub struct ItemCard {
    pub id: u64,
    pub name: String,
    pub description: String,
}

impl std::fmt::Display for ItemCard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let markup = html! {
            div class="card" {
                a href=(format!("/item/{}", self.id)) {
                    h3 { (self.name) }
                }
                p { (self.description) }
                a href=(format!("/item/{}/delete", self.id)) { "Delete" }
            }
        };
        write!(f, "{}", markup)
    }
}

// Use in a list
@for item in &items {
    (ItemCard {
        id: item.id,
        name: item.name.clone(),
        description: item.description.clone(),
    })
}
```

## Key Differences from Actix-web

This template uses **Axum**, not Actix-web (the original agro project uses Actix-web). Key differences:

| Aspect | Actix-web | Axum |
|--------|-----------|------|
| **Middleware** | Actix middleware trait | Tower-based middleware |
| **Extractors** | web::Path, web::Query, etc. | axum::extract::Path, Query, etc. |
| **Handler signature** | async fn(web::Json<T>) -> HttpResponse | async fn(State, Extractor) -> impl IntoResponse |
| **Routing** | web::scope, web::resource | Router::nest, route |
| **State** | web::Data | axum::extract::State + with_state |
| **Error handling** | Responder trait | Custom error type implementing IntoResponse |

### Example: Axum Handler

```rust
use axum::{
    extract::{State, Path},
    response::IntoResponse,
    Json,
    http::StatusCode,
};

pub async fn get_item(
    State(state): State<AppState>,
    Path(item_id): Path<u64>,
) -> Result<impl IntoResponse, AppError> {
    let item = state.repo.get::<Item>(item_id).await?;
    Ok(Json(item))
}
```

## Building for Lambda

To build for AWS Lambda ARM64:

```bash
# Install cargo-lambda
cargo install cargo-lambda

# Build a Lambda-ready binary
cargo lambda build --arm64

# This produces a binary in target/lambda/website/bootstrap
```

The CDK construct (`RustLambdaFunctionBuilder`) uses `cargo-lambda-cdk` to integrate this into the build pipeline.

For local testing of the Lambda handler:

```bash
# Run with AWS Lambda Runtime (requires sam)
sam local start-api
```

## Next Steps

1. Copy `.env.example` to `.env` and fill in Cognito credentials
2. Run `bacon run` to start development server
3. Visit `http://localhost:5173`
4. Follow the "Adding a New Entity" section to build your domain
5. When ready to deploy, run `npm run cdk:deploy:app` from the `cdk/` directory
