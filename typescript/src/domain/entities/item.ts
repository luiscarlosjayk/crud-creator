export const ITEM_KIND = 'item';

export interface Item {
  id: number;
  name: string;
  description: string;
  status: 'active' | 'archived';
  organization_id: number;
  created_at: string;
  updated_at: string;
}

export interface CreateItem {
  name: string;
  description: string;
  status: 'active' | 'archived';
  organization_id: number;
}
