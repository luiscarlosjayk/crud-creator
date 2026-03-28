# Go Flavor Guide

This guide covers the Go flavor of crud-creator: a Chi web server with Templ HTML templating, go-libsql (Turso) graph database, and multi-tenancy via Cognito.

## Overview

The Go flavor uses:

- **Chi v5** — Lightweight HTTP router (net/http compatible)
- **Templ** — Type-safe HTML templating language compiled to Go code
- **go-libsql** — Turso client for SQLite (supports local + remote)
- **golang-jwt** — JWT parsing and validation
- **air** — File watcher for hot-reload development
- Standard library for most dependencies (no heavy frameworks)

The project uses a standard Go layout:
- `cmd/server/` — Application entry point
- `internal/db/` — Graph database repository
- `internal/domain/` — Business logic (entities and services)
- `internal/auth/` — Cognito middleware and JWT validation
- `internal/routes/` — Route handlers
- `templates/` — Templ template files (.templ → generated .go)

## Prerequisites

Install the following before starting:

```bash
# Go 1.23+ (https://golang.org/dl)
go version

# Templ CLI (for template code generation)
go install github.com/a-h/templ/cmd/templ@latest

# Air (file watcher for hot-reload, like bacon for Go)
go install github.com/cosmtrek/air@latest

# TailwindCSS CLI
npm install -D tailwindcss
# Or standalone binary: https://tailwindcss.com/blog/standalone-cli

# tsdown (TypeScript to IIFE bundle)
npm install -g @puretech/tsdown

# CGO requirement (for go-libsql)
# On macOS: Install Xcode Command Line Tools
# xcode-select --install
#
# On Linux (Debian/Ubuntu):
# sudo apt-get install build-essential
#
# On Windows: Install MinGW or MSVC (complex; Docker build recommended for Lambda)
```

## Project Structure

```
go/
├── go.mod                        # Go module definition
├── go.sum                        # Dependency checksums
├── air.toml                      # Air (hot-reload) config
├── .env.example                  # Environment template
│
├── cmd/
│   └── server/
│       └── main.go               # Entry point: initialize DB, start server
│
├── internal/                     # Private packages (not importable from outside)
│   │
│   ├── db/                       # ── Graph Database Layer ──
│   │   ├── repository.go         # Repository: CRUD + graph traversal
│   │   ├── errors.go            # Custom error types
│   │   ├── types.go             # Common types (Node, Edge, SimpleGraph)
│   │   └── migrations.go        # Database schema setup
│   │
│   ├── domain/                   # ── Business Logic ──
│   │   ├── entities/
│   │   │   ├── item.go          # Item entity (Node interface)
│   │   │   ├── organization.go  # Organization entity
│   │   │   └── edges.go         # Edge types (HasItem, HasTask)
│   │   └── services/
│   │       ├── item_service.go      # ItemService with CRUD methods
│   │       └── organization_service.go
│   │
│   ├── server/                   # ── HTTP Server Setup ──
│   │   ├── server.go            # Chi router and middleware setup
│   │   ├── state.go             # AppState struct
│   │   └── environment.go       # Config from .env
│   │
│   ├── auth/                     # ── Authentication & Middleware ──
│   │   ├── cognito.go           # CognitoSettings and JWT settings
│   │   ├── middleware.go        # Auth middleware using chi.Router
│   │   ├── claims.go            # UserClaims struct
│   │   ├── jwks.go              # JWKS fetching & caching
│   │   ├── org_context.go       # OrgContext from groups
│   │   └── errors.go
│   │
│   └── routes/                   # ── Route Handlers ──
│       ├── auth.go              # /auth/login, /auth/callback, /auth/logout
│       ├── health.go            # GET /health
│       ├── dashboard.go         # GET / (dashboard page)
│       └── item/
│           ├── list.go          # GET /item → list all items
│           ├── get.go           # GET /item/{id} → detail page
│           ├── create.go        # GET/POST /item/new → create form + handler
│           ├── update.go        # POST /item/{id} → update handler
│           └── delete.go        # POST /item/{id}/delete → delete handler
│
├── templates/                    # ── Templ Files (→ generated .go) ──
│   ├── layout/
│   │   ├── dashboard.templ      # DashboardLayout wrapper
│   │   ├── head.templ           # <head> with styles, Alpine.js
│   │   └── script.templ         # <script> tag
│   ├── pages/
│   │   ├── landing.templ
│   │   ├── dashboard.templ
│   │   └── item/
│   │       ├── list.templ
│   │       ├── detail.templ
│   │       └── form.templ
│   └── components/
│       ├── nav_menu.templ
│       └── item/
│           ├── card.templ
│           └── form_fields.templ
│
├── assets/                       # ── Compiled Output ──
│   ├── styles.css
│   └── input.iife.js
│
└── scripts/
    └── input.ts                  # Alpine.js interactions
```

## Getting Started (Local)

```bash
cd go
cp .env.example .env                                    # AUTH_DISABLED=true by default
go install github.com/a-h/templ/cmd/templ@latest        # One-time: install templ CLI
templ generate                                          # Generate template code from .templ files
go run ./cmd/server                                     # http://localhost:5173
```

The `.env.example` ships with `AUTH_DISABLED=true`, which injects a mock user for all protected routes — no Cognito setup needed. To use real auth, set `AUTH_DISABLED=false` and fill in the `COGNITO_*` variables.

## Development Commands

All commands run from the `go/` directory (where `go.mod` is).

### Hot-Reload Development

```bash
# Start the server with hot-reload (recommended)
air
```

This watches `.go` and `.templ` files and restarts the server on changes. The site is served at `http://localhost:5173`.

### Generating Templ Code

Templ files (`.templ`) are compiled to `.go` source before the Go compiler runs:

```bash
# Generate Go code from all .templ files
templ generate

# Watch mode (auto-generate on save)
templ generate --watch

# Air config includes this automatically, so `air` handles it
```

### CSS & JavaScript

```bash
# Rebuild TailwindCSS
tailwindcss -m -i ../shared/assets/input.css -o ./assets/styles.css

# Build TypeScript to IIFE bundle
tsdown ../shared/scripts/input.ts --out-dir ./assets --format iife --target es2020 --platform browser
```

### Testing

```bash
# Run all tests
go test ./...

# Run specific package tests
go test ./internal/domain/services/...

# Verbose output
go test -v ./...

# With coverage
go test -cover ./...
```

### Linting and Type Checking

```bash
# Format all files
go fmt ./...

# Lint with staticcheck (optional; install: go install honnef.co/go/tools/cmd/staticcheck@latest)
staticcheck ./...

# Vet (built-in)
go vet ./...
```

### Building for Lambda

```bash
# Cross-compile for Lambda ARM64 (requires CGO)
CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server
```

## Adding a New Entity

Follow this guide to add a new entity (e.g., "Task").

### 1. Create the Entity

In `internal/domain/entities/task.go`:

```go
package entities

// Task represents a task item
type Task struct {
    ID             uint64 `json:"id"`
    Title          string `json:"title"`
    AssignedTo     string `json:"assigned_to"`
    OrganizationID uint64 `json:"organization_id"`
    CreatedAt      string `json:"created_at"`
    UpdatedAt      string `json:"updated_at"`
}

// Kind implements the Node interface
func (t *Task) Kind() string {
    return "task"
}

// ID implements the Node interface
func (t *Task) ID() uint64 {
    return t.ID
}

// Body implements the Node interface
func (t *Task) Body() map[string]interface{} {
    return map[string]interface{}{
        "title":              t.Title,
        "assigned_to":        t.AssignedTo,
        "organization_id":    t.OrganizationID,
        "created_at":         t.CreatedAt,
        "updated_at":         t.UpdatedAt,
    }
}

// CreateTask for insertion (no ID)
type CreateTask struct {
    Title          string
    AssignedTo     string
    OrganizationID uint64
}

// Kind implements the CreateNode interface
func (ct *CreateTask) Kind() string {
    return "task"
}

// Body implements the CreateNode interface
func (ct *CreateTask) Body() map[string]interface{} {
    return map[string]interface{}{
        "title":              ct.Title,
        "assigned_to":        ct.AssignedTo,
        "organization_id":    ct.OrganizationID,
    }
}

// HasTask edge: Organization --has_task--> Task
type HasTask struct {
    OrganizationID uint64
    TaskID         uint64
}

// Kind implements the Edge interface
func (ht *HasTask) Kind() string {
    return "has_task"
}

// SourceID implements the Edge interface
func (ht *HasTask) SourceID() uint64 {
    return ht.OrganizationID
}

// TargetID implements the Edge interface
func (ht *HasTask) TargetID() uint64 {
    return ht.TaskID
}
```

### 2. Create the Service

In `internal/domain/services/task_service.go`:

```go
package services

import (
    "context"
    "fmt"
    "time"

    "myapp/internal/db"
    "myapp/internal/domain/entities"
)

type TaskService struct {
    repo *db.Repository
}

func NewTaskService(repo *db.Repository) *TaskService {
    return &TaskService{repo: repo}
}

func (s *TaskService) List(ctx context.Context, orgID uint64) ([]*entities.Task, error) {
    tasks, err := s.repo.GetTargets(ctx, orgID, "has_task", &entities.Task{})
    if err != nil {
        return nil, fmt.Errorf("list tasks: %w", err)
    }
    return tasks.([]*entities.Task), nil
}

func (s *TaskService) Get(ctx context.Context, taskID uint64) (*entities.Task, error) {
    task, err := s.repo.Get(ctx, taskID, &entities.Task{})
    if err != nil {
        return nil, fmt.Errorf("get task: %w", err)
    }
    return task.(*entities.Task), nil
}

func (s *TaskService) Create(ctx context.Context, orgID uint64, title, assignedTo string) (*entities.Task, error) {
    now := time.Now().UTC().Format(time.RFC3339)

    // Insert task node
    create := &entities.CreateTask{
        Title:          title,
        AssignedTo:     assignedTo,
        OrganizationID: orgID,
    }
    task, err := s.repo.Insert(ctx, create, &entities.Task{})
    if err != nil {
        return nil, fmt.Errorf("insert task: %w", err)
    }
    t := task.(*entities.Task)

    // Create edge: Organization --has_task--> Task
    edge := &entities.HasTask{
        OrganizationID: orgID,
        TaskID:         t.ID,
    }
    if err := s.repo.InsertEdge(ctx, edge); err != nil {
        return nil, fmt.Errorf("insert edge: %w", err)
    }

    return t, nil
}

func (s *TaskService) Update(ctx context.Context, taskID uint64, title, assignedTo string) (*entities.Task, error) {
    // Fetch, modify, update in DB
    task, err := s.Get(ctx, taskID)
    if err != nil {
        return nil, err
    }

    task.Title = title
    task.AssignedTo = assignedTo
    task.UpdatedAt = time.Now().UTC().Format(time.RFC3339)

    if err := s.repo.Update(ctx, task); err != nil {
        return nil, fmt.Errorf("update task: %w", err)
    }

    return task, nil
}

func (s *TaskService) Delete(ctx context.Context, taskID uint64) error {
    if err := s.repo.Delete(ctx, taskID); err != nil {
        return fmt.Errorf("delete task: %w", err)
    }
    return nil
}
```

### 3. Create Route Handlers

In `internal/routes/task/list.go`:

```go
package task

import (
    "log"
    "net/http"
    "strconv"

    "myapp/internal/auth"
    "myapp/internal/domain/services"
    "myapp/internal/server"
    "myapp/templates/pages/task"
)

func ListHandler(w http.ResponseWriter, r *http.Request) {
    ctx := r.Context()
    state := r.Context().Value("app_state").(*server.AppState)
    orgCtx := auth.OrgContextFromRequest(r)

    svc := services.NewTaskService(state.Repo)
    tasks, err := svc.List(ctx, orgCtx.OrgID)
    if err != nil {
        log.Printf("list tasks: %v", err)
        http.Error(w, "Internal error", http.StatusInternalServerError)
        return
    }

    w.Header().Set("Content-Type", "text/html")
    task.List(tasks).Render(ctx, w)
}
```

In `internal/routes/task/routes.go`:

```go
package task

import "github.com/go-chi/chi/v5"

func Routes(r chi.Router) {
    r.Get("/", ListHandler)
    r.Get("/new", CreateFormHandler)
    r.Post("/new", CreateHandler)
    r.Get("/{id}", GetHandler)
    r.Post("/{id}", UpdateHandler)
    r.Post("/{id}/delete", DeleteHandler)
}
```

### 4. Register Routes in server.go

In `internal/server/server.go`:

```go
import (
    "myapp/internal/routes/item"
    "myapp/internal/routes/task"
)

func NewServer(state *AppState) *chi.Mux {
    r := chi.NewRouter()

    // Public routes
    r.Get("/health", healthHandler)

    // Protected routes (behind auth middleware)
    r.Group(func(r chi.Router) {
        r.Use(authMiddleware) // Apply auth middleware
        r.Get("/", dashboardHandler)
        item.Routes(r)
        task.Routes(r)
    })

    return r
}
```

### 5. Create Templ Templates

In `templates/pages/task/list.templ`:

```templ
package task

import "myapp/internal/domain/entities"

templ List(tasks []*entities.Task) {
    @layout.Dashboard("Tasks") {
        <h1>Tasks</h1>
        <a href="/task/new" class="btn">New Task</a>
        <div class="task-list">
            for _, task := range tasks {
                @Card(task)
            }
        </div>
    }
}

templ Card(task *entities.Task) {
    <div class="card">
        <a href={ templ.SafeURL("/task/" + string(rune(task.ID))) }>
            <h3>{ task.Title }</h3>
        </a>
        <p>Assigned to: { task.AssignedTo }</p>
        <a href={ templ.SafeURL("/task/" + string(rune(task.ID)) + "/delete") }>Delete</a>
    </div>
}
```

## Templ Templates

Templ is a type-safe templating language that compiles to Go code.

### Basic Syntax

```templ
package pages

import "myapp/internal/domain/entities"

templ UserCard(user *entities.User) {
    <div class="card">
        <h3>{ user.Name }</h3>
        <p>Email: { user.Email }</p>
    </div>
}
```

After running `templ generate`, this becomes Go code you can call:

```go
func renderUser(w http.ResponseWriter, r *http.Request, user *User) {
    UserCard(user).Render(r.Context(), w)
}
```

### Loops and Conditionals

```templ
templ UserList(users []*User) {
    <ul>
        for _, user := range users {
            <li>{ user.Name }</li>
        }
    </ul>

    if len(users) > 10 {
        <p>Many users</p>
    } else {
        <p>Few users</p>
    }
}
```

### Passing Data Between Templates

```templ
// layout/dashboard.templ
templ Dashboard(title string, content templ.Component) {
    <html>
        @Head(title)
        <body>
            @NavMenu()
            <main>
                @content
            </main>
            @Script()
        </body>
    </html>
}

// pages/task/list.templ
package task

templ List(tasks []*Task) {
    @layout.Dashboard("Tasks") {
        <h1>Tasks</h1>
        for _, task := range tasks {
            <div>{ task.Title }</div>
        }
    }
}
```

The `@content` in Dashboard and the inner HTML block in List show how layout composition works — the layout wraps the page content.

## Chi Middleware

Chi uses standard `net/http` middleware. Auth middleware is a function that wraps handlers:

```go
// auth/middleware.go
func authMiddleware(next http.Handler) http.Handler {
    return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
        token, err := extractTokenFromCookie(r)
        if err != nil {
            http.Redirect(w, r, "/auth/login", http.StatusFound)
            return
        }

        claims, err := validateJWT(token)
        if err != nil {
            http.Redirect(w, r, "/auth/login", http.StatusFound)
            return
        }

        // Store in context for handlers to access
        ctx := r.Context()
        ctx = context.WithValue(ctx, "user_claims", claims)
        ctx = context.WithValue(ctx, "org_context", extractOrgContext(claims))

        next.ServeHTTP(w, r.WithContext(ctx))
    })
}
```

Access in handlers:

```go
func protectedHandler(w http.ResponseWriter, r *http.Request) {
    claims := r.Context().Value("user_claims").(*UserClaims)
    orgCtx := r.Context().Value("org_context").(*OrgContext)

    fmt.Printf("User: %s, Org: %d\n", claims.Sub, orgCtx.OrgID)
}
```

## CGO and go-libsql

The Go flavor uses `github.com/tursodatabase/go-libsql` which requires CGO (C bindings to SQLite).

### Local Development

On macOS/Linux with a C compiler installed, CGO works natively:

```bash
CGO_ENABLED=1 go run ./cmd/server
```

### Lambda ARM64 Build

Compiling for Lambda ARM64 from a macOS or non-Linux machine requires Docker:

```bash
# Docker-based cross-compilation for non-Linux hosts
docker run --rm \
    -v $(pwd):/work \
    -w /work \
    golang:1.23-amazonlinux2023 \
    bash -c "yum install -y gcc && \
             CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server"
```

The CDK `GoLambdaFunctionBuilder` construct handles this automatically.

### Build Flags

| Flag | Value | Purpose |
|------|-------|---------|
| `CGO_ENABLED` | `1` | Enable C bindings (required for go-libsql) |
| `GOOS` | `linux` | Target operating system |
| `GOARCH` | `arm64` | Target architecture (Lambda uses ARM64) |

## Building for Lambda

```bash
# Build a bootstrap binary for Lambda
CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server

# This produces a bootstrap binary in the current directory
# The CDK construct expects this file to be available at build time
```

The CDK construct reads the bootstrap binary and packages it as a Lambda function with the Lambda Web Adapter layer.

## Environment Variables

Copy `.env.example` to `.env`:

```bash
# App
APP_ENV=local
APP_PORT=5173
LOG_LEVEL=debug

# Database
DATABASE_PATH=app.db
# For remote Turso (production):
# DB_SYNC_URL=file:///path?mode=memory
# DB_AUTH_TOKEN=...

# Cognito
COGNITO_USER_POOL_ID=us-east-1_xxx
COGNITO_CLIENT_ID=xxx
COGNITO_CLIENT_SECRET=xxx
COGNITO_DOMAIN=myapp-dev.auth.us-east-1.amazoncognito.com
COGNITO_REDIRECT_URI=http://localhost:5173/auth/callback
COGNITO_LOGOUT_URI=http://localhost:5173
COGNITO_REGION=us-east-1

# AWS (Lambda only)
# DB_SECRET_NAME=...
# MEDIA_BUCKET_NAME=...
```

## Next Steps

1. Copy `.env.example` to `.env` (AUTH_DISABLED=true by default)
2. Run `templ generate && go run ./cmd/server` (or `air` for hot-reload)
3. Visit `http://localhost:5173`
4. Use the "Adding a New Entity" section to extend your domain
5. When ready, set `AUTH_DISABLED=false`, fill in `COGNITO_*` vars, and run `npm run cdk:deploy` from `cdk/`
