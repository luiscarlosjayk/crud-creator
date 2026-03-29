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
- Helper functions to extract from context: `auth.UserClaimsFromContext(ctx)`, `auth.OrgContextFromContext(ctx)`
- `UserClaims.DisplayName()` method — fallback chain: email > preferred_username > name > sub
- Middleware auto-creates organizations when Cognito group has no matching org in DB
- Cookie-based auth: access_token, id_token, refresh_token set on OAuth callback
- `AUTH_DISABLED=true` env var bypasses Cognito — middleware injects mock claims (sub: "local-dev-user", org: "default")
- Public paths use exact match for `/` and `/health`, prefix match for `/auth/` and `/assets/`

## Secrets Manager (Lambda)
- Lambda reads DB credentials from AWS Secrets Manager via `DB_SECRET_NAME` env var
- Secret JSON fields: `db_url`, `db_token`
- Uses `github.com/aws/aws-sdk-go-v2` for Secrets Manager access
- Local dev uses `DATABASE_URL=file:./app.db` (no Secrets Manager needed)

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
- CDK handles Docker-based compilation via `go-bundling.Dockerfile` (Amazon Linux 2023 base)
- **Critical**: go-libsql CGO links dynamically against glibc. The build image glibc version must match the Lambda runtime glibc. Amazon Linux 2023 (glibc 2.34) is used for both build and runtime (`PROVIDED_AL2023`). Do NOT use Debian/Ubuntu-based build images — their glibc is too new for Lambda.

## Cognito Domain
- `COGNITO_DOMAIN` env var contains the full URL including `https://` (e.g., `https://auth.example.com`)
- Do NOT construct Cognito URLs by appending `.auth.{region}.amazoncognito.com` — use the domain as-is
- CDK sets this via `cognitoDomain.baseUrl()` which returns the full URL

## Hot Reload
- Uses **air** (`github.com/air-verse/air`) — config in `air.toml`
- Air watches .go and .templ files, runs templ generate + go build

## Environment
- Uses **godotenv** (`github.com/joho/godotenv`) for .env loading
- Environment variable: `APP_ENV`
- Logging via `log/slog` (standard library)
