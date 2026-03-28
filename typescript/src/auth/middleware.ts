import { Context, Next } from 'hono';
import { createRemoteJWKSet, jwtVerify } from 'jose';
import { UserClaims } from './claims';
import { OrgContext } from './org-context';
import { getCognitoSettings } from './cognito';
import { buildCognitoJWKSUri } from './jwks';
import { UnauthorizedError } from '../db/errors';
import { Repository } from '../db/repository';
import { OrganizationService } from '../domain/services/organization-service';

const PUBLIC_EXACT = ['/', '/health'];
const PUBLIC_PREFIXES = ['/auth/', '/assets/'];

export interface AuthContext {
  userClaims?: UserClaims;
  orgContext?: OrgContext;
}

function isPublicPath(pathname: string): boolean {
  if (PUBLIC_EXACT.includes(pathname)) return true;
  return PUBLIC_PREFIXES.some((prefix) => pathname.startsWith(prefix));
}

export function createAuthMiddleware(repo: Repository) {
  return async (c: Context, next: Next) => {
    const pathname = new URL(c.req.url).pathname;

    // Skip auth for public paths
    if (isPublicPath(pathname)) {
      return next();
    }

    const authDisabled = process.env.AUTH_DISABLED === 'true' || process.env.AUTH_DISABLED === '1';

    // Auth disabled bypass
    if (authDisabled) {
      const token = getAccessToken(c);
      if (!token) {
        console.log('[auth-disabled] No token found, injecting mock user claims');

        const mockClaims: UserClaims = {
          sub: 'local-dev-user',
          username: 'dev',
          email: 'dev@localhost',
          email_verified: true,
          aud: 'local',
          token_use: 'access',
          auth_time: Math.floor(Date.now() / 1000),
          exp: Math.floor(Date.now() / 1000) + 86400,
          iat: Math.floor(Date.now() / 1000),
          jti: 'local-dev-token',
          cognito_username: 'dev',
          'cognito:groups': ['default'],
        };

        c.set('userClaims', mockClaims);

        // Resolve default organization
        const orgService = new OrganizationService(repo);
        const organization = await orgService.getByCognitoGroup('default');

        c.set('orgContext', {
          user: mockClaims,
          organization: organization || {
            id: 1,
            name: 'Default Organization',
            cognito_group: 'default',
          },
        });

        return next();
      }
    }

    try {
      const cognitoSettings = getCognitoSettings();
      const token = getAccessToken(c);

      if (!token) {
        throw new UnauthorizedError('No access token provided');
      }

      const claims = await verifyAccessToken(token, cognitoSettings);
      c.set('userClaims', claims);

      // Resolve organization from Cognito groups
      const orgService = new OrganizationService(repo);
      const groups = claims['cognito:groups'] || [];

      if (groups.length === 0) {
        throw new UnauthorizedError('User has no organization group');
      }

      const organization = await orgService.getByCognitoGroup(groups[0]);
      if (!organization) {
        throw new UnauthorizedError('Organization not found');
      }

      c.set('orgContext', {
        user: claims,
        organization,
      });

      return next();
    } catch (error) {
      if (error instanceof UnauthorizedError) {
        return c.json({ error: error.message }, 401);
      }
      console.error('Auth middleware error:', error);
      return c.json({ error: 'Authentication failed' }, 401);
    }
  };
}

function getAccessToken(c: any): string | null {
  // Try to get from Authorization header
  const authHeader = c.req.header('Authorization');
  if (authHeader?.startsWith('Bearer ')) {
    return authHeader.slice(7);
  }

  // Try to get from cookies
  const cookieHeader = c.req.header('Cookie');
  if (cookieHeader) {
    const cookies = parseCookies(cookieHeader);
    if (cookies.access_token) {
      return cookies.access_token;
    }
  }

  return null;
}

function parseCookies(cookieHeader: string): Record<string, string> {
  const cookies: Record<string, string> = {};
  cookieHeader.split(';').forEach((cookie) => {
    const [name, value] = cookie.trim().split('=');
    if (name && value) {
      cookies[name] = decodeURIComponent(value);
    }
  });
  return cookies;
}

async function verifyAccessToken(token: string, cognitoSettings: any): Promise<UserClaims> {
  const jwksUri = buildCognitoJWKSUri(cognitoSettings.userPoolId, cognitoSettings.region);
  const JWKS = createRemoteJWKSet(new URL(jwksUri));

  const { payload } = await jwtVerify(token, JWKS);
  return payload as UserClaims;
}
