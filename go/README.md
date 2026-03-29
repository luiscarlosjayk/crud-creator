# CRUD Creator - Go Flavor

A complete, production-ready Go starter kit for building CRUD applications with Chi router, Templ templating, Turso/SQLite database, Cognito authentication, and AWS Lambda deployment support.

## Architecture

```
go/
├── cmd/server/           # Entry point
├── internal/
│   ├── auth/            # JWT validation, Cognito integration
│   ├── db/              # Database layer (SimpleGraph pattern)
│   ├── domain/          # Business logic (entities & services)
│   │   ├── entities/    # Data models
│   │   └── services/    # Business logic (CRUD operations)
│   ├── routes/          # HTTP handlers
│   └── server/          # Router setup & middleware
└── templates/           # Templ HTML templates
    ├── layout/          # Page shells
    ├── pages/           # Full pages
    └── components/      # Reusable components
```

## Stack

- **Router**: Chi v5 (lightweight, composable)
- **Templating**: Templ (type-safe HTML)
- **Database**: go-libsql (supports Turso & local SQLite)
- **Auth**: Cognito + golang-jwt (optional via AUTH_DISABLED)
- **Styling**: Tailwind CSS v4
- **Deployment**: AWS Lambda Web Adapter + Function URL

## Getting Started

### Prerequisites
- Go 1.23+
- Templ CLI: `go install github.com/a-h/templ/cmd/templ@latest`
- Air (hot-reload): `go install github.com/cosmtrek/air@latest`

### Local Setup

```bash
cd go
cp .env.example .env       # AUTH_DISABLED=true by default
templ generate             # Generate template code
go run ./cmd/server        # http://localhost:5173
```

No AWS credentials needed — `AUTH_DISABLED=true` injects a mock user for all protected routes.

For hot-reload development, use `air` instead of `go run`:
```bash
air                        # Watches .go and .templ files, auto-restarts
```

### Environment Variables

```bash
# Environment
APP_ENV=local                    # local, dev, or prod
LOG_LEVEL=debug                  # debug or info

# Auth (set AUTH_DISABLED=true to skip Cognito entirely)
AUTH_DISABLED=true

# Database
DATABASE_URL=file:./app.db       # Local SQLite
TURSO_DATABASE_URL=              # Remote Turso (prod)
TURSO_API_TOKEN=                 # Turso auth token

# Cognito (required when AUTH_DISABLED is not true)
COGNITO_REGION=us-east-1
COGNITO_DOMAIN=your-domain
COGNITO_CLIENT_ID=your-client-id
COGNITO_CLIENT_SECRET=your-secret
COGNITO_REDIRECT_URI=http://localhost:5173/auth/callback

# Server
PORT=5173
```

## Development Commands

```bash
# Hot reload development server
air

# Generate Templ files
templ generate

# Build Tailwind CSS
tailwindcss -m -i ../shared/assets/input.css -o ./assets/styles.css

# Build TypeScript
tsdown ../shared/scripts/input.ts --out-dir ./assets --format iife --target es2020 --platform browser

# Run tests
go test ./...

# Check code quality
go vet ./...

# Build for AWS Lambda
CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server
```

## Project Structure

### Database Layer (`internal/db/`)
Implements a simple graph database pattern on SQLite:
- **nodes**: Store all entities as JSON
- **edges**: Store relationships between entities
- **Repository**: Implements `SimpleGraph` trait with CRUD + graph traversal

### Domain Layer (`internal/domain/`)
Business logic organized by entity:
- **Entities**: Data models matching database schema
- **Services**: CRUD operations and business logic

### Routes (`internal/routes/`)
HTTP handlers for each endpoint:
- Auth (login, callback, logout)
- Items (CRUD operations)
- Landing & health checks

### Templates (`templates/`)
Type-safe HTML rendering with Templ:
- **Layout**: Dashboard shell with sidebar navigation
- **Pages**: Full page components (list, detail, form)
- **Components**: Reusable UI elements

### Authentication (`internal/auth/`)
Cognito + JWT integration:
- **Middleware**: Validates JWT from cookies (bypassed when AUTH_DISABLED=true)
- **JWKS Cache**: Caches public keys with auto-refresh
- **Claims**: Strongly-typed JWT claims
- **OrgContext**: Organization scope for requests

## API Routes

### Auth
- `GET /auth/login` - Initiates OAuth flow
- `GET /auth/callback` - OAuth callback handler
- `GET /auth/logout` - Clears session

### Items (CRUD)
- `GET /items` - List items
- `GET /items/new` - Show create form
- `POST /items` - Create item
- `GET /items/{id}` - View item
- `GET /items/{id}/edit` - Show edit form
- `PUT /items/{id}` - Update item
- `DELETE /items/{id}` - Delete item

### Utility
- `GET /` - Landing page
- `GET /health` - Health check

## Database Schema

### Nodes Table
```sql
CREATE TABLE nodes (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  kind TEXT NOT NULL,           -- entity type (item, organization, etc.)
  body TEXT NOT NULL,            -- JSON data
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
```

### Edges Table
```sql
CREATE TABLE edges (
  kind TEXT NOT NULL,            -- edge type
  source_id INTEGER NOT NULL,
  target_id INTEGER NOT NULL,
  properties TEXT,               -- JSON properties
  created_at TEXT NOT NULL,
  PRIMARY KEY (kind, source_id, target_id)
);
```

## Security

- JWT tokens validated against Cognito JWKS
- JWKS cached with automatic refresh on unknown key ID
- Tokens stored in secure, HttpOnly cookies
- State parameter for OAuth CSRF protection
- Organization-scoped queries prevent data leakage

## Deployment

### AWS Lambda

1. Build the bootstrap binary:
```bash
CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server
```

2. Create Lambda function with:
- Runtime: Custom runtime
- Architecture: ARM64
- Layer: AWS Lambda Web Adapter
- Environment: Set APP_ENV=prod and secrets from Secrets Manager

3. Create Function URL with CORS (no auth)

4. The Lambda Web Adapter will proxy HTTP requests to the Go server on port 5173

### Local Production-like

```bash
APP_ENV=prod PORT=5173 ./bootstrap
```

## Testing

```bash
go test ./...
```

Example test structure:
```go
func TestItemService(t *testing.T) {
  // Setup repository
  // Call service methods
  // Assert results
}
```

## License

MIT
