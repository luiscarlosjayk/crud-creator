import { Hono } from 'hono';
import type { Context } from 'hono';
import { serve } from '@hono/node-server';
import { handle } from 'hono/aws-lambda';
import { Repository } from './db/repository';
import { createAuthMiddleware } from './auth/middleware';
import { registerHealthRoutes } from './routes/health';
import { authRoutes } from './routes/auth';
import { createItemRoutes } from './routes/item';
import { Landing } from './views/pages/Landing';

/**
 * Reads DB credentials from AWS Secrets Manager.
 * Secret JSON: { "db_url": "libsql://...", "db_token": "eyJ..." }
 */
async function getDbCredentials(): Promise<{ url: string; token: string }> {
  const secretName = process.env.DB_SECRET_NAME;
  if (!secretName) {
    throw new Error('DB_SECRET_NAME environment variable is required');
  }

  const { SecretsManagerClient, GetSecretValueCommand } = await import(
    '@aws-sdk/client-secrets-manager'
  );
  const client = new SecretsManagerClient({});
  const response = await client.send(
    new GetSecretValueCommand({ SecretId: secretName }),
  );

  if (!response.SecretString) {
    throw new Error(`Secret ${secretName} has no string value`);
  }

  const secret = JSON.parse(response.SecretString);
  return { url: secret.db_url, token: secret.db_token };
}

/**
 * Extracts user info from the id_token cookie (JWT payload, no verification).
 * Used on public pages to detect if user is logged in.
 */
function getUserFromCookies(c: Context): { email: string } | null {
  const cookieHeader = c.req.header('Cookie');
  if (!cookieHeader) return null;

  const match = cookieHeader.match(/(?:^|;\s*)id_token=([^;]+)/);
  if (!match) return null;

  try {
    const payload = JSON.parse(atob(match[1].split('.')[1]));
    return { email: payload.email || payload['cognito:username'] || payload.sub || '' };
  } catch {
    return null;
  }
}

// Module-level repo (set during lazy initialization)
let repo: Repository | null = null;
let initPromise: Promise<void> | null = null;

async function ensureInitialized(): Promise<void> {
  if (repo) return;

  if (!initPromise) {
    initPromise = (async () => {
      const isLambda = !!process.env.AWS_LAMBDA_FUNCTION_NAME;

      if (isLambda && process.env.DB_SECRET_NAME) {
        const { url, token } = await getDbCredentials();
        repo = new Repository(url, token);
      } else {
        repo = new Repository();
      }

      await repo.initialize();
    })();
  }

  await initPromise;
}

function getRepo(): Repository {
  if (!repo) throw new Error('Repository not initialized');
  return repo;
}

function createApp() {
  const app = new Hono();

  // Health check (public, no DB needed)
  registerHealthRoutes(app);

  // Initialize DB on first non-health request
  app.use('*', async (_c, next) => {
    await ensureInitialized();
    await next();
  });

  // Auth routes (public)
  app.route('/auth', authRoutes);

  // Auth middleware for protected routes
  app.use('*', async (c, next) => {
    return createAuthMiddleware(getRepo())(c, next);
  });

  // Landing page (public — auth middleware skips /)
  app.get('/', (c) => {
    const user = getUserFromCookies(c);
    return c.html(<Landing user={user ?? undefined} />);
  });

  // Item routes — registered via app.route() to preserve Hono context chain
  app.route('/items', createItemRoutes(getRepo));

  // 404 handler
  app.notFound((c) => c.json({ error: 'Not found' }, 404));

  // Error handler
  app.onError((error, c) => {
    console.error('Application error:', error);
    return c.json({ error: 'Internal server error' }, 500);
  });

  return app;
}

const app = createApp();

// Lambda handler export for production
export const handler = handle(app);

// Local development server
if (!process.env.AWS_LAMBDA_FUNCTION_NAME) {
  ensureInitialized().then(() => {
    const port = parseInt(process.env.APP_PORT || '5173');
    console.log(`Server running on http://localhost:${port}`);
    serve({ fetch: app.fetch, port });
  }).catch((error) => {
    console.error('Failed to start server:', error);
    process.exit(1);
  });
}
