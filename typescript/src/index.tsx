import { Hono } from 'hono';
import { serve } from '@hono/node-server';
import { handle } from 'hono/aws-lambda';
import { Repository } from './db/repository';
import { createAuthMiddleware } from './auth/middleware';
import { registerHealthRoutes } from './routes/health';
import { authRoutes } from './routes/auth';
import { createItemRoutes } from './routes/item';
import { Landing } from './views/pages/Landing';

// Initialize database
const repo = new Repository();

async function main() {
  await repo.initialize();

  const app = new Hono();

  // Health check (public)
  registerHealthRoutes(app);

  // Auth routes (public)
  app.route('/auth', authRoutes);

  // Auth middleware for protected routes
  app.use('*', createAuthMiddleware(repo));

  // Protected routes
  app.get('/', (c) => c.html(<Landing />));

  app.route('/items', createItemRoutes(repo));

  // 404 handler
  app.notFound((c) => c.json({ error: 'Not found' }, 404));

  // Error handler
  app.onError((error, c) => {
    console.error('Application error:', error);
    return c.json({ error: 'Internal server error' }, 500);
  });

  // Lambda export for production
  if (process.env.AWS_LAMBDA_FUNCTION_NAME) {
    return handle(app);
  }

  // Local development server
  const port = parseInt(process.env.APP_PORT || '5173');
  console.log(`Server running on http://localhost:${port}`);
  serve({ fetch: app.fetch, port });
}

main().catch((error) => {
  console.error('Failed to start server:', error);
  process.exit(1);
});
