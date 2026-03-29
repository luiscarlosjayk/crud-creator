import { Hono } from 'hono';
import type { Repository } from '../../db/repository';
import type { OrgContext } from '../../auth/org-context';
import { type UserClaims, getDisplayName } from '../../auth/claims';
import { ItemService } from '../../domain/services/item-service';
import { List } from '../../views/pages/item/List';
import { Detail } from '../../views/pages/item/Detail';
import { Form } from '../../views/pages/item/Form';

export function createItemRoutes(getRepo: () => Repository) {
  const router = new Hono();

  router.get('/', async (c) => {
    const orgContext = c.get('orgContext' as never) as OrgContext;
    const userClaims = c.get('userClaims' as never) as UserClaims | undefined;
    const itemService = new ItemService(getRepo());

    try {
      const items = await itemService.listByOrg(orgContext.organization.id);
      return c.html(<List items={items} userEmail={getDisplayName(userClaims)} />);
    } catch (error) {
      console.error('Error listing items:', error);
      return c.json({ error: 'Failed to list items' }, 500);
    }
  });

  router.get('/new', (c) => {
    const userClaims = c.get('userClaims' as never) as UserClaims | undefined;
    return c.html(<Form isEdit={false} userEmail={getDisplayName(userClaims)} />);
  });

  router.post('/', async (c) => {
    const orgContext = c.get('orgContext' as never) as OrgContext;
    const itemService = new ItemService(getRepo());

    try {
      const formData = await c.req.formData();
      const name = String(formData.get('name') || '');
      const description = String(formData.get('description') || '');
      const status = String(formData.get('status') || 'active') as 'active' | 'archived';

      const item = await itemService.create({
        name,
        description,
        status,
        organization_id: orgContext.organization.id,
      });

      return c.redirect(`/items/${item.id}`);
    } catch (error) {
      console.error('Error creating item:', error);
      return c.json({ error: 'Failed to create item' }, 500);
    }
  });

  router.get('/:id', async (c) => {
    const itemService = new ItemService(getRepo());
    const orgContext = c.get('orgContext' as never) as OrgContext;
    const userClaims = c.get('userClaims' as never) as UserClaims | undefined;
    const id = parseInt(c.req.param('id'));

    try {
      const item = await itemService.getById(id);
      if (!item || item.organization_id !== orgContext.organization.id) {
        return c.json({ error: 'Item not found' }, 404);
      }

      return c.html(<Detail item={item} userEmail={getDisplayName(userClaims)} />);
    } catch (error) {
      console.error('Error fetching item:', error);
      return c.json({ error: 'Failed to fetch item' }, 500);
    }
  });

  router.get('/:id/edit', async (c) => {
    const itemService = new ItemService(getRepo());
    const orgContext = c.get('orgContext' as never) as OrgContext;
    const userClaims = c.get('userClaims' as never) as UserClaims | undefined;
    const id = parseInt(c.req.param('id'));

    try {
      const item = await itemService.getById(id);
      if (!item || item.organization_id !== orgContext.organization.id) {
        return c.json({ error: 'Item not found' }, 404);
      }

      return c.html(<Form item={item} isEdit={true} userEmail={getDisplayName(userClaims)} />);
    } catch (error) {
      console.error('Error fetching item:', error);
      return c.json({ error: 'Failed to fetch item' }, 500);
    }
  });

  router.post('/:id', async (c) => {
    const itemService = new ItemService(getRepo());
    const orgContext = c.get('orgContext' as never) as OrgContext;
    const id = parseInt(c.req.param('id'));

    try {
      const item = await itemService.getById(id);
      if (!item || item.organization_id !== orgContext.organization.id) {
        return c.json({ error: 'Item not found' }, 404);
      }

      const formData = await c.req.formData();
      const name = String(formData.get('name') || '');
      const description = String(formData.get('description') || '');
      const status = String(formData.get('status') || 'active') as 'active' | 'archived';

      const updated = await itemService.update(id, {
        name: name || undefined,
        description: description || undefined,
        status: status || undefined,
      });

      return c.redirect(`/items/${updated.id}`);
    } catch (error) {
      console.error('Error updating item:', error);
      return c.json({ error: 'Failed to update item' }, 500);
    }
  });

  router.delete('/:id', async (c) => {
    const itemService = new ItemService(getRepo());
    const orgContext = c.get('orgContext' as never) as OrgContext;
    const id = parseInt(c.req.param('id'));

    try {
      const item = await itemService.getById(id);
      if (!item || item.organization_id !== orgContext.organization.id) {
        return c.json({ error: 'Item not found' }, 404);
      }

      await itemService.delete(id);
      return c.json({ success: true });
    } catch (error) {
      console.error('Error deleting item:', error);
      return c.json({ error: 'Failed to delete item' }, 500);
    }
  });

  return router;
}
