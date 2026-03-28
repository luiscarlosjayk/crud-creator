import type { FC } from 'hono/jsx';
import type { Item } from '../../../domain/entities/item';

interface ItemCardProps {
  item: Item;
}

export const ItemCard: FC<ItemCardProps> = ({ item }) => (
  <div class="bg-white rounded-lg shadow p-6 hover:shadow-lg transition-shadow">
    <div class="flex items-start justify-between mb-4">
      <div>
        <h3 class="text-lg font-semibold text-gray-900">{item.name}</h3>
        <p class="text-sm text-gray-600 mt-1">{item.description}</p>
      </div>
      <span
        class={`px-3 py-1 rounded-full text-xs font-medium ${
          item.status === 'active'
            ? 'bg-green-100 text-green-800'
            : 'bg-gray-100 text-gray-800'
        }`}
      >
        {item.status}
      </span>
    </div>

    <div class="flex items-center justify-between pt-4 border-t border-gray-200">
      <p class="text-xs text-gray-500">
        Created {new Date(item.created_at).toLocaleDateString()}
      </p>
      <div class="space-x-2">
        <a
          href={`/items/${item.id}`}
          class="inline-block px-3 py-1 text-sm font-medium text-blue-600 hover:bg-blue-50 rounded"
        >
          View
        </a>
        <a
          href={`/items/${item.id}/edit`}
          class="inline-block px-3 py-1 text-sm font-medium text-blue-600 hover:bg-blue-50 rounded"
        >
          Edit
        </a>
        <button
          type="button"
          class="px-3 py-1 text-sm font-medium text-red-600 hover:bg-red-50 rounded"
          onclick={`if(confirm('Delete this item?')) { fetch('/items/${item.id}', { method: 'DELETE' }).then(() => location.reload()); }`}
        >
          Delete
        </button>
      </div>
    </div>
  </div>
);
