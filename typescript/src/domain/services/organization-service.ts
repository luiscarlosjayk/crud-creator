import { Repository } from '../../db/repository';
import { Organization, CreateOrganization, ORGANIZATION_KIND } from '../entities/organization';
import { NotFoundError } from '../../db/errors';

export class OrganizationService {
  constructor(private repo: Repository) {}

  async getByCognitoGroup(cognitoGroup: string): Promise<Organization | null> {
    const organizations = await this.repo.listNodes<Organization>(ORGANIZATION_KIND);
    return organizations.find((org) => org.cognito_group === cognitoGroup) || null;
  }

  async getById(id: number): Promise<Organization | null> {
    return this.repo.getNodeById<Organization>(id);
  }

  async createAndReturn(data: CreateOrganization): Promise<Organization> {
    const id = await this.repo.insertNode(ORGANIZATION_KIND, {
      name: data.name,
      cognito_group: data.cognito_group,
      created_at: new Date().toISOString(),
      updated_at: new Date().toISOString(),
    });

    const org = await this.repo.getNodeById<Organization>(id);
    if (!org) {
      throw new NotFoundError('Failed to create organization');
    }

    return org;
  }

  async update(id: number, data: Partial<CreateOrganization>): Promise<Organization> {
    const existing = await this.getById(id);
    if (!existing) {
      throw new NotFoundError('Organization not found');
    }

    await this.repo.updateNodeBody(id, {
      name: data.name ?? existing.name,
      cognito_group: data.cognito_group ?? existing.cognito_group,
      created_at: existing.created_at,
      updated_at: new Date().toISOString(),
    });

    const updated = await this.getById(id);
    if (!updated) {
      throw new NotFoundError('Failed to update organization');
    }

    return updated;
  }
}
