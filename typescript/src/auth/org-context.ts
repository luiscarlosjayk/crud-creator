import type { UserClaims } from './claims';
import type { Organization } from '../domain/entities/organization';

export interface OrgContext {
  user: UserClaims;
  organization: Organization;
}
