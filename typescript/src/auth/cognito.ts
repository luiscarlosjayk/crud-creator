import { CognitoIdentityProviderClient, AdminInitiateAuthCommand } from '@aws-sdk/client-cognito-identity-provider';

export interface CognitoSettings {
  userPoolId: string;
  clientId: string;
  clientSecret: string;
  domain: string;
  redirectUri: string;
  logoutUri: string;
  region: string;
}

export function getCognitoSettings(): CognitoSettings {
  const userPoolId = process.env.COGNITO_USER_POOL_ID || '';
  const clientId = process.env.COGNITO_CLIENT_ID || '';
  const clientSecret = process.env.COGNITO_CLIENT_SECRET || '';
  const domain = process.env.COGNITO_DOMAIN || '';
  const redirectUri = process.env.COGNITO_REDIRECT_URI || '';
  const logoutUri = process.env.COGNITO_LOGOUT_URI || '';
  const region = process.env.AWS_REGION || 'us-east-1';

  const authDisabled = process.env.AUTH_DISABLED === 'true' || process.env.AUTH_DISABLED === '1';

  if (!authDisabled && (!userPoolId || !clientId || !clientSecret || !domain || !redirectUri)) {
    throw new Error('Missing required Cognito configuration');
  }

  return {
    userPoolId,
    clientId,
    clientSecret,
    domain,
    redirectUri,
    logoutUri: logoutUri || redirectUri.replace(/\/auth\/callback$/, ''),
    region,
  };
}

export class CognitoIDPService {
  private client: CognitoIdentityProviderClient;

  constructor(private settings: CognitoSettings) {
    this.client = new CognitoIdentityProviderClient({
      region: settings.region,
    });
  }

  buildAuthUrl(state: string): string {
    const params = new URLSearchParams({
      client_id: this.settings.clientId,
      response_type: 'code',
      scope: 'openid email profile',
      redirect_uri: this.settings.redirectUri,
      state,
    });

    return `${this.settings.domain}/oauth2/authorize?${params.toString()}`;
  }

  async exchangeCodeForTokens(
    code: string
  ): Promise<{ access_token: string; id_token: string; refresh_token?: string }> {
    const params = new URLSearchParams({
      grant_type: 'authorization_code',
      client_id: this.settings.clientId,
      client_secret: this.settings.clientSecret,
      code,
      redirect_uri: this.settings.redirectUri,
    });

    const response = await fetch(`${this.settings.domain}/oauth2/token`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/x-www-form-urlencoded',
      },
      body: params.toString(),
    });

    if (!response.ok) {
      throw new Error('Failed to exchange code for tokens');
    }

    return response.json() as Promise<{ access_token: string; id_token: string; refresh_token?: string }>;
  }

  buildLogoutUrl(idToken: string): string {
    const params = new URLSearchParams({
      client_id: this.settings.clientId,
      logout_uri: this.settings.logoutUri,
      id_token_hint: idToken,
    });

    return `${this.settings.domain}/logout?${params.toString()}`;
  }
}
