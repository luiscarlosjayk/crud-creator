import type { FC } from 'hono/jsx';

export const NavMenu: FC = () => (
  <nav class="w-64 bg-gray-900 text-white min-h-screen p-4">
    <div class="mb-8">
      <h2 class="text-2xl font-bold">CRUD Creator</h2>
      <p class="text-gray-400 text-sm">TypeScript + Hono</p>
    </div>

    <ul class="space-y-2">
      <li>
        <a
          href="/"
          class="block px-4 py-2 rounded-lg hover:bg-gray-800 transition-colors"
        >
          Dashboard
        </a>
      </li>
      <li>
        <a
          href="/items"
          class="block px-4 py-2 rounded-lg hover:bg-gray-800 transition-colors"
        >
          Items
        </a>
      </li>
      <li>
        <a
          href="/items/new"
          class="block px-4 py-2 rounded-lg hover:bg-gray-800 transition-colors"
        >
          New Item
        </a>
      </li>
    </ul>

    <div class="mt-auto pt-8 border-t border-gray-700">
      <a
        href="/auth/logout"
        class="block px-4 py-2 rounded-lg bg-red-600 hover:bg-red-700 transition-colors text-center"
      >
        Logout
      </a>
    </div>
  </nav>
);
