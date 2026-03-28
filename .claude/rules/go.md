---
description: Rules for working with the Go flavor of crud-creator
globs: ["go/**"]
---

# Go Flavor Rules

## Framework
- Uses **Chi v5** (`github.com/go-chi/chi/v5`) for HTTP routing
- Standard Go project layout: `cmd/`, `internal/`, `templates/`
- Middleware follows Chi's `func(next http.Handler) http.Handler` pattern

## Templating
- Uses **Templ** (`github.com/a-h/templ`) for type-safe HTML templates
- `.templ` files live in `templates/` directory
- Must run `templ generate` before `go build` (generates `*_templ.go` files)
- Air config auto-runs templ generate on changes

## Database
- Uses **go-libsql** (`github.com/tursodatabase/go-libsql`) — requires CGO_ENABLED=1
- Uses standard `database/sql` interface
- Repository implements the SimpleGraph interface defined in `internal/db/traits.go`

## Auth
- JWT validation via **golang-jwt/jwt/v5**
- UserClaims and OrgContext stored in request context via `context.WithValue`
- Helper functions to extract from context: `auth.GetUserClaims(ctx)`, `auth.GetOrgContext(ctx)`
- `AUTH_DISABLED=true` env var bypasses Cognito — middleware injects mock claims (sub: "local-dev-user", org: "default")
- Public paths use exact match for `/` and `/health`, prefix match for `/auth/` and `/assets/`

## Local Development
```bash
cp .env.example .env                                    # AUTH_DISABLED=true by default
go install github.com/a-h/templ/cmd/templ@latest        # One-time: install templ CLI
templ generate                                          # Generate template code
air                                                     # Hot-reload on http://localhost:5173
```

Or without air: `templ generate && go run ./cmd/server`

## Build
- CGO_ENABLED=1 is required for compilation (go-libsql uses CGO)
- Lambda build: `CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server`
- CDK handles Docker-based cross-compilation for Lambda ARM64

## Hot Reload
- Uses **air** (`github.com/air-verse/air`) — config in `air.toml`
- Air watches .go and .templ files, runs templ generate + go build

## Environment
- Uses **godotenv** (`github.com/joho/godotenv`) for .env loading
- Environment variable: `APP_ENV`
- Logging via `log/slog` (standard library)
