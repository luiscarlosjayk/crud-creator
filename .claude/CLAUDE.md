# CLAUDE.md

This file provides guidance to Claude Code when working with code in this repository.

## Project Overview

crud-creator is a monorepo template for full-stack serverless web apps on AWS. It provides three language flavors (Rust, Go, TypeScript) sharing the same architecture: graph database on SQLite, full Cognito auth, CDK infrastructure.

## Repository Layout

```
crud-creator/
├── .claude/
│   ├── agents/   # Dedicated sub-agents (e.g., cdk-deployer)
│   ├── rules/    # Language/tool-specific rules
│   └── skills/   # User-invocable slash commands
├── cdk/          # Shared AWS CDK infrastructure (TypeScript)
├── shared/       # Shared assets (emails, cognito branding, CSS, JS)
├── rust/         # Rust flavor: Axum + Maud + libsql
├── go/           # Go flavor: Chi + Templ + go-libsql
├── typescript/   # TypeScript flavor: Hono + JSX + @libsql/client
└── docs/         # Detailed documentation per topic
```

## Architecture

### Data Model: Graph Database on SQLite

All flavors use the same SimpleGraph pattern:
- **`nodes` table**: `(id INTEGER PRIMARY KEY, kind TEXT, body JSONB)` — stores all entities
- **`edges` table**: `(kind TEXT, source_id INTEGER, target_id INTEGER, properties JSONB)` — stores relationships
- ID injection via `json_set(body, '$.id', id)` when reading nodes
- Multi-tenancy via `organization_id` in node body + `has_*` edges

### Authentication

AWS Cognito with OAuth2 authorization code flow, JWT/JWKS validation, HTTP-only cookies, token refresh, Cognito Groups for multi-tenancy. Auth can be disabled via `AUTH_DISABLED=true` env var for local development or apps that don't need Cognito.

### Deployment

AWS Lambda behind CloudFront. Custom domain via Route53 breaks circular dependency between CloudFront, Lambda Function URL, and Cognito redirect URIs.
- Rust & Go: Lambda Web Adapter layer (server on port 5173)
- TypeScript: Native Hono Lambda adapter (no layer needed)

## Local Development

Each flavor runs locally with `AUTH_DISABLED=true` (set in `.env.example`) so no AWS credentials are needed:

### Rust (run from `rust/`)
```bash
cp .env.example .env    # AUTH_DISABLED=true by default
bacon run               # Run with hot-reload on http://localhost:5173
bacon check             # Type-check
cargo test              # Run tests
```

### Go (run from `go/`)
```bash
cp .env.example .env    # AUTH_DISABLED=true by default
go install github.com/a-h/templ/cmd/templ@latest  # One-time setup
templ generate          # Generate template code
air                     # Run with hot-reload on http://localhost:5173
go test ./...           # Run tests
```

### TypeScript (run from `typescript/`)
```bash
cp .env.example .env    # AUTH_DISABLED=true by default
npm install             # Install dependencies
npm run dev             # Run with --env-file and --watch on http://localhost:5173
npm run check           # Type-check (tsc --noEmit)
npm test                # Run tests
```

The `AUTH_DISABLED=true` env var injects a mock user (sub: "local-dev-user", org: "default") for all protected routes. Set `AUTH_DISABLED=false` and fill in COGNITO_* vars to use real auth locally.

### Deployment (run from `cdk/`)
```bash
npm run build      # Compile TypeScript
npm run cdk:deploy # Deploy to AWS
npm run cdk:destroy # Destroy stack
```

**First-time deployment requires two stages** because Cognito custom domains need the ACM certificate to be validated first:
```bash
# Stage 1: Deploy without Cognito domain (creates cert, infra, Lambda, CloudFront)
npm run cdk:deploy -- --context skipCognitoDomain=true [--profile <aws-profile>]

# Stage 2: Add Cognito domain, managed login branding, auth DNS record
npm run cdk:deploy [-- --profile <aws-profile>]
```
Subsequent deploys only need a single `npm run cdk:deploy`.

## Key Patterns

### Adding a New Entity (any flavor)
1. Define entity struct/type implementing Node trait/interface
2. Define edge struct/type for Organization -> Entity relationship
3. Create service with CRUD operations using SimpleGraph
4. Add route handlers
5. Add HTML templates/pages
6. Register routes
7. Add entity kind to migration

### Route Registration
In Axum (Rust): More specific routes before parameterized routes in Router.
In Chi (Go): Chi handles this correctly by design.
In Hono (TS): More specific routes before parameterized routes.

### Environment Detection
All flavors use APP_ENV (local | dev | prod):
- `local`: loads .env file, uses local SQLite file
- `dev`/`prod`: reads DB credentials from Secrets Manager, uses remote Turso

### Auth Disabled Mode
Set `AUTH_DISABLED=true` to run without Cognito. When disabled, the middleware injects mock claims (sub: "local-dev-user", org: "default") for protected routes. Cognito env vars are not required. When not set (default), Cognito is mandatory and the app crashes at startup if COGNITO_* vars are missing.

### Auth Middleware Flow (when Cognito is enabled)
1. Public paths (exact: /, /health; prefix: /auth/*, /assets/*) pass through
2. Extract access_token cookie (Go/TS) or Authorization header (Rust)
3. Validate JWT against cached JWKS
4. On unknown kid: re-fetch JWKS and retry
5. On expired token: attempt silent refresh via refresh_token cookie
6. On success: inject UserClaims + OrgContext into request context

### Public Path Matching
Public paths use exact match for `/` and `/health`, prefix match for `/auth/` and `/assets/`. This prevents `/` from matching all paths via startsWith.

## Dependencies & Maintenance Notes

### Rust
- Uses `dotenvy` (NOT `dotenv` — the latter is unmaintained since 2020)
- Uses `axum` with `tower` middleware (NOT `actix-web`)
- Maud feature: `axum` (NOT `actix-web`)

### Go
- `go-libsql` requires CGO_ENABLED=1
- `templ generate` must run before `go build`
- Air config auto-runs templ generate on file changes

### TypeScript
- Hono uses native Lambda adapter — no Lambda Web Adapter layer
- JSX configured via tsconfig.json jsxImportSource: "hono/jsx"
- jose library for JWT (NOT jsonwebtoken npm package)
- `@libsql/client/web` for Lambda (pure JS, no native deps) — `@libsql/client` for local dev (native SQLite)
- Lambda reads DB credentials from Secrets Manager via `DB_SECRET_NAME` env var (secret fields: `db_url`, `db_token`)

### CDK
- `@aws-cdk/aws-lambda-go-alpha` is experimental (breaking changes possible)
- `cargo-lambda-cdk` for Rust Lambda builds
- Language selected via `environment.language` in config

## Configuration

Environment variables (all flavors use the same set):
- APP_ENV, APP_PORT, LOG_LEVEL
- TURSO_CONNECTION_URL (local) or DB_SECRET_NAME (Lambda — reads `db_url`/`db_token` from Secrets Manager)
- COGNITO_USER_POOL_ID, COGNITO_CLIENT_ID, COGNITO_CLIENT_SECRET, COGNITO_DOMAIN
- COGNITO_REDIRECT_URI, COGNITO_LOGOUT_URI, COGNITO_REGION
- MEDIA_BUCKET_NAME

## Port

All flavors listen on port **5173** for consistency with Cognito redirect URIs.

## Claude Code Skills

Custom skills available in this project (defined in `.claude/skills/`):

| Command | Description |
|---------|-------------|
| `/run-flavor <flavor>` | Build and start a flavor's dev server, validate via health check and screenshot |
| `/add-entity <Name> [flavor]` | Scaffold a new CRUD entity following the Item pattern (all 7 steps) |
| `/build-assets [flavor]` | Compile shared TailwindCSS and Alpine.js into a flavor's `assets/` directory |
| `/fix-flavor <flavor>` | Build a flavor, auto-fix errors until clean (runs in sub-agent) |
| `/deploy [env]` | Deploy to AWS via CDK, defaults to dev (delegates to `cdk-deployer` agent) |
| `/update-deps <target>` | Update dependencies to latest, audit for vulnerabilities, verify build (runs in sub-agent) |

Flavor values: `rust`, `go`, `typescript`. Target values for `/update-deps`: `rust`, `go`, `typescript`, `cdk`, `all`.

### Agents and sub-agent patterns

Dedicated agents live in `.claude/agents/`:
- **`cdk-deployer`** — Handles CDK deployments on `model: sonnet` (cheaper than opus for CLI tasks). Used by the `/deploy` skill and can also be launched directly.

Sub-agent patterns:
- `/fix-flavor` and `/deploy` use sub-agents to protect the main conversation from verbose build/deploy output. Only a concise summary is returned.
- When working across multiple flavors (e.g., adding an entity to all three), launch parallel agents per flavor using `isolation: "worktree"` for independent work.
- Use the `Explore` agent for cross-flavor searches (e.g., "how does auth work across all flavors").
