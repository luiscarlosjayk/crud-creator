import type { FC } from 'hono/jsx';
import { Head } from '../layout/Head';

interface LandingProps {
  user?: {
    email: string;
  };
}

export const Landing: FC<LandingProps> = ({ user }) => (
  <html lang="en">
    <Head title="Welcome" />
    <body class="bg-slate-950 text-white min-h-screen antialiased">
      {/* Gradient overlay */}
      <div class="fixed inset-0 bg-gradient-to-br from-blue-950/50 via-slate-950 to-purple-950/30 pointer-events-none" />

      {/* Content */}
      <div class="relative z-10">
        {/* Nav */}
        <nav class="flex items-center justify-between px-8 py-6 max-w-7xl mx-auto">
          <div class="flex items-center gap-2">
            <div class="w-8 h-8 bg-gradient-to-br from-blue-500 to-purple-600 rounded-lg" />
            <span class="text-lg font-semibold tracking-tight">crud-creator</span>
          </div>
          <div class="flex items-center gap-4">
            <a href="/health" class="text-sm text-slate-400 hover:text-white transition-colors">Health</a>
            {user ? (
              <>
                <span class="text-sm text-slate-400">{user.email}</span>
                <a href="/auth/logout" class="text-sm px-4 py-2 bg-white/10 hover:bg-white/20 rounded-lg transition-colors">
                  Sign Out
                </a>
              </>
            ) : (
              <a href="/auth/login" class="text-sm px-4 py-2 bg-white/10 hover:bg-white/20 rounded-lg transition-colors">
                Sign In
              </a>
            )}
          </div>
        </nav>

        {/* Hero */}
        <main class="max-w-5xl mx-auto px-8 pt-24 pb-16">
          <div class="text-center">
            <div class="inline-flex items-center gap-2 px-3 py-1 bg-blue-500/10 border border-blue-500/20 rounded-full text-blue-400 text-sm mb-8">
              <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                <path stroke-linecap="round" stroke-linejoin="round" d="M13 10V3L4 14h7v7l9-11h-7z" />
              </svg>
              TypeScript &middot; Hono &middot; Turso
            </div>

            <h1 class="text-6xl font-bold tracking-tight mb-6 bg-gradient-to-r from-white via-blue-100 to-purple-200 bg-clip-text text-transparent leading-tight">
              Build full-stack apps<br />at lightning speed
            </h1>

            <p class="text-xl text-slate-400 max-w-2xl mx-auto mb-12 leading-relaxed">
              A production-ready starter template with authentication, graph database,
              serverless deployment, and everything you need to ship fast.
            </p>

            <div class="flex items-center justify-center gap-4">
              <a
                href="/items"
                class="inline-flex items-center gap-2 px-6 py-3 bg-blue-600 hover:bg-blue-500 text-white font-medium rounded-xl transition-all hover:shadow-lg hover:shadow-blue-500/25"
              >
                <svg class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M4 6h16M4 10h16M4 14h16M4 18h16" />
                </svg>
                Go to Dashboard
              </a>
              <a
                href="https://github.com/luiscarlosjayk/crud-creator"
                target="_blank"
                class="inline-flex items-center gap-2 px-6 py-3 bg-white/5 hover:bg-white/10 border border-white/10 text-white font-medium rounded-xl transition-all"
              >
                View Source
                <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14" />
                </svg>
              </a>
            </div>
          </div>

          {/* Feature cards */}
          <div class="grid grid-cols-1 md:grid-cols-3 gap-6 mt-24">
            <div class="group p-6 bg-white/[0.03] border border-white/[0.06] rounded-2xl hover:bg-white/[0.06] transition-all">
              <div class="w-10 h-10 bg-blue-500/10 rounded-xl flex items-center justify-center mb-4">
                <svg class="w-5 h-5 text-blue-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
                </svg>
              </div>
              <h3 class="text-lg font-semibold mb-2">AWS Cognito Auth</h3>
              <p class="text-sm text-slate-400 leading-relaxed">
                OAuth2 authorization code flow, JWT validation, HTTP-only cookies,
                token refresh, and multi-tenant organizations via Cognito Groups.
              </p>
            </div>

            <div class="group p-6 bg-white/[0.03] border border-white/[0.06] rounded-2xl hover:bg-white/[0.06] transition-all">
              <div class="w-10 h-10 bg-emerald-500/10 rounded-xl flex items-center justify-center mb-4">
                <svg class="w-5 h-5 text-emerald-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M4 7v10c0 2.21 3.582 4 8 4s8-1.79 8-4V7M4 7c0 2.21 3.582 4 8 4s8-1.79 8-4M4 7c0-2.21 3.582-4 8-4s8 1.79 8 4" />
                </svg>
              </div>
              <h3 class="text-lg font-semibold mb-2">Graph Database</h3>
              <p class="text-sm text-slate-400 leading-relaxed">
                SimpleGraph pattern on SQLite via Turso. Nodes and edges with JSONB bodies.
                Flexible schema, powerful traversals, zero config.
              </p>
            </div>

            <div class="group p-6 bg-white/[0.03] border border-white/[0.06] rounded-2xl hover:bg-white/[0.06] transition-all">
              <div class="w-10 h-10 bg-purple-500/10 rounded-xl flex items-center justify-center mb-4">
                <svg class="w-5 h-5 text-purple-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M3 15a4 4 0 004 4h9a5 5 0 10-.1-9.999 5.002 5.002 0 10-9.78 2.096A4.001 4.001 0 003 15z" />
                </svg>
              </div>
              <h3 class="text-lg font-semibold mb-2">Serverless Deploy</h3>
              <p class="text-sm text-slate-400 leading-relaxed">
                AWS Lambda with CDK infrastructure as code. CloudFront CDN,
                custom domains, and zero cold-start with Hono's native Lambda adapter.
              </p>
            </div>
          </div>

          {/* Tech stack */}
          <div class="mt-20 text-center">
            <p class="text-xs uppercase tracking-widest text-slate-500 mb-6">Built with</p>
            <div class="flex items-center justify-center gap-6 flex-wrap">
              {['Hono', 'TypeScript', 'Turso', 'AWS CDK', 'Cognito', 'TailwindCSS', 'Alpine.js'].map(
                (tech) => (
                  <span class="px-3 py-1.5 text-sm text-slate-400 bg-white/[0.03] border border-white/[0.06] rounded-lg">
                    {tech}
                  </span>
                )
              )}
            </div>
          </div>
        </main>

        {/* Footer */}
        <footer class="max-w-5xl mx-auto px-8 py-8 border-t border-white/[0.06]">
          <p class="text-center text-sm text-slate-600">
            crud-creator &middot; TypeScript flavor &middot; MIT License
          </p>
        </footer>
      </div>
    </body>
  </html>
);
