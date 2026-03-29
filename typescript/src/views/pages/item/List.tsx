import type { FC } from 'hono/jsx';
import { Dashboard } from '../../layout/Dashboard';
import { ItemCard } from '../../components/item/Card';
import type { Item } from '../../../domain/entities/item';

interface ListProps {
  items: Item[];
  userEmail?: string;
}

export const List: FC<ListProps> = ({ items, userEmail }) => (
  <Dashboard title="Items" userEmail={userEmail}>
    <div class="mb-6">
      <a
        href="/items/new"
        class="inline-block px-6 py-2 bg-blue-600 text-white font-medium rounded-lg hover:bg-blue-700 transition-colors"
      >
        + New Item
      </a>
    </div>

    {items.length === 0 ? (
      <div class="bg-white rounded-lg shadow p-12 text-center">
        <p class="text-gray-600 mb-4">No items yet</p>
        <a
          href="/items/new"
          class="text-blue-600 hover:text-blue-700 font-medium"
        >
          Create your first item
        </a>
      </div>
    ) : (
      <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
        {items.map((item) => (
          <ItemCard key={item.id} item={item} />
        ))}
      </div>
    )}
  </Dashboard>
);
