import { Hono } from 'hono';
import { setCookie, getCookie } from 'hono/cookie';
import { getCognitoSettings, CognitoIDPService } from '../auth/cognito';

export const authRoutes = new Hono();

authRoutes.get('/login', (c) => {
  const cognitoSettings = getCognitoSettings();
  const state = Math.random().toString(36).substring(7);

  const service = new CognitoIDPService(cognitoSettings);
  const authUrl = service.buildAuthUrl(state);

  // Store state in a secure cookie for verification
  setCookie(c, 'oauth_state', state, {
    maxAge: 600,
    httpOnly: true,
    secure: process.env.NODE_ENV === 'production',
    sameSite: 'Lax',
  });

  return c.redirect(authUrl);
});

authRoutes.get('/callback', async (c) => {
  const code = c.req.query('code');
  const state = c.req.query('state');
  const storedState = getCookie(c, 'oauth_state');

  if (!code || !state || state !== storedState) {
    return c.json({ error: 'Invalid callback parameters' }, 400);
  }

  try {
    const cognitoSettings = getCognitoSettings();
    const service = new CognitoIDPService(cognitoSettings);
    const tokens = await service.exchangeCodeForTokens(code);

    // Store tokens in secure httpOnly cookies
    setCookie(c, 'access_token', tokens.access_token, {
      maxAge: 3600,
      httpOnly: true,
      secure: process.env.NODE_ENV === 'production',
      sameSite: 'Lax',
    });

    if (tokens.id_token) {
      setCookie(c, 'id_token', tokens.id_token, {
        maxAge: 3600,
        httpOnly: true,
        secure: process.env.NODE_ENV === 'production',
        sameSite: 'Lax',
      });
    }

    if (tokens.refresh_token) {
      setCookie(c, 'refresh_token', tokens.refresh_token, {
        maxAge: 2592000, // 30 days
        httpOnly: true,
        secure: process.env.NODE_ENV === 'production',
        sameSite: 'Lax',
      });
    }

    return c.redirect('/');
  } catch (error) {
    console.error('Token exchange error:', error);
    return c.json({ error: 'Token exchange failed' }, 400);
  }
});

authRoutes.get('/logout', async (c) => {
  const cognitoSettings = getCognitoSettings();
  const idToken = getCookie(c, 'id_token');

  // Clear cookies
  setCookie(c, 'access_token', '', { maxAge: 0 });
  setCookie(c, 'id_token', '', { maxAge: 0 });
  setCookie(c, 'refresh_token', '', { maxAge: 0 });

  if (idToken) {
    const service = new CognitoIDPService(cognitoSettings);
    const logoutUrl = service.buildLogoutUrl(idToken);
    return c.redirect(logoutUrl);
  }

  return c.redirect('/');
});
