# Quick Start Guide - Go CRUD Creator

Get up and running in 5 minutes.

## 1. Install Dependencies

```bash
cd go

# Install templ CLI (one-time)
go install github.com/a-h/templ/cmd/templ@latest

# Generate template code
templ generate
```

## 2. Configure Environment

```bash
# Copy example config
cp .env.example .env

# For local development, the defaults work:
# - AUTH_DISABLED=true (no Cognito needed)
# - DATABASE_URL=file:./app.db (local SQLite)
# - PORT=5173
```

## 3. Start Development Server

```bash
go run ./cmd/server
```

Or with hot-reload (requires air):
```bash
go install github.com/cosmtrek/air@latest  # one-time
air
```

The server will:
- Start on http://localhost:5173
- Auto-reload on code changes (via air)
- Generate Templ templates on save
- Show debug logs

## 4. Test the Application

Open http://localhost:5173 in your browser. You should see:
1. Landing page with feature cards
2. Navigate to `/items` — the mock user is injected automatically (AUTH_DISABLED=true)
3. Create, edit, and delete items to verify CRUD works

## 5. With Cognito Configuration (Optional)

To enable full authentication:

1. Set `AUTH_DISABLED=false` in `.env`
2. Set up Cognito User Pool in AWS
3. Create OAuth app client with:
   - Redirect URI: `http://localhost:5173/auth/callback`
4. Update `.env`:
   ```
   COGNITO_REGION=us-east-1
   COGNITO_DOMAIN=your-domain
   COGNITO_CLIENT_ID=your-id
   COGNITO_CLIENT_SECRET=your-secret
   ```
5. Restart server

## Project Commands

```bash
# Development
air                    # Hot-reload server
templ generate         # Generate Templ files

# Building
go test ./...          # Run tests
go vet ./...           # Check code quality

# Lambda
CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server
```

## File Structure Overview

```
cmd/server/main.go              # Entry point
internal/
  auth/                         # Cognito & JWT
  db/                           # Database layer
  domain/entities/              # Data models
  domain/services/              # Business logic
  routes/                       # HTTP handlers
  server/                       # Router setup
templates/                      # HTML views
  layout/                       # Page shells
  pages/                        # Full pages
  components/                   # Reusable UI
```

## Common Tasks

### Add a New Entity Type

1. Create entity in `internal/domain/entities/myentity.go`
2. Implement `Kind()`, `Body()` methods
3. Create service in `internal/domain/services/myentity_service.go`
4. Add routes in `internal/routes/myentity_*.go`
5. Create templates in `templates/pages/myentity_*.templ`

### Database Queries

Use the `Repository` which implements `SimpleGraph`:

```go
// Get item
item, err := repo.GetNodeByID(ctx, id, "item")

// List items
items, err := repo.ListNodes(ctx, "item")

// Insert
id, err := repo.InsertNode(ctx, &entities.CreateItem{...})

// Update
err := repo.UpdateNodeBody(ctx, id, map[string]interface{}{...})

// Delete
err := repo.DeleteNodeByID(ctx, id)
```

### Render HTML with Templ

```go
// In handler:
w.Header().Set("Content-Type", "text/html")
pages.ItemList(items).Render(r.Context(), w)

// In template:
templ ItemList(items []*entities.Item) {
  <!DOCTYPE html>
  <html>
    // ...
  </html>
}
```

## Debugging

### Enable Debug Logging

Set `LOG_LEVEL=debug` in `.env` to see detailed logs.

### Database Issues

- SQLite database: `./app.db` (can be deleted and recreated)
- Schema auto-initialized on startup
- Check migration in `Repository.migrate()`

### Template Errors

If Templ templates don't compile:

```bash
# Regenerate templates
templ generate

# Check for syntax errors in .templ files
# Templ errors will show in server logs
```

## Deployment

### Local Production Mode

```bash
APP_ENV=prod PORT=5173 ./tmp/main
```

### AWS Lambda

```bash
CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server
# Creates ./bootstrap binary
# Deploy to Lambda with AWS Lambda Web Adapter layer
```

## Troubleshooting

**"air: command not found"**
```bash
go install github.com/cosmtrek/air@latest
```

**"templ: command not found"**
```bash
go install github.com/a-h/templ/cmd/templ@latest
```

**Templates not updating**
```bash
templ generate
# Restart dev server
```

**Database errors**
```bash
# Delete and recreate
rm app.db
# Schema will be recreated on next startup
```
