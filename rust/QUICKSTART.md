# Quick Start Guide

## Prerequisites

- Rust 1.70+ (install from https://rustup.rs/)
- SQLite 3
- Optionally: bacon (for watch mode), yarn (for CSS/JS builds)

## 1. Setup

```bash
# Clone or download the project
cd rust/

# Copy environment template
cp .env.example .env

# Edit .env with your configuration
# At minimum, set:
# - APP_ENV=local
# - APP_PORT=5173 (or any free port)
# - DATABASE_PATH=app.db

nano .env
```

## 2. Run in Local Mode

Local mode doesn't require Cognito credentials but will skip token validation.

```bash
# Ensure APP_ENV=local in .env

# Run the server
cargo run --bin website

# Output should show:
# [INFO] Starting CRUD Creator application
# [INFO] Database initialized successfully
# [INFO] Server listening on 127.0.0.1:5173
```

## 3. Test the API

```bash
# Health check
curl http://localhost:5173/health
# Returns: 200 OK

# Landing page
curl http://localhost:5173/
# Returns: HTML page

# List items (will return empty with local mode)
curl http://localhost:5173/items
```

## 4. Use Watch Mode (Optional)

Install bacon for development watch mode:

```bash
cargo install bacon

# Terminal 1: Watch and auto-rebuild
bacon check

# Terminal 2: Run the server
bacon run

# Terminal 3: Test
curl http://localhost:5173/health
```

## 5. Configure AWS Cognito (For Authentication)

To enable real authentication:

```bash
# In AWS Console:
# 1. Create a Cognito User Pool
# 2. Create an App Client
# 3. Note: User Pool ID, Client ID, Domain

# Update .env:
APP_ENV=deployed
COGNITO_USER_POOL_ID=us-east-1_xxxxxxxxx
COGNITO_CLIENT_ID=xxxxxxxxxxxxxxxxxxxx
COGNITO_DOMAIN=your-domain.auth.us-east-1.amazoncognito.com
COGNITO_REDIRECT_URI=http://localhost:5173/auth/callback
COGNITO_LOGOUT_URI=http://localhost:5173

# Restart the server
cargo run --bin website
```

## 6. Test CRUD Operations

### Create an Organization

```bash
sqlite3 app.db
sqlite> INSERT INTO nodes (kind, body)
VALUES ('organization', '{"name":"My Org","cognito_group":"default"}');
sqlite> .quit
```

### List Items

```bash
curl http://localhost:5173/items
```

### Create an Item

```bash
curl -X POST http://localhost:5173/items \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -d "name=My Item&description=Test&status=active"
```

### Get an Item

```bash
curl http://localhost:5173/items/1
```

### Update an Item

```bash
curl -X PUT http://localhost:5173/items/1 \
  -H "Content-Type: application/x-www-form-urlencoded" \
  -d "name=Updated Name"
```

### Delete an Item

```bash
curl -X DELETE http://localhost:5173/items/1
```

## 7. Customization

### Add a New Entity

Example: Add a `Task` entity

1. **Create the entity** in `packages/domain/src/entities/task.rs`:

```rust
use db::traits::{CreateNode, Node};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub type TaskId = u64;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub title: String,
    pub organization_id: u64,
    pub created_at: String,
}

impl Node for Task {
    const KIND: &'static str = "task";
    fn id(&self) -> u64 { self.id }
    fn body(&self) -> Value { serde_json::to_value(self).unwrap() }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTask {
    pub title: String,
    pub organization_id: u64,
    pub created_at: String,
}

impl CreateNode for CreateTask {
    const KIND: &'static str = "task";
    fn body(&self) -> Value { serde_json::to_value(self).unwrap() }
}
```

2. **Create service** in `packages/domain/src/services/task_service.rs`:

```rust
use db::traits::SimpleGraph;
use db::Result;
use crate::entities::Task;

pub struct TaskService;

impl TaskService {
    pub async fn list_by_org(repo: &impl SimpleGraph, org_id: u64) -> Result<Vec<Task>> {
        let where_clause = format!(r#"json_extract(body, '$.organization_id') = {}"#, org_id);
        repo.query_nodes::<Task>(&where_clause).await
    }
}
```

3. **Export from domain** in `packages/domain/src/lib.rs`:

```rust
pub use entities::Task;
pub use services::TaskService;
```

4. **Create routes** in `packages/website/src/routes/task/mod.rs` following the Item pattern

5. **Register routes** in `packages/website/src/main.rs`:

```rust
.merge(task_routes())
```

## 8. Project Structure Overview

```
rust/
├── packages/
│   ├── db/          ← Database layer (graph DB with libsql)
│   ├── domain/      ← Entities & business logic
│   ├── helpers/     ← Shared utilities
│   └── website/     ← AXUM web server
```

- **db**: Pure data access, no web knowledge
- **domain**: Business logic, no web or database details
- **website**: HTTP handlers, HTML rendering, auth

## 9. Debugging

### Enable Debug Logging

```bash
RUST_LOG=debug cargo run --bin website
```

### Check Database

```bash
sqlite3 app.db
sqlite> SELECT kind, COUNT(*) FROM nodes GROUP BY kind;
sqlite> SELECT * FROM nodes WHERE kind='item'\G
```

### View Compiler Errors

```bash
cargo check

# For specific package
cargo check --package domain
```

## 10. Deployment

The application is ready for AWS Lambda deployment using:

1. **CDK Stack** (separate from this starter kit)
2. **Lambda Web Adapter** layer (proxies HTTP to AXUM)
3. **RDS/Turso** for production database

See the main agro project for CDK infrastructure examples.

## Common Commands

```bash
# Development
cargo run --bin website              # Run once
bacon run                             # Watch mode

# Testing
cargo test                            # All tests
cargo test --package domain          # Single package

# Building
cargo build                           # Debug build
cargo build --release                 # Optimized build

# Checking
cargo check                           # Fast syntax check
cargo clippy                          # Lint suggestions

# Cleaning
cargo clean                           # Remove build artifacts
rm app.db                             # Reset database
```

## Troubleshooting

### Port Already in Use
```bash
APP_PORT=5174 cargo run --bin website
```

### Database Locked
```bash
rm app.db
cargo run --bin website
```

### Compilation Errors
```bash
# Update dependencies
cargo update

# Clean and rebuild
cargo clean
cargo build
```

### JWKS Fetch Fails
In local mode, this is OK. Authentication checking is skipped. Just ensure:
```
APP_ENV=local
```

## Next Steps

1. Explore the code structure in `packages/`
2. Add your first custom entity following the Task example above
3. Implement additional features (file upload, pagination, filtering, etc.)
4. Set up CI/CD for testing and deployment
5. Configure AWS infrastructure for production deployment

## Support

- Read `README.md` for comprehensive documentation
- Check `packages/*/src/` for well-commented code
- Review the agro project for advanced patterns and AWS CDK setup
