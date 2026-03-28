import { Repository } from '../../db/repository';
import { Item, CreateItem, ITEM_KIND } from '../entities/item';
import { NotFoundError, ValidationError } from '../../db/errors';

export class ItemService {
  constructor(private repo: Repository) {}

  async listByOrg(organizationId: number): Promise<Item[]> {
    if (!Number.isInteger(organizationId) || organizationId <= 0) {
      throw new ValidationError('Invalid organization ID');
    }

    const items = await this.repo.listNodes<Item>(ITEM_KIND);
    return items.filter((item) => item.organization_id === organizationId);
  }

  async getById(id: number): Promise<Item | null> {
    return this.repo.getNodeById<Item>(id);
  }

  async create(data: CreateItem): Promise<Item> {
    if (!data.name || !data.name.trim()) {
      throw new ValidationError('Item name is required');
    }

    if (!Number.isInteger(data.organization_id) || data.organization_id <= 0) {
      throw new ValidationError('Invalid organization ID');
    }

    const id = await this.repo.insertNode(ITEM_KIND, {
      name: data.name,
      description: data.description || '',
      status: data.status || 'active',
      organization_id: data.organization_id,
      created_at: new Date().toISOString(),
      updated_at: new Date().toISOString(),
    });

    const item = await this.getById(id);
    if (!item) {
      throw new NotFoundError('Failed to create item');
    }

    return item;
  }

  async update(id: number, data: Partial<CreateItem>): Promise<Item> {
    const existing = await this.getById(id);
    if (!existing) {
      throw new NotFoundError('Item not found');
    }

    if (data.name !== undefined && !data.name.trim()) {
      throw new ValidationError('Item name cannot be empty');
    }

    await this.repo.updateNodeBody(id, {
      name: data.name ?? existing.name,
      description: data.description !== undefined ? data.description : existing.description,
      status: data.status ?? existing.status,
      organization_id: existing.organization_id,
      created_at: existing.created_at,
      updated_at: new Date().toISOString(),
    });

    const updated = await this.getById(id);
    if (!updated) {
      throw new NotFoundError('Failed to update item');
    }

    return updated;
  }

  async delete(id: number): Promise<void> {
    const existing = await this.getById(id);
    if (!existing) {
      throw new NotFoundError('Item not found');
    }

    await this.repo.deleteNodeById(id);
  }
}
