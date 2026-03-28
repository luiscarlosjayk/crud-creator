# crud-creator — Architecture Plan

## Vision

A production-ready monorepo template for building full-stack serverless web applications on AWS. Clone it, pick your language flavor (Rust, Go, or TypeScript), delete the others, and start adding business logic immediately.

All three flavors share: the same graph-database-on-SQLite pattern, full Cognito authentication (MFA, passkeys, OAuth, multi-tenancy), a sample "Item" CRUD entity demonstrating the complete cycle, and a shared CDK infrastructure that deploys to Lambda + CloudFront.

---

## Repository Structure

```
crud-creator/
│
├── README.md                          # Overview + quick start per flavor
├── .gitignore
│
├── cdk/                               # Shared AWS CDK (always TypeScript)
│   ├── bin/index.ts                   # CDK app entry
│   ├── lib/
│   │   ├── stacks/
│   │   │   └── app/
│   │   │       └── index.ts           # Main stack (language-agnostic)
│   │   ├── constructs/
│   │   │   └── lambda/
│   │   │       ├── lambda-function-builder.base.ts
│   │   │       ├── rust-lambda-function-builder.ts
│   │   │       ├── go-lambda-function-builder.ts
│   │   │       └── node-lambda-function-builder.ts
│   │   ├── config/
│   │   │   └── environments/
│   │   │       ├── dev.ts
│   │   │       └── prod.ts
│   │   ├── types/
│   │   │   └── environment.ts
│   │   └── utils/
│   │       ├── constants.ts
│   │       └── prefix.ts
│   ├── package.json
│   ├── tsconfig.json
│   └── cdk.json
│
├── shared/                            # Shared across all flavors
│   ├── emails/
│   │   ├── verification.html
│   │   └── invitation.html
│   ├── cognito/
│   │   └── logo.svg
│   └── assets/                        # Frontend assets (Alpine.js, etc.)
│       ├── alpine.min.js
│       ├── alpine-ajax.min.js
│       └── input.css                  # TailwindCSS source
│
├── rust/                              # ── Rust Flavor ──
│   ├── Cargo.toml                     # Workspace root
│   ├── bacon.toml
│   ├── .env.example
│   └── packages/
│       ├── db/                        # Graph DB layer
│       │   └── src/
│       │       ├── lib.rs
│       │       ├── repository.rs
│       │       ├── errors.rs
│       │       └── traits/
│       │           ├── mod.rs
│       │           ├── node.rs
│       │           ├── edge.rs
│       │           └── simple_graph.rs
│       ├── domain/                    # Domain layer
│       │   └── src/
│       │       ├── lib.rs
│       │       ├── entities/
│       │       │   ├── mod.rs
│       │       │   ├── item.rs        # Sample "Item" entity
│       │       │   └── organization.rs
│       │       └── services/
│       │           ├── mod.rs
│       │           ├── item_service.rs
│       │           └── organization_service.rs
│       ├── helpers/
│       │   └── src/lib.rs
│       └── website/                   # Actix-web server
│           ├── Cargo.toml
│           ├── src/
│           │   ├── main.rs
│           │   ├── lib.rs
│           │   ├── state.rs
│           │   ├── environment.rs
│           │   ├── cognito/
│           │   │   ├── mod.rs
│           │   │   ├── settings.rs
│           │   │   ├── middleware.rs
│           │   │   ├── claims.rs
│           │   │   ├── jwks.rs
│           │   │   └── org_context.rs
│           │   ├── routes/
│           │   │   ├── mod.rs
│           │   │   ├── auth.rs
│           │   │   ├── health.rs
│           │   │   ├── dashboard.rs
│           │   │   └── item/
│           │   │       ├── mod.rs
│           │   │       ├── list.rs
│           │   │       ├── get.rs
│           │   │       ├── create.rs
│           │   │       ├── update.rs
│           │   │       └── delete.rs
│           │   └── html/
│           │       ├── layout/
│           │       │   ├── mod.rs
│           │       │   ├── dashboard.rs
│           │       │   ├── head.rs
│           │       │   └── script.rs
│           │       ├── pages/
│           │       │   ├── mod.rs
│           │       │   ├── landing.rs
│           │       │   ├── dashboard.rs
│           │       │   └── item/
│           │       │       ├── list.rs
│           │       │       ├── detail.rs
│           │       │       └── form.rs
│           │       └── components/
│           │           ├── mod.rs
│           │           ├── nav_menu.rs
│           │           └── item/
│           │               ├── card.rs
│           │               └── form_fields.rs
│           ├── assets/                # Compiled CSS/JS (output)
│           │   ├── styles.css
│           │   └── input.iife.js
│           └── scripts/
│               └── input.ts
│
├── go/                                # ── Go Flavor ──
│   ├── go.mod
│   ├── go.sum
│   ├── Makefile
│   ├── air.toml                       # Hot-reload (like bacon for Go)
│   ├── .env.example
│   ├── cmd/
│   │   └── server/
│   │       └── main.go                # Entry point
│   ├── internal/
│   │   ├── db/                        # Graph DB layer
│   │   │   ├── repository.go
│   │   │   ├── errors.go
│   │   │   └── traits.go              # Node, Edge, SimpleGraph interfaces
│   │   ├── domain/
│   │   │   ├── entities/
│   │   │   │   ├── item.go
│   │   │   │   └── organization.go
│   │   │   └── services/
│   │   │       ├── item_service.go
│   │   │       └── organization_service.go
│   │   ├── server/
│   │   │   ├── server.go              # Chi router setup
│   │   │   ├── state.go               # AppState
│   │   │   └── environment.go
│   │   ├── auth/                      # Cognito middleware
│   │   │   ├── cognito.go
│   │   │   ├── middleware.go
│   │   │   ├── claims.go
│   │   │   ├── jwks.go
│   │   │   └── org_context.go
│   │   └── routes/
│   │       ├── auth.go
│   │       ├── health.go
│   │       ├── dashboard.go
│   │       └── item/
│   │           ├── list.go
│   │           ├── get.go
│   │           ├── create.go
│   │           ├── update.go
│   │           └── delete.go
│   ├── templates/                     # Templ files (.templ → .go)
│   │   ├── layout/
│   │   │   ├── dashboard.templ
│   │   │   ├── head.templ
│   │   │   └── script.templ
│   │   ├── pages/
│   │   │   ├── landing.templ
│   │   │   ├── dashboard.templ
│   │   │   └── item/
│   │   │       ├── list.templ
│   │   │       ├── detail.templ
│   │   │       └── form.templ
│   │   └── components/
│   │       ├── nav_menu.templ
│   │       └── item/
│   │           ├── card.templ
│   │           └── form_fields.templ
│   └── assets/
│       ├── styles.css
│       └── input.iife.js
│
└── typescript/                        # ── TypeScript Flavor ──
    ├── package.json
    ├── tsconfig.json
    ├── .env.example
    ├── src/
    │   ├── index.ts                   # Hono app + Lambda handler
    │   ├── db/                        # Graph DB layer
    │   │   ├── repository.ts
    │   │   ├── errors.ts
    │   │   └── types.ts               # Node, Edge, SimpleGraph interfaces
    │   ├── domain/
    │   │   ├── entities/
    │   │   │   ├── item.ts
    │   │   │   └── organization.ts
    │   │   └── services/
    │   │       ├── item-service.ts
    │   │       └── organization-service.ts
    │   ├── auth/                      # Cognito middleware
    │   │   ├── cognito.ts
    │   │   ├── middleware.ts
    │   │   ├── claims.ts
    │   │   ├── jwks.ts
    │   │   └── org-context.ts
    │   ├── routes/
    │   │   ├── auth.ts
    │   │   ├── health.ts
    │   │   ├── dashboard.ts
    │   │   └── item/
    │   │       ├── list.ts
    │   │       ├── get.ts
    │   │       ├── create.ts
    │   │       ├── update.ts
    │   │       └── delete.ts
    │   └── views/                     # JSX components
    │       ├── layout/
    │       │   ├── Dashboard.tsx
    │       │   ├── Head.tsx
    │       │   └── Script.tsx
    │       ├── pages/
    │       │   ├── Landing.tsx
    │       │   ├── DashboardPage.tsx
    │       │   └── item/
    │       │       ├── List.tsx
    │       │       ├── Detail.tsx
    │       │       └── Form.tsx
    │       └── components/
    │           ├── NavMenu.tsx
    │           └── item/
    │               ├── Card.tsx
    │               └── FormFields.tsx
    └── assets/
        ├── styles.css
        └── input.iife.js
```

---

## Key Architectural Decisions

### 1. Lambda Deployment Strategy (per flavor)

| Flavor | Lambda Approach | Why |
|--------|----------------|-----|
| **Rust** | Lambda Web Adapter (layer) | Actix-web is a traditional server; needs adapter to proxy HTTP events. Same as agro. |
| **Go** | Lambda Web Adapter (layer) | Chi runs as a standard HTTP server. Web Adapter gives local/Lambda parity and keeps the pattern consistent with Rust. |
| **TypeScript** | Native Hono adapter (`hono/aws-lambda`) | Hono has first-class Lambda support via `handle()`. No layer needed. Faster cold starts. More idiomatic for the framework. |

**Rationale:** We use the best-fit approach for each language rather than forcing uniformity. Rust and Go both run traditional web servers, so Lambda Web Adapter is natural. Hono was designed for Lambda natively.

**Implication for CDK:** The CDK construct for each language handles this difference internally. The stack interface remains the same.

### 2. Database: Graph DB on SQLite (libsql/Turso)

All three flavors implement the **same SimpleGraph interface** from agro:

```
┌───────────────────────────────────────────────────┐
│  SimpleGraph Interface                            │
│                                                   │
│  Nodes: insert, get, list, count, update, delete  │
│  Edges: insert, delete, traverse                  │
│  Raw:   query, transaction                        │
└───────────────────────────────────────────────────┘
        │               │               │
   ┌────┴────┐    ┌─────┴─────┐   ┌────┴─────┐
   │  Rust   │    │    Go     │   │    TS    │
   │ libsql  │    │ go-libsql │   │ @libsql/ │
   │  crate  │    │  (turso)  │   │  client  │
   └─────────┘    └───────────┘   └──────────┘
```

**Schema (identical across all):**
```sql
CREATE TABLE IF NOT EXISTS nodes (
    id   INTEGER PRIMARY KEY,
    kind TEXT NOT NULL,
    body JSONB
);

CREATE TABLE IF NOT EXISTS edges (
    kind       TEXT NOT NULL,
    source_id  INTEGER NOT NULL,
    target_id  INTEGER NOT NULL,
    properties JSONB,
    UNIQUE(kind, source_id, target_id, properties) ON CONFLICT REPLACE,
    FOREIGN KEY(source_id) REFERENCES nodes(id) ON DELETE CASCADE,
    FOREIGN KEY(target_id) REFERENCES nodes(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_edges_source ON edges(source_id);
CREATE INDEX IF NOT EXISTS idx_edges_target ON edges(target_id);
```

**Go + Turso specifics:**
- Use `github.com/tursodatabase/go-libsql` (CGO-based, full local+remote support)
- Local dev: file-based SQLite (same as Rust)
- Lambda: remote Turso connection
- Build: Docker-based cross-compilation for ARM64 with CGO

### 3. Authentication: Full Cognito

All three flavors implement the same Cognito auth flow:

```
User → /login → Cognito Hosted UI → /auth/callback → Token Exchange → Cookie Set
                                                                          │
Subsequent Requests → Auth Middleware → Validate JWT (JWKS) → Extract Claims
                                                                          │
                                                              OrgContext (multi-tenancy)
```

**Features included:**
- OAuth2 Authorization Code flow
- JWT validation with JWKS caching
- HTTP-only cookie for access token
- Refresh token rotation
- Cognito Groups → Organization multi-tenancy
- MFA (optional, OTP)
- Passkeys support
- Admin-only user invitation (no self-signup)

### 4. Frontend: Server-Side Rendering + Alpine.js

All three flavors render HTML on the server with their respective templating:

| Flavor | Templating | Approach |
|--------|-----------|----------|
| Rust | Maud macros | Compile-time HTML DSL in Rust code |
| Go | Templ | `.templ` files compiled to Go code |
| TypeScript | Hono JSX | TSX components rendered server-side |

**Shared frontend assets** (Alpine.js, TailwindCSS, TypeScript scripts) live in `shared/assets/` and are copied/symlinked to each flavor's `assets/` directory during build.

### 5. Sample "Item" Entity

A minimal but complete CRUD entity demonstrating the full pattern:

```typescript
// The Item entity (shown in TypeScript for clarity)
interface Item {
    id: number;
    name: string;
    description: string;
    status: "active" | "archived";
    organization_id: number;
    created_at: string;
    updated_at: string;
}
```

**What the sample includes:**
- Entity definition (Node trait/interface implementation)
- Service layer (CRUD operations via SimpleGraph)
- Route handlers (list, get, create, update, delete)
- HTML pages (list view, detail view, create/edit form)
- Edge: `has_item` connecting Organization → Item
- Alpine.js form interactivity (inline editing, delete confirmation)

---

## CDK Stack Architecture

The CDK stack is **parameterized by language** but creates the same infrastructure:

```
                    ┌─────────────────────────┐
                    │  CDK App (bin/index.ts)  │
                    │                         │
                    │  language: "rust"|"go"|  │
                    │           "typescript"   │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │     AppStack            │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │ Route53 + ACM     │  │
                    │  │ Certificate       │  │
                    │  └───────────────────┘  │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │ Cognito User Pool │  │
                    │  │ + Client + Domain │  │
                    │  └───────────────────┘  │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │ S3 Buckets        │  │
                    │  │ (Assets + Media)  │  │
                    │  └───────────────────┘  │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │ Secrets Manager   │  │
                    │  │ (DB credentials)  │  │
                    │  └───────────────────┘  │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │ Lambda Function   │◄─┼── Language-specific builder
                    │  │ + Function URL    │  │   (Rust/Go/Node construct)
                    │  └───────────────────┘  │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │ CloudFront Distro │  │
                    │  │ (/* → Lambda,     │  │
                    │  │  /assets/* → S3)  │  │
                    │  └───────────────────┘  │
                    │                         │
                    │  ┌───────────────────┐  │
                    │  │ S3 Deployment     │  │
                    │  │ (assets upload)   │  │
                    │  └───────────────────┘  │
                    └─────────────────────────┘
```

**CDK config selects the language:**
```typescript
// cdk/lib/config/environments/dev.ts
const environment: Environment = {
    orgName: "myorg",
    envName: "dev",
    appName: "myapp",
    language: "rust",        // ← "rust" | "go" | "typescript"
    region: "us-east-1",
    // ... rest same as agro
};
```

**Language-specific Lambda builders:**

| Builder | Runtime | Build Tool | Layer |
|---------|---------|-----------|-------|
| RustLambdaFunctionBuilder | provided.al2023 | cargo-lambda-cdk | Lambda Web Adapter |
| GoLambdaFunctionBuilder | provided.al2023 | @aws-cdk/aws-lambda-go-alpha | Lambda Web Adapter |
| NodeLambdaFunctionBuilder | nodejs22.x | aws-cdk-lib NodejsFunction | None (native Hono) |

---

## Developer Experience

### Local Development

| Flavor | Command | Hot Reload | Port |
|--------|---------|------------|------|
| Rust | `bacon run` | Yes (kill & restart) | 5173 |
| Go | `air` | Yes (cosmtrek/air) | 5173 |
| TypeScript | `npm run dev` | Yes (tsx watch) | 5173 |

All flavors use **port 5173** for consistency with Cognito redirect URIs.

### Scripts / Makefile

Each flavor includes convenience scripts:

```bash
# Setup (install deps, generate code)
make setup        # or: npm run setup

# Development
make dev          # Start server with hot-reload
make css          # Build TailwindCSS
make js           # Build TypeScript (frontend scripts)

# Testing
make test         # Run tests
make check        # Lint / type-check

# Build for Lambda
make build-lambda # Produce Lambda-ready artifact

# Database
make db-setup     # Create local SQLite DB with schema
make db-reset     # Drop and recreate
```

### Environment Variables

`.env.example` in each flavor (identical structure):

```bash
# App
APP_ENV=local                    # local | dev | prod
APP_PORT=5173
LOG_LEVEL=debug

# Database
DATABASE_PATH=app.db             # Local SQLite file path
# DB_SYNC_URL=                   # Remote Turso URL (prod)
# DB_AUTH_TOKEN=                  # Remote Turso token (prod)

# Cognito
COGNITO_USER_POOL_ID=
COGNITO_CLIENT_ID=
COGNITO_CLIENT_SECRET=
COGNITO_DOMAIN=
COGNITO_REDIRECT_URI=http://localhost:5173/auth/callback
COGNITO_LOGOUT_URI=http://localhost:5173
COGNITO_REGION=us-east-1

# AWS (Lambda only)
# DB_SECRET_NAME=                # Secrets Manager key for DB creds
# MEDIA_BUCKET_NAME=             # S3 bucket for uploads
```

---

## Open Questions & Considerations

### 1. Go CGO on Lambda ARM64
Building Go with CGO for ARM64 Lambda requires either:
- A Docker-based build step (using amazonlinux2023 base image)
- Or the `@aws-cdk/aws-lambda-go-alpha` construct handles this

**Mitigation:** The CDK Go construct will use Docker bundling with the correct build environment. Document this clearly.

### 2. Shared Frontend Assets
Should each flavor copy assets or symlink to `shared/`?
- **Symlinks** are simpler but don't work on Windows
- **Copy script** is cross-platform but needs to be run
- **Recommendation:** Copy script in `make setup`, with a watch task for development

### 3. Templ Code Generation
Go's Templ requires a `templ generate` step before compilation. This needs to be:
- Part of `make setup`
- Part of `air` watch config
- Part of the CDK build

### 4. When to Strip a Flavor
When a developer clones crud-creator for a new project, they should:
1. Pick their flavor
2. Delete the other two flavor directories
3. Update `cdk/lib/config` to point to their chosen language
4. Rename the CDK app
5. `make setup && make dev`

We should include a `scripts/init.sh` that automates steps 2-5.

---

## Technology Summary

| Concern | Rust | Go | TypeScript |
|---------|------|-----|------------|
| **HTTP Framework** | Actix-web 4 | Chi v5 | Hono |
| **HTML Templating** | Maud | Templ | Hono JSX |
| **Database Client** | libsql (crate) | go-libsql | @libsql/client |
| **Auth (JWT)** | jsonwebtoken | golang-jwt | hono/jwt + jose |
| **Lambda Strategy** | Web Adapter | Web Adapter | Native adapter |
| **Hot Reload** | bacon | air (cosmtrek) | tsx --watch |
| **Build Tool** | cargo-lambda | go build (Docker) | esbuild (CDK) |
| **CDK Construct** | cargo-lambda-cdk | @aws-cdk/lambda-go-alpha | NodejsFunction |

---

## Implementation Order

1. **CDK first** — Shared infrastructure with all three Lambda builders
2. **Rust flavor** — Closest to agro, extract and generalize
3. **Go flavor** — Port the patterns to Chi + Templ
4. **TypeScript flavor** — Port to Hono + JSX
5. **DX tooling** — init script, Makefiles, docs
6. **Verify** — All three compile, run locally, and CDK synthesizes
