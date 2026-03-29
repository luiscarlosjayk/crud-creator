import type { FC } from 'hono/jsx';
import { Dashboard } from '../../layout/Dashboard';
import type { Item } from '../../../domain/entities/item';

interface DetailProps {
  item: Item;
  userEmail?: string;
}

export const Detail: FC<DetailProps> = ({ item, userEmail }) => (
  <Dashboard title={item.name} userEmail={userEmail}>
    <div class="max-w-2xl">
      <div class="bg-white rounded-lg shadow p-8">
        <div class="mb-6">
          <h2 class="text-2xl font-bold text-gray-900 mb-2">{item.name}</h2>
          <span
            class={`inline-block px-3 py-1 rounded-full text-sm font-medium ${
              item.status === 'active'
                ? 'bg-green-100 text-green-800'
                : 'bg-gray-100 text-gray-800'
            }`}
          >
            {item.status}
          </span>
        </div>

        {item.description && (
          <div class="mb-6">
            <h3 class="text-sm font-medium text-gray-700 mb-2">Description</h3>
            <p class="text-gray-600 whitespace-pre-wrap">{item.description}</p>
          </div>
        )}

        <div class="mb-6 pt-6 border-t border-gray-200">
          <dl class="space-y-4">
            <div>
              <dt class="text-sm font-medium text-gray-700">Created</dt>
              <dd class="text-sm text-gray-600">
                {new Date(item.created_at).toLocaleString()}
              </dd>
            </div>
            <div>
              <dt class="text-sm font-medium text-gray-700">Last Updated</dt>
              <dd class="text-sm text-gray-600">
                {new Date(item.updated_at).toLocaleString()}
              </dd>
            </div>
          </dl>
        </div>

        <div class="flex gap-4">
          <a
            href={`/items/${item.id}/edit`}
            class="px-6 py-2 bg-blue-600 text-white font-medium rounded-lg hover:bg-blue-700 transition-colors"
          >
            Edit
          </a>
          <a
            href="/items"
            class="px-6 py-2 border border-gray-300 text-gray-700 font-medium rounded-lg hover:bg-gray-50 transition-colors"
          >
            Back to Items
          </a>
          <button
            type="button"
            class="px-6 py-2 bg-red-600 text-white font-medium rounded-lg hover:bg-red-700 transition-colors"
            onclick={`if(confirm('Delete this item?')) { fetch('/items/${item.id}', { method: 'DELETE' }).then(() => location.href = '/items'); }`}
          >
            Delete
          </button>
        </div>
      </div>
    </div>
  </Dashboard>
);
