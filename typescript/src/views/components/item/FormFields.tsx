import type { FC } from 'hono/jsx';
import type { Item } from '../../../domain/entities/item';

interface FormFieldsProps {
  item?: Item;
  submitLabel?: string;
}

export const FormFields: FC<FormFieldsProps> = ({ item, submitLabel = 'Create' }) => (
  <>
    <div class="mb-6">
      <label for="name" class="block text-sm font-medium text-gray-700 mb-2">
        Name
      </label>
      <input
        type="text"
        id="name"
        name="name"
        value={item?.name || ''}
        required
        class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500"
        placeholder="Item name"
      />
    </div>

    <div class="mb-6">
      <label for="description" class="block text-sm font-medium text-gray-700 mb-2">
        Description
      </label>
      <textarea
        id="description"
        name="description"
        class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500"
        placeholder="Item description"
        rows={4}
      >
        {item?.description || ''}
      </textarea>
    </div>

    <div class="mb-6">
      <label for="status" class="block text-sm font-medium text-gray-700 mb-2">
        Status
      </label>
      <select
        id="status"
        name="status"
        class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500"
      >
        <option value="active" selected={item?.status === 'active'}>
          Active
        </option>
        <option value="archived" selected={item?.status === 'archived'}>
          Archived
        </option>
      </select>
    </div>

    <div class="flex gap-4">
      <button
        type="submit"
        class="px-6 py-2 bg-blue-600 text-white font-medium rounded-lg hover:bg-blue-700 transition-colors"
      >
        {submitLabel}
      </button>
      <a
        href="/items"
        class="px-6 py-2 border border-gray-300 text-gray-700 font-medium rounded-lg hover:bg-gray-50 transition-colors"
      >
        Cancel
      </a>
    </div>
  </>
);
