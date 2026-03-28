export const ORGANIZATION_KIND = 'organization';

export interface Organization {
  id: number;
  name: string;
  cognito_group: string;
  created_at: string;
  updated_at: string;
}

export interface CreateOrganization {
  name: string;
  cognito_group: string;
}
