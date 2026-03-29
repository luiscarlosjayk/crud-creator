# crud-creator

A production-ready monorepo template for building full-stack serverless web applications on AWS. Pick your language flavor, delete the others, and start building.

## Flavors

| | Rust | Go | TypeScript |
|---|---|---|---|
| **Framework** | Axum | Chi v5 | Hono |
| **Templating** | Maud | Templ | Hono JSX |
| **Database** | libsql | go-libsql (CGO) | @libsql/client |
| **JWT** | jsonwebtoken | golang-jwt | jose |
| **Lambda** | Web Adapter | Web Adapter (Docker) | Native adapter |
| **Hot Reload** | bacon | air | tsx --watch |

<p align="center">
  <img src="docs/assets/landing-rust.png" alt="Rust flavor" width="32%">
  <img src="docs/assets/landing-go.png" alt="Go flavor" width="32%">
  <img src="docs/assets/landing-typescript.png" alt="TypeScript flavor" width="32%">
</p>

## What's Included

Every flavor ships with the same architecture: a graph database on SQLite (libsql/Turso), full Cognito authentication (OAuth2, MFA, passkeys, multi-tenancy via groups), a sample "Item" CRUD entity showing the complete cycle, server-side HTML rendering with Alpine.js for interactivity, and a shared CDK stack for one-command AWS deployment.

## Quick Start (Local Development)

No AWS credentials needed — each flavor runs locally with mock auth out of the box.

```bash
# 1. Clone
git clone https://github.com/luiscarlosjayk/crud-creator my-project && cd my-project

# 2. Pick your flavor
cd rust        # or: cd go | cd typescript
cp .env.example .env   # AUTH_DISABLED=true by default

# 3. Run
```

**Rust** (from `rust/`):
```bash
cargo run --bin website   # or: bacon run (hot-reload)
```

**Go** (from `go/`):
```bash
go install github.com/a-h/templ/cmd/templ@latest  # one-time
templ generate && go run ./cmd/server              # or: air (hot-reload)
```

**TypeScript** (from `typescript/`):
```bash
npm install && npm run dev
```

Open http://localhost:5173 — you'll see the landing page, and authenticated routes use a mock user.

## Deploying to AWS

```bash
# 1. Configure your app name, domain, and flavor
$EDITOR cdk/lib/config/environments/dev.ts

# 2. First-time deploy (two stages — Cognito domain needs cert validated first)
cd cdk && npm run build
npm run cdk:deploy -- --context skipCognitoDomain=true [--profile <aws-profile>]
npm run cdk:deploy [-- --profile <aws-profile>]

# 3. Subsequent deploys (single command)
cd cdk && npm run build && npm run cdk:deploy
```

A Route53 hosted zone must exist before the first deploy. See [CDK & Infrastructure](docs/cdk.md) for details.

> **Go flavor note**: The Go flavor uses `go-libsql` (CGO) which requires Docker for Lambda builds. The build uses an Amazon Linux 2023-based Docker image to ensure glibc compatibility with the Lambda runtime. Make sure Docker is running before deploying the Go flavor.

## Documentation

Detailed guides for each part of the project:

- **[Rust Flavor](docs/rust.md)** — Axum + Maud + libsql. Workspace structure, adding entities, Maud templates, Axum middleware.
- **[Go Flavor](docs/go.md)** — Chi + Templ + go-libsql. Project layout, Templ templates, CGO build requirements, air hot-reload.
- **[TypeScript Flavor](docs/typescript.md)** — Hono + JSX + @libsql/client. Hono routing, JSX components, native Lambda adapter.
- **[CDK & Infrastructure](docs/cdk.md)** — Shared AWS CDK stack, flavor-specific Lambda builders, Cognito setup, CloudFront, deployment.
- **[Graph Database](docs/graph-database.md)** — The SimpleGraph pattern, nodes/edges schema, adding entities, traversal queries.
- **[Authentication](docs/authentication.md)** — Cognito OAuth2 flow, JWT/JWKS validation, multi-tenancy via groups, adding to a new flavor.

## Repository Structure

```
crud-creator/
├── .claude/                # Claude Code project context and rules
├── cdk/                    # Shared AWS CDK (always TypeScript)
│   ├── lib/stacks/app/     # Main stack (flavor-aware)
│   ├── lib/constructs/     # Lambda builders (Rust, Go, Node)
│   └── lib/config/         # Per-environment config
├── shared/                 # Assets shared across all flavors
│   ├── emails/             # Cognito email templates
│   ├── cognito/            # Login branding + logo
│   ├── assets/             # TailwindCSS source
│   └── scripts/            # Alpine.js TypeScript source
├── docs/                   # Detailed documentation
├── rust/                   # Rust: Axum + Maud + libsql
├── go/                     # Go: Chi + Templ + go-libsql
└── typescript/             # TypeScript: Hono + JSX + @libsql/client
```

## Choosing a Flavor

**Rust** — Best for performance-critical applications. Compile-time HTML safety with Maud. Smallest Lambda cold starts. Steepest learning curve.

**Go** — Best balance of simplicity and performance. Templ gives type-safe templates that compile to Go. Great stdlib. Note: `go-libsql` requires CGO, which means Lambda builds need Docker for glibc-compatible compilation.

**TypeScript** — Fastest development velocity. Hono's JSX feels familiar to React developers. Largest ecosystem. Native Lambda support (no Web Adapter layer needed).

## Claude Code Skills

This project includes custom [Claude Code](https://claude.ai/claude-code) skills for common development workflows:

| Command | Description |
|---------|-------------|
| `/run-flavor <flavor>` | Build and start a flavor's dev server, validate it works |
| `/add-entity <Name> [flavor]` | Scaffold a new CRUD entity following the Item pattern |
| `/build-assets [flavor]` | Compile shared CSS/JS into a flavor's `assets/` directory |
| `/fix-flavor <flavor>` | Build a flavor, auto-fix errors until it compiles clean |
| `/deploy [env]` | Deploy to AWS via CDK (delegates to `cdk-deployer` agent) |
| `/update-deps <target>` | Update dependencies, audit vulnerabilities, verify build |

Flavor values: `rust`, `go`, `typescript`. Target values for `/update-deps`: `rust`, `go`, `typescript`, `cdk`, `all`. Skills are defined in [`.claude/skills/`](.claude/skills/).

## After Cloning

1. Delete the flavor directories you won't use
2. Update `cdk/lib/config/environments/dev.ts` with your app name, domain, and flavor
3. Find-and-replace "crud-creator" with your project name
4. Replace `shared/cognito/logo.svg` with your logo
5. Update email templates in `shared/emails/`
6. Start adding entities in the domain layer

## Architecture

```
Client --> CloudFront --> Lambda (your server on :5173) --> Turso/SQLite
                |
           S3 (/assets/*)

Lambda <-- Cognito (JWT validation)
       <-- Secrets Manager (DB credentials)
       <-- S3 (media uploads via presigned URLs)
```

The custom domain via Route53 is created upfront, which breaks the circular dependency between CloudFront, Lambda Function URL, and Cognito's redirect URIs — enabling single-step deployment.

## Scaling Considerations

This architecture (monolith-on-Lambda + Turso/SQLite) is optimized for **low-to-medium traffic apps** — internal tools, SaaS MVPs, admin panels, content sites. Here's what to expect and when to consider migrating.

### Current Architecture: Lambda + Turso

| | Rust | Go | TypeScript |
|---|---|---|---|
| **Binary size** | ~8-15 MB | ~15-25 MB | ~5-10 MB |
| **Cold start (512MB)** | ~80-150ms | ~100-200ms | ~300-600ms |
| **Warm response** | ~1-5ms | ~1-5ms | ~2-10ms |

Sweet spot: **10-1,000 concurrent users**, ~$1-200/month. Default Lambda concurrency limit is 1,000 (can be raised to 10,000+).

**Bottleneck**: Turso's single-writer model. At ~100+ concurrent writes/sec, expect queuing. Cold starts add ~50-100ms for remote DB connection setup.

### Migration Paths

| Target | What Changes | Cold Start | Write Throughput | Cost at 1K users |
|--------|-------------|------------|------------------|-------------------|
| **Lambda + RDS** | Swap libsql for Postgres driver. Add RDS Proxy for connection pooling. | +50-100ms (VPC) | ~1,000-5,000 w/s | ~$50-150/mo |
| **Lambda + DynamoDB** | Replace SimpleGraph with single-table design. Lose SQL flexibility. | No change | ~10,000+ w/s | ~$20-100/mo |
| **EC2/ECS Fargate** | Remove Lambda adapter, run as regular HTTP server. | None (always-on) | Limited by DB | ~$30-100/mo (Fargate) |
| **Fargate + RDS** | Best of both: no cold starts, full SQL, connection pooling. | None | ~5,000+ w/s | ~$80-200/mo |

### When to Migrate

| Signal | Recommendation |
|--------|---------------|
| Cold starts matter (p99 latency SLA) | Enable **provisioned concurrency** first ($$$), then consider Fargate |
| Write-heavy (>100 w/s sustained) | Move to **RDS Postgres** or **DynamoDB** |
| >10,000 concurrent users | Move to **Fargate + RDS** |
| Need WebSockets / streaming | Move to **Fargate** or **API Gateway WebSocket** |
| Binary > 50MB (many entities) | Split into microservices or move to Fargate |

The service layer (CRUD operations) is decoupled from the framework — swap the DB adapter and deployment target without rewriting business logic. The graph DB pattern (`nodes`/`edges` tables) ports directly to Postgres with JSONB columns.

### Database Alternatives

The graph DB pattern (`nodes`/`edges` + JSONB) is database-agnostic. Any database with JSON support can run it.

**Drop-in replacements** (same schema, swap the driver):

| Database | Migration Effort | Write Throughput | Best For |
|----------|-----------------|------------------|----------|
| **Neon** | Low — driver swap | 1K-5K w/s | Serverless Postgres, scales to zero, no VPC needed |
| **Supabase** | Low (DB) / High (+ auth) | 1K-5K w/s | Replace both Turso and Cognito in one move |
| **CockroachDB** | Low — Postgres-compatible | 2K-10K w/s | Multi-region, globally distributed writes |

**Requires data model redesign:**

| Database | Migration Effort | Write Throughput | Best For |
|----------|-----------------|------------------|----------|
| **SurrealDB** | Medium — native graph | 500-2K w/s | Our `nodes`/`edges` pattern becomes first-class (`RELATE`, `->`, `<-`) |
| **DynamoDB** | High — single-table design | 10K+ w/s | Massive scale, pay-per-request, no SQL |

For Postgres-based options (Neon, Supabase, CockroachDB), the migration is ~200 lines per flavor: rewrite the Repository implementation, change `json_extract` → `->>` and `json_set` → `jsonb_set`. Schema stays identical.

## License

MIT

## Attribution

If you build something with crud-creator, a mention would be appreciated! Something like:

> Built with [crud-creator](https://github.com/luiscarlosjayk/crud-creator) by [Luis Carlos Osorio Jayk](https://github.com/luiscarlosjayk)

This is not a license requirement — just a friendly ask.
