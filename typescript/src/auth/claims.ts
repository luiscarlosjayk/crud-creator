export interface UserClaims {
  sub: string;
  username: string;
  email: string;
  email_verified: boolean;
  aud: string;
  token_use: 'access' | 'id';
  auth_time: number;
  exp: number;
  iat: number;
  jti: string;
  cognito_username: string;
  'cognito:groups'?: string[];
  [key: string]: unknown;
}
