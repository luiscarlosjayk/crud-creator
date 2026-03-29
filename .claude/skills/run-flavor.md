---
description: Build and start a flavor's dev server, validate it works via health check and browser screenshot
user-invocable: true
argument-description: "<flavor> — one of: rust, go, typescript"
---

# Run Flavor

You are starting the local dev server for a specific flavor of the crud-creator monorepo.

## Arguments

The user provides `$ARGUMENTS` which should be a single flavor: `rust`, `go`, or `typescript`.

If the argument is missing or invalid, ask the user to provide one of: `rust`, `go`, `typescript`.

## Steps

### 1. Validate flavor

Parse the flavor from `$ARGUMENTS`. It must be exactly one of: `rust`, `go`, `typescript`.

### 2. Ensure .env exists

Check if `{flavor}/.env` exists. If not, copy from `{flavor}/.env.example`:
```
cp {flavor}/.env.example {flavor}/.env
```

### 3. Build and start the dev server

Run the appropriate command based on flavor. Start the server in the background so you can validate it:

- **Rust**: `cd rust && cargo run --bin website`
- **Go**: `cd go && templ generate && CGO_ENABLED=1 go run ./cmd/server`
- **TypeScript**: `cd typescript && npm install && npm run dev`

The server listens on port **5173** for all flavors.

Wait for the server to be ready (check logs for "listening" or similar).

### 4. Validate health endpoint

```
curl -s -o /dev/null -w "%{http_code}" http://localhost:5173/health
```

Expect HTTP 200.

### 5. Validate landing page

Use preview tools to take a screenshot of `http://localhost:5173/` and show it to the user. If preview tools are not available, curl the landing page and verify it returns HTML with `content-type: text/html`.

### 6. Report

Tell the user:
- Whether the server started successfully
- Health check result
- Show the screenshot or confirm HTML was returned
- The URL: http://localhost:5173

If anything failed, show the error output and suggest fixes.
