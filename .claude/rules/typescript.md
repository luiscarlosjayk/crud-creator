---
description: Rules for working with the TypeScript flavor of crud-creator
globs: ["typescript/**"]
---

# TypeScript Flavor Rules

## Framework
- Uses **Hono** (`hono`) for HTTP routing
- JSX configured with `jsxImportSource: "hono/jsx"` in tsconfig.json
- Server-side rendering via `c.html(<Component />)`

## Lambda Deployment
- Hono has **native Lambda support** via `handle()` from `hono/aws-lambda`
- NO Lambda Web Adapter layer needed (unlike Rust and Go)
- Local dev uses `@hono/node-server` with `serve()`
- Lambda detection: `process.env.AWS_LAMBDA_FUNCTION_NAME`

## Database
- Uses **@libsql/client** for Turso/SQLite
- Repository class implements SimpleGraph interface from `src/db/types.ts`
- Supports both local file (`file:./app.db`) and remote Turso (`libsql://...`)

## Auth
- JWT/JWKS validation via **jose** library (NOT the `jsonwebtoken` npm package)
- Uses `createRemoteJWKSet` for JWKS fetching
- Middleware sets values via `c.set('userClaims', claims)`, reads via `c.get('userClaims')`
- `AUTH_DISABLED=true` env var bypasses Cognito — middleware injects mock claims (sub: "local-dev-user", org: "default")
- Public paths use exact match for `/` and `/health`, prefix match for `/auth/` and `/assets/`

## JSX
- Components are `FC` types from `hono/jsx`
- Use `class` (not `className`) — Hono JSX supports both
- Props passed directly, no hooks (server-side only)
- Layouts accept `children` prop
- Files containing JSX must use `.tsx` extension (not `.ts`)

## Local Development
```bash
cp .env.example .env    # AUTH_DISABLED=true by default
npm install             # Install dependencies
npm run dev             # http://localhost:5173
npm run check           # Type-check (tsc --noEmit)
npm test                # Run tests
```

## Package Management
- ESM module (`"type": "module"` in package.json)
- Dev server uses Node.js native `--env-file=.env` flag (no dotenv dependency)
- Dev command: `node --env-file=.env --import tsx/esm --watch src/index.tsx`
- Testing: `vitest`
- Type-checking: `tsc --noEmit`
