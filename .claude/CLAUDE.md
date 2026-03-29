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

### Static Assets

CSS (TailwindCSS) and JS (Alpine.js) are compiled from `shared/` sources and deployed to an S3 assets bucket. CloudFront routes `/assets/*` to S3 with caching. CDK `BucketDeployment` uploads from `shared/assets/` on deploy.
- Local dev: Each flavor has a local `assets/` directory served via static file handler, plus Tailwind CDN as fallback
- Deployed: Assets served from S3 via CloudFront `/assets/*` behavior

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
In Axum (Rust): More specific routes before parameterized routes in Router (e.g., `/items/new` before `/items/{id}`).
In Chi (Go): Chi handles this correctly by design.
In Hono (TS): More specific routes before parameterized routes (e.g., `/items/new` before `/items/:id`).

### CRUD Route Pattern
All flavors use HTML forms (POST) for mutations, with server-side redirects after success:
- `GET /items` — list page
- `GET /items/new` — create form (must be registered BEFORE `/:id`)
- `POST /items` — create handler → redirect to list
- `GET /items/:id` — detail page
- `GET /items/:id/edit` — edit form
- `POST /items/:id/edit` — update handler → redirect to detail
- `POST /items/:id/delete` (Rust/Go) or `DELETE /items/:id` (TS via fetch) — delete → redirect to list

### Environment Detection
All flavors use APP_ENV (local | dev | prod):
- `local`: loads .env file, uses local SQLite file
- `dev`/`prod`: reads DB credentials from Secrets Manager, uses remote Turso

### Auth Disabled Mode
Set `AUTH_DISABLED=true` to run without Cognito. When disabled, the middleware injects mock claims (sub: "local-dev-user", org: "default") for protected routes. Cognito env vars are not required. When not set (default), Cognito is mandatory and the app crashes at startup if COGNITO_* vars are missing.

### Auth Middleware Flow (when Cognito is enabled)
1. Public paths (exact: /, /health; prefix: /auth/*, /assets/*) pass through
2. Extract access_token from cookies (all flavors), fallback to Authorization header
3. Validate JWT against cached JWKS
4. On unknown kid: re-fetch JWKS and retry
5. On expired token: attempt silent refresh via refresh_token cookie
6. On success: inject UserClaims + OrgContext into request context

### Auth Callback Cookie Flow
On successful OAuth2 callback, all flavors set three HTTP-only cookies:
- `access_token` (1 hour) — used by middleware for JWT validation
- `id_token` (1 hour) — contains email, used by landing page for display name
- `refresh_token` (30 days) — used for silent token refresh

**Important**: Cognito `access_token` does NOT contain `email` — only `sub`, `username`, `cognito:groups`. The `id_token` contains `email`. All `UserClaims` fields like `email` and `username` must be optional.

### Display Name Resolution
All flavors use the same fallback chain: `email > username > cognito_username > sub`. Centralized in:
- Rust: `UserClaims::display_name()` method
- Go: `UserClaims.DisplayName()` method
- TypeScript: `getDisplayName()` function in `auth/claims.ts`

### Organization Auto-Creation
When a user's Cognito group has no matching organization in the database, the middleware auto-creates one. If a user has no Cognito groups, it falls back to the "default" group. This prevents "Organization not found" errors for new users.

### Public Path Matching
Public paths use exact match for `/` and `/health`, prefix match for `/auth/` and `/assets/`. This prevents `/` from matching all paths via startsWith.

## Dependencies & Maintenance Notes

### Rust
- Uses `dotenvy` (NOT `dotenv` — the latter is unmaintained since 2020)
- Uses `axum` with `tower` middleware (NOT `actix-web`)
- Maud feature: `axum` (NOT `actix-web`)

### Go
- `go-libsql` requires CGO_ENABLED=1 — this means dynamic glibc linking
- CGO + glibc constraint: Lambda build image must use Amazon Linux 2023, runtime must be `PROVIDED_AL2023`. Do NOT use Debian/Ubuntu build images (glibc mismatch crashes the binary).
- Docker bundling via `cdk/lib/constructs/lambda/go-bundling.Dockerfile` (Amazon Linux 2023 base)
- `templ generate` must run before `go build`
- Air config auto-runs templ generate on file changes
- `COGNITO_DOMAIN` is the full URL (e.g., `https://auth.example.com`) — do not construct it from parts
- Lambda reads DB credentials from Secrets Manager via `DB_SECRET_NAME` env var (secret fields: `db_url`, `db_token`)
- Uses `github.com/aws/aws-sdk-go-v2` for Secrets Manager access in Lambda

### TypeScript
- Hono uses native Lambda adapter — no Lambda Web Adapter layer
- JSX configured via tsconfig.json jsxImportSource: "hono/jsx"
- jose library for JWT (NOT jsonwebtoken npm package)
- `@libsql/client/web` for Lambda (pure JS, no native deps) — `@libsql/client` for local dev (native SQLite)
- Lambda reads DB credentials from Secrets Manager via `DB_SECRET_NAME` env var (secret fields: `db_url`, `db_token`)

### CDK
- `@aws-cdk/aws-lambda-go-alpha` is experimental (breaking changes possible)
- `cargo-lambda-cdk` for Rust Lambda builds
- Flavor selected via `environment.flavor` in config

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
| `/sync-flavors <flavor>` | Sync changes from one flavor to the other two (delegates to `flavor-syncer` agent) |

Flavor values: `rust`, `go`, `typescript`. Target values for `/update-deps`: `rust`, `go`, `typescript`, `cdk`, `all`.

### Rules

Contextual rules in `.claude/rules/` are auto-loaded based on file globs:
- **`rust.md`** — Axum, Maud, libsql patterns (triggered by `rust/**`)
- **`go.md`** — Chi, Templ, go-libsql patterns (triggered by `go/**`)
- **`typescript.md`** — Hono, JSX, @libsql/client patterns (triggered by `typescript/**`)
- **`cdk.md`** — CDK infrastructure patterns (triggered by `cdk/**`)
- **`entity.md`** — Graph DB entity/edge patterns, SimpleGraph interface, CRUD route conventions (triggered by `*/domain/**`)
- **`flavor-context.md`** — Cross-flavor consistency checks, file naming conventions, build commands (triggered by `rust/**`, `go/**`, `typescript/**`)

### Agents and sub-agent patterns

Dedicated agents live in `.claude/agents/`:
- **`cdk-deployer`** — Handles CDK deployments on `model: sonnet` (cheaper than opus for CLI tasks). Used by the `/deploy` skill.
- **`flavor-syncer`** — Propagates changes from one flavor to the other two on `model: sonnet`. Used by the `/sync-flavors` skill.

Sub-agent patterns:
- `/fix-flavor`, `/deploy`, and `/sync-flavors` use sub-agents to protect the main conversation from verbose output. Only a concise summary is returned.
- When working across multiple flavors (e.g., adding an entity to all three), launch parallel agents per flavor using `isolation: "worktree"` for independent work.
- Use the `Explore` agent for cross-flavor searches (e.g., "how does auth work across all flavors").
