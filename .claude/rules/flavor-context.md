---
description: Auto-detect flavor context and apply flavor-specific patterns
globs: ["rust/**", "go/**", "typescript/**"]
---

# Flavor-Aware Context

When working within a specific flavor directory, focus on that flavor's patterns and conventions. Avoid loading irrelevant flavor details into context.

## Flavor Detection

Determine the active flavor from the file paths being edited:
- `rust/**` → Rust flavor (Axum + Maud + libsql)
- `go/**` → Go flavor (Chi + Templ + go-libsql)
- `typescript/**` → TypeScript flavor (Hono + JSX + @libsql/client)

When working across multiple flavors simultaneously (e.g., `/sync-flavors`, `/add-entity` for all), load all relevant contexts.

## Cross-Flavor Consistency Checks

When modifying entity logic, auth flow, or UI in one flavor, verify the same pattern exists in the other two. Key areas that must stay in sync:

1. **Entity fields** — same struct fields, same JSON keys, same status values
2. **Route paths** — identical URL patterns across flavors
3. **Auth behavior** — same public paths, same claim extraction, same org isolation
4. **Display name** — same fallback chain: email > username > cognito_username > sub
5. **Form fields** — same inputs, same validation, same defaults
6. **Nav menu** — same links in same order

## Flavor-Specific Conventions

### File Naming
| Concept | Rust | Go | TypeScript |
|---------|------|----|------------|
| Entity def | `entities/{entity}.rs` | `entities/{entity}.go` | `entities/{entity}.ts` |
| Service | `services/{entity}_service.rs` | `services/{entity}_service.go` | `services/{entity}-service.ts` |
| Routes | `routes/{entity}/mod.rs` + per-handler files | `routes/{entity}_*.go` (one file per handler) | `routes/{entity}/index.tsx` (all in one) |
| Pages | `html/pages/{entity}/*.rs` | `templates/pages/{entity}_*.templ` | `views/pages/{entity}/*.tsx` |
| Components | `html/components/{entity}/*.rs` | `templates/components/{entity}_*.templ` | `views/components/{entity}/*.tsx` |

### Module Registration
| Flavor | How to register a new entity |
|--------|------------------------------|
| Rust | Add `pub mod` in `entities/mod.rs`, `services/mod.rs`, `routes/mod.rs`, `pages/mod.rs`, `components/mod.rs`; merge routes in `main.rs` |
| Go | Register routes in `server/server.go`; no module system — just import the package |
| TypeScript | Import and `.route()` in `index.tsx` |

### Build Verification
| Flavor | Check command |
|--------|---------------|
| Rust | `cargo check` (or `cargo build`) |
| Go | `templ generate && go build ./cmd/server` |
| TypeScript | `npx tsc --noEmit` |
