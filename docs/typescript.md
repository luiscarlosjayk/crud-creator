# TypeScript Flavor Guide

This guide covers the TypeScript flavor of crud-creator: a Hono web server with JSX templating, @libsql/client for SQLite, and multi-tenancy via Cognito.

## Overview

The TypeScript flavor uses:

- **Hono** — Lightweight web framework with first-class Lambda support
- **Hono JSX** — Server-side JSX for HTML rendering (no client-side React)
- **@libsql/client** — Turso client for SQLite (browser/Node.js compatible)
- **jose** — JWT validation and JWKS handling
- **tsx** — TypeScript runtime for development with hot-reload
- Node.js 22+ for the runtime

This is a single-package TypeScript application (no monorepo), with a clean src/ layout.

## Prerequisites

Install the following before starting:

```bash
# Node.js 22+
node --version

# npm (comes with Node.js)
npm --version

# Install project dependencies
npm install

# TailwindCSS CLI
npm install -D tailwindcss
# Or standalone binary: https://tailwindcss.com/blog/standalone-cli

# tsdown (TypeScript to IIFE bundle)
npm install -g @puretech/tsdown
```

## Project Structure

```
typescript/
├── package.json                  # Dependencies, scripts
├── tsconfig.json                 # TypeScript config
├── .env.example                  # Environment template
│
├── src/
│   │
│   ├── index.tsx                 # Hono app + Lambda handler export
│   │
│   ├── db/                       # ── Graph Database Layer ──
│   │   ├── repository.ts         # Repository: CRUD + graph traversal
│   │   ├── errors.ts            # Custom error types
│   │   ├── types.ts             # Node, Edge, SimpleGraph interfaces
│   │   └── migrations.ts        # Schema setup (runs on first connect)
│   │
│   ├── domain/                   # ── Business Logic ──
│   │   ├── entities/
│   │   │   ├── item.ts          # Item entity (Node interface)
│   │   │   ├── organization.ts  # Organization entity
│   │   │   └── index.ts
│   │   └── services/
│   │       ├── item-service.ts      # ItemService with CRUD methods
│   │       ├── organization-service.ts
│   │       └── index.ts
│   │
│   ├── auth/                     # ── Authentication & Middleware ──
│   │   ├── cognito.ts           # CognitoSettings and JWT settings
│   │   ├── middleware.ts        # Auth middleware for Hono
│   │   ├── claims.ts            # UserClaims type
│   │   ├── jwks.ts              # JWKS fetching & caching
│   │   ├── org-context.ts       # OrgContext from Cognito groups
│   │   └── errors.ts
│   │
│   ├── routes/                   # ── Route Handlers ──
│   │   ├── auth.ts              # /auth/login, /auth/callback, /auth/logout
│   │   ├── health.ts            # GET /health
│   │   ├── dashboard.ts         # GET / (dashboard page)
│   │   └── item/
│   │       ├── index.ts         # Route registration
│   │       ├── list.ts          # GET /item → list all items
│   │       ├── get.ts           # GET /item/:id → detail page
│   │       ├── create.ts        # GET/POST /item/new → create form + handler
│   │       ├── update.ts        # POST /item/:id → update handler
│   │       └── delete.ts        # POST /item/:id/delete → delete handler
│   │
│   ├── views/                    # ── JSX Components ──
│   │   ├── layout/
│   │   │   ├── Dashboard.tsx    # DashboardLayout wrapper component
│   │   │   ├── Head.tsx         # <head> with styles, Alpine.js
│   │   │   └── Script.tsx       # <script> tag
│   │   ├── pages/
│   │   │   ├── Landing.tsx      # Landing page
│   │   │   ├── DashboardPage.tsx # Dashboard page
│   │   │   └── item/
│   │   │       ├── List.tsx     # Item list page
│   │   │       ├── Detail.tsx   # Item detail page
│   │   │       └── Form.tsx     # Create/edit form
│   │   └── components/
│   │       ├── NavMenu.tsx      # Sidebar navigation
│   │       └── item/
│   │           ├── Card.tsx     # Item card component
│   │           └── FormFields.tsx # Form inputs
│   │
│   ├── assets/                   # ── Compiled Output ──
│   │   ├── styles.css
│   │   └── input.iife.js
│   │
│   └── scripts/
│       └── input.ts              # Alpine.js interactions
│
└── dist/                         # Build output (generated)
```

## Getting Started (Local)

```bash
cd typescript
cp .env.example .env    # AUTH_DISABLED=true by default
npm install             # Install dependencies
npm run dev             # http://localhost:5173
```

The `.env.example` ships with `AUTH_DISABLED=true`, which injects a mock user for all protected routes — no Cognito setup needed. To use real auth, set `AUTH_DISABLED=false` and fill in the `COGNITO_*` variables.

## Development Commands

All commands run from the `typescript/` directory (where `package.json` is).

### Hot-Reload Development

```bash
# Start the server with hot-reload
npm run dev
```

This watches TypeScript files and restarts the server on changes. The site is served at `http://localhost:5173`.

### Type Checking

```bash
# Check for type errors (no rebuild)
npm run check

# Or directly
npx tsc --noEmit
```

### CSS & JavaScript

```bash
# Build TailwindCSS
npm run css

# Build TypeScript to IIFE bundle (frontend scripts)
npm run js

# Both at once
npm run build
```

### Testing

```bash
# Run all tests (Vitest)
npm test

# Run specific test file
npm test item-service

# Watch mode
npm test -- --watch
```

### Building for Deployment

```bash
# Build for production
npm run build

# Build and package for Lambda
npm run build-lambda

# This produces dist/ with optimized bundle
```

## Adding a New Entity

Follow this guide to add a new entity (e.g., "Task").

### 1. Create the Entity Types

In `src/domain/entities/task.ts`:

```typescript
export const TASK_KIND = 'task' as const;

export interface Task {
  id: number;
  title: string;
  assigned_to: string;
  organization_id: number;
  created_at: string;
  updated_at: string;
}

export interface CreateTask {
  title: string;
  assigned_to: string;
  organization_id: number;
}

// Edge type for Organization --has_task--> Task
export interface HasTask {
  organization_id: number;
  task_id: number;
}
```

Export in `src/domain/entities/index.ts`:

```typescript
export * from './task';
export * from './item';
export * from './organization';
```

### 2. Create the Service

In `src/domain/services/task-service.ts`:

```typescript
import { Repository } from '../../db/repository';
import { Task, CreateTask, HasTask, TASK_KIND } from '../entities';

export class TaskService {
  constructor(private repo: Repository) {}

  async list(orgId: number): Promise<Task[]> {
    const tasks = await this.repo.getTargets<Task>(orgId, 'has_task');
    return tasks;
  }

  async get(taskId: number): Promise<Task> {
    return this.repo.get<Task>(taskId);
  }

  async create(orgId: number, title: string, assignedTo: string): Promise<Task> {
    const now = new Date().toISOString();

    // Insert task node
    const createTask: CreateTask = {
      title,
      assigned_to: assignedTo,
      organization_id: orgId,
    };

    const task = await this.repo.insert<CreateTask, Task>(TASK_KIND, createTask);

    // Create edge: Organization --has_task--> Task
    const edge: HasTask = {
      organization_id: orgId,
      task_id: task.id,
    };
    await this.repo.insertEdge('has_task', edge.organization_id, edge.task_id);

    return task;
  }

  async update(taskId: number, title: string, assignedTo: string): Promise<Task> {
    const task = await this.get(taskId);
    const updated: Task = {
      ...task,
      title,
      assigned_to: assignedTo,
      updated_at: new Date().toISOString(),
    };
    await this.repo.update(TASK_KIND, updated);
    return updated;
  }

  async delete(taskId: number): Promise<void> {
    await this.repo.delete(TASK_KIND, taskId);
  }
}
```

Export in `src/domain/services/index.ts`:

```typescript
export { TaskService } from './task-service';
export { ItemService } from './item-service';
```

### 3. Create Route Handlers

In `src/routes/task/list.ts`:

```typescript
import { Context } from 'hono';
import { Repository } from '../../db/repository';
import { TaskService } from '../../domain/services';
import TaskListPage from '../../views/pages/item/List';

export async function listTasks(c: Context) {
  const repo = c.get('repo') as Repository;
  const orgContext = c.get('org_context') as { org_id: number };

  const service = new TaskService(repo);
  const tasks = await service.list(orgContext.org_id);

  return c.html(TaskListPage({ tasks }));
}
```

In `src/routes/task/index.ts`:

```typescript
import { Hono } from 'hono';
import * as taskHandlers from './task.js';

export const taskRouter = new Hono();

taskRouter.get('/', taskHandlers.listTasks);
taskRouter.get('/new', taskHandlers.createForm);
taskRouter.post('/new', taskHandlers.create);
taskRouter.get('/:id', taskHandlers.getTask);
taskRouter.post('/:id', taskHandlers.update);
taskRouter.post('/:id/delete', taskHandlers.delete);

export default taskRouter;
```

### 4. Register Routes in index.ts

In `src/index.ts`:

```typescript
import { Hono } from 'hono';
import { taskRouter } from './routes/task';
import { itemRouter } from './routes/item';
import { authRouter } from './routes/auth';

const app = new Hono();

// Public routes
app.get('/health', (c) => c.json({ ok: true }));

// Auth routes
app.route('/auth', authRouter);

// Protected routes (behind auth middleware)
const protectedApp = new Hono();
protectedApp.use(authMiddleware);
protectedApp.route('/task', taskRouter);
protectedApp.route('/item', itemRouter);
protectedApp.get('/', dashboardHandler);

app.route('/', protectedApp);

export default app;
```

### 5. Create JSX Views

In `src/views/pages/task/List.tsx`:

```typescript
import { FC } from 'hono/jsx';
import { Task } from '../../../domain/entities';
import DashboardLayout from '../../layout/Dashboard';
import TaskCard from '../../components/task/Card';

interface ListProps {
  tasks: Task[];
}

const TaskList: FC<ListProps> = ({ tasks }) => (
  <DashboardLayout title="Tasks">
    <h1>Tasks</h1>
    <a href="/task/new" class="btn">
      New Task
    </a>
    <div class="task-list">
      {tasks.map((task) => (
        <TaskCard key={task.id} task={task} />
      ))}
    </div>
  </DashboardLayout>
);

export default TaskList;
```

In `src/views/components/task/Card.tsx`:

```typescript
import { FC } from 'hono/jsx';
import { Task } from '../../../domain/entities';

interface CardProps {
  task: Task;
}

const TaskCard: FC<CardProps> = ({ task }) => (
  <div class="card">
    <a href={`/task/${task.id}`}>
      <h3>{task.title}</h3>
    </a>
    <p>Assigned to: {task.assigned_to}</p>
    <a href={`/task/${task.id}/delete`} onclick="return confirm('Delete task?')">
      Delete
    </a>
  </div>
);

export default TaskCard;
```

## Hono JSX

Hono uses JSX for server-side rendering (not client-side React). Components return HTML strings.

### Basic Syntax

```typescript
import { FC } from 'hono/jsx';

const Welcome: FC<{ name: string }> = ({ name }) => (
  <div>
    <h1>Hello, {name}</h1>
    <p>Welcome to Hono</p>
  </div>
);

// In a handler:
app.get('/', (c) => c.html(Welcome({ name: 'Alice' })));
```

### Loops and Conditionals

```typescript
const UserList: FC<{ users: User[] }> = ({ users }) => (
  <div>
    <h2>Users</h2>
    <ul>
      {users.map((user) => (
        <li key={user.id}>{user.name}</li>
      ))}
    </ul>

    {users.length > 10 ? (
      <p>Many users</p>
    ) : (
      <p>Few users</p>
    )}
  </div>
);
```

### Layout Composition

```typescript
// views/layout/Dashboard.tsx
const DashboardLayout: FC<{ title: string; children?: string }> = ({
  title,
  children,
}) => (
  <html>
    <Head title={title} />
    <body>
      <NavMenu />
      <main>{children}</main>
      <Script />
    </body>
  </html>
);

// views/pages/item/List.tsx
const ItemListPage: FC<{ items: Item[] }> = ({ items }) => (
  <DashboardLayout title="Items">
    <h1>Items</h1>
    <ul>
      {items.map((item) => (
        <li key={item.id}>{item.name}</li>
      ))}
    </ul>
  </DashboardLayout>
);
```

### Using c.html() in Handlers

```typescript
app.get('/items', async (c) => {
  const repo = c.get('repo') as Repository;
  const service = new ItemService(repo);
  const items = await service.list();

  // Return JSX component as HTML
  return c.html(ItemListPage({ items }));
});
```

## Hono + Lambda

Hono has native Lambda support via the `hono/aws-lambda` adapter. The same app serves locally and on Lambda.

### Local Development

```typescript
// src/index.ts
import { serve } from '@hono/node-server';

const app = new Hono();
// ... routes ...

// For local dev: use Node.js server
serve(
  {
    fetch: app.fetch,
    port: 5173,
  },
  () => console.log('Server running on http://localhost:5173')
);
```

### Lambda Deployment

```typescript
// src/index.ts
import { handle } from 'hono/aws-lambda';

export const handler = handle(app);
```

The CDK `NodeLambdaFunctionBuilder` construct uses esbuild to bundle the TypeScript and exports the handler function. No Lambda Web Adapter layer is needed — Hono handles HTTP events natively.

## Auth Middleware

Hono middleware sets values in context that handlers can access:

```typescript
// auth/middleware.ts
import { Context, Next } from 'hono';
import { UserClaims, OrgContext } from './types';

export async function authMiddleware(c: Context, next: Next) {
  try {
    const token = extractTokenFromCookie(c);
    const claims = await validateJWT(token);
    const orgContext = extractOrgContext(claims);

    // Store in context
    c.set('user_claims', claims);
    c.set('org_context', orgContext);
  } catch (err) {
    return c.redirect('/auth/login');
  }

  await next();
}

// In a handler:
app.get('/dashboard', authMiddleware, async (c) => {
  const claims = c.get('user_claims') as UserClaims;
  const orgCtx = c.get('org_context') as OrgContext;

  console.log(`User: ${claims.sub}, Org: ${orgCtx.org_id}`);
  return c.html(DashboardPage());
});
```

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
# DB_SYNC_URL=libsql://...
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

Load in your app:

```typescript
import { config } from 'dotenv';

config();

const dbPath = process.env.DATABASE_PATH || 'app.db';
const cognitoSettings = {
  clientId: process.env.COGNITO_CLIENT_ID!,
  clientSecret: process.env.COGNITO_CLIENT_SECRET!,
  domain: process.env.COGNITO_DOMAIN!,
  // ...
};
```

## Building and Deployment

### Development Build

```bash
npm run dev
```

This uses `tsx --watch` to run TypeScript with hot-reload.

### Production Build

```bash
npm run build
```

This uses esbuild to bundle and minify the code.

### Lambda Deployment

```bash
npm run build-lambda
```

This creates an optimized bundle in `dist/` with all dependencies. The CDK `NodeLambdaFunctionBuilder` uses esbuild's bundling to create a single-file Lambda handler.

## Next Steps

1. Copy `.env.example` to `.env` with Cognito credentials
2. Run `npm install` to install dependencies
3. Run `npm run dev` to start the development server
4. Visit `http://localhost:5173`
5. Use the "Adding a New Entity" section to build your domain
6. When ready, run `npm run cdk:deploy:app` from the `cdk/` directory to deploy to Lambda
