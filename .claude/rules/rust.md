---
description: Rules for working with the Rust flavor of crud-creator
globs: ["rust/**"]
---

# Rust Flavor Rules

## Framework
- This project uses **Axum** (NOT Actix-web). Do not use actix-web types or patterns.
- Middleware uses **tower** (tower::Layer, tower::Service). Auth middleware is `axum::middleware::from_fn_with_state`.
- Static files served via `tower_http::services::ServeDir`.
- Request tracing via `tower_http::trace::TraceLayer`.

## Workspace Structure
- 4 packages: `db`, `domain`, `helpers`, `website`
- All workspace dependencies defined in root `Cargo.toml`
- Cross-package imports: `use db::traits::*`, `use domain::*`

## Templating
- Uses **Maud** with the `axum` feature (implements IntoResponse for Markup)
- HTML is defined as Rust code using `html! {}` macro blocks
- Layouts are functions/structs that wrap page content

## Database
- Uses **libsql** crate with features: core, tls, serde, remote
- Repository implements the `SimpleGraph` async trait
- All DB operations return `db::Result<T>`
- Empty params must use `()` not `[]` (libsql 0.9+ has ambiguous IntoParams impls for empty arrays)
- Use `SELECT last_insert_rowid()` as a separate query to get inserted IDs

## Auth
- `UserClaims` implements `axum::extract::FromRequestParts` (reads from request extensions)
- `OrgContext` implements `axum::extract::FromRequestParts`
- JWT validation via `jsonwebtoken` crate with `rust_crypto` feature
- `AUTH_DISABLED=true` env var bypasses Cognito — extractors return mock claims (sub: "local-dev-user", org: "default")
- Public paths: `/` and `/health` (exact), `/auth/*` and `/assets/*` (prefix)

## Local Development
```bash
cp .env.example .env    # AUTH_DISABLED=true by default
bacon run               # Hot-reload on http://localhost:5173
cargo test              # Run tests
```

Or without bacon: `cargo run --bin website`

## Environment
- Uses **dotenvy** (NOT dotenv). The dotenv crate is unmaintained.
- Environment variable: `APP_ENV` (not RUST_ENV)
- Default DB path: `app.db` (not agro.db)

## Testing
- `cargo test` from the workspace root
- Tests can use `#[tokio::test]` for async tests
