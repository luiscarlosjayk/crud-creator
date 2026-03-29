import type { FC } from 'hono/jsx';
import { Dashboard } from '../../layout/Dashboard';
import { FormFields } from '../../components/item/FormFields';
import type { Item } from '../../../domain/entities/item';

interface FormProps {
  item?: Item;
  isEdit?: boolean;
  userEmail?: string;
}

export const Form: FC<FormProps> = ({ item, isEdit = false, userEmail }) => (
  <Dashboard title={isEdit ? `Edit ${item?.name}` : 'New Item'} userEmail={userEmail}>
    <div class="max-w-2xl">
      <div class="bg-white rounded-lg shadow p-8">
        <form
          method={isEdit ? 'post' : 'post'}
          action={isEdit ? `/items/${item?.id}` : '/items'}
        >
          <FormFields item={item} submitLabel={isEdit ? 'Update' : 'Create'} />
        </form>
      </div>
    </div>
  </Dashboard>
);
