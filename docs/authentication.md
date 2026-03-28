# Authentication Guide

This guide covers the complete Cognito authentication flow implemented in all three flavors of crud-creator.

## Overview

All flavors implement:

- **OAuth2 Authorization Code Flow** — Secure server-to-server token exchange
- **Cognito Hosted UI** — Managed login page with MFA, passkeys, etc.
- **JWT Validation** — JWKS-based token verification with caching
- **HTTP-Only Cookies** — Secure token storage (not accessible to JavaScript)
- **Multi-Tenancy via Groups** — Cognito groups map to organizations
- **Token Refresh** — Silent refresh when access token expires

The flow is standard OAuth2, adapted for a traditional server-rendered web app.

## Running Without Cognito (AUTH_DISABLED)

Set `AUTH_DISABLED=true` in `.env` to bypass Cognito entirely. This is the default in `.env.example` for local development.

When disabled, the auth middleware injects mock claims for all protected routes:
- **sub**: `local-dev-user`
- **email**: `dev@localhost`
- **cognito_group**: `default` (maps to the auto-seeded Default Organization)

Cognito environment variables (`COGNITO_*`) are not required when auth is disabled. When `AUTH_DISABLED` is not set or is `false`, Cognito is mandatory and the app will crash at startup if the `COGNITO_*` variables are missing.

## Authentication Flow

### Step-by-Step

```
1. User visits protected route
   ↓
2. Middleware checks for valid access token cookie
   ↓
   NO TOKEN → Redirect to /auth/login
   ↓
3. /auth/login generates CSRF state
   ↓
4. Redirect to Cognito Hosted UI
   ↓
5. User authenticates (password, MFA, passkey)
   ↓
6. Cognito redirects to /auth/callback?code=...&state=...
   ↓
7. Handler validates state (CSRF protection)
   ↓
8. Handler exchanges code for tokens (server-to-server, backend)
   ↓
9. Tokens: access_token (JWT), id_token (JWT), refresh_token
   ↓
10. Handler sets access_token in HTTP-only cookie
   ↓
11. Handler redirects to dashboard
   ↓
12. Subsequent requests include cookie
   ↓
13. Middleware validates JWT from cookie
   ↓
14. Extract UserClaims, OrgContext from JWT
   ↓
15. Handler proceeds with authenticated request
```

### Token Exchange Sequence

The critical security step is server-to-server token exchange:

```
Browser              Your Server          Cognito IdP
  │                       │                    │
  ├──/callback code ─────→ │                    │
  │                        │                    │
  │                        ├─ POST token ──────→ │
  │                        │ (code, client_id,  │
  │                        │  client_secret)    │
  │                        │                    │
  │                        │ ←─ access_token ──┤
  │                        │    id_token        │
  │                        │    refresh_token   │
  │                        │                    │
  │ ←─ Set-Cookie ────────┤                    │
  │   (access_token)       │                    │
```

The `client_secret` is **never exposed to the browser** — only the server knows it. This prevents token theft in the browser.

## JWT Validation

### JWKS Caching Strategy

Cognito publishes public keys at a well-known JWKS endpoint:

```
https://{cognito-domain}/.well-known/jwks.json
```

Response:
```json
{
  "keys": [
    {
      "kid": "key-1",
      "kty": "RSA",
      "use": "sig",
      "n": "...",
      "e": "AQAB",
      "alg": "RS256"
    },
    {
      "kid": "key-2",
      ...
    }
  ]
}
```

### Caching Implementation

Fetch and cache JWKS at startup:

```rust
// Rust example
let jwks = JwksCache::fetch_and_cache(&settings).await?;
app_state.jwks = Arc::new(jwks);

pub struct JwksCache {
    keys: HashMap<String, JsonWebKey>,
    fetched_at: Instant,
}

impl JwksCache {
    pub async fn fetch_and_cache(settings: &CognitoSettings) -> Result<Self> {
        let url = format!("https://{domain}/.well-known/jwks.json", domain = settings.domain);
        let response: JwksResponse = reqwest::get(&url).await?.json().await?;

        let keys: HashMap<String, JsonWebKey> = response.keys
            .into_iter()
            .map(|key| (key.kid.clone(), key))
            .collect();

        Ok(JwksCache {
            keys,
            fetched_at: Instant::now(),
        })
    }

    pub async fn validate_token(&self, token: &str) -> Result<UserClaims> {
        let header = decode_header(token)?;
        let key = self.keys.get(&header.kid)
            .ok_or(JwkError::KeyNotFound)?;

        // Validate RS256 signature using key
        let claims = verify_rs256(token, key)?;
        Ok(claims)
    }
}
```

### Cache Invalidation

If a JWT has an unknown `kid` (key ID), refresh the JWKS cache:

```rust
match jwks.validate_token(token).await {
    Ok(claims) => Ok(claims),
    Err(JwkError::KeyNotFound) => {
        // Unknown key, refresh JWKS
        let fresh_jwks = JwksCache::fetch_and_cache(&settings).await?;
        *jwks_arc.write().unwrap() = fresh_jwks;
        jwks.validate_token(token).await
    }
    Err(e) => Err(e),
}
```

### JWT Claims Structure

A valid `access_token` from Cognito contains:

```json
{
  "sub": "user-uuid",                      // Subject (user ID)
  "email": "alice@example.com",            // Email
  "email_verified": true,
  "cognito:username": "alice@example.com",
  "cognito:groups": ["org-1", "org-2"],    // Group membership for multi-tenancy
  "aud": "client_id",                      // Audience (your app's client ID)
  "iss": "https://cognito-idp.region.amazonaws.com/pool-id",  // Issuer
  "token_use": "access",                   // Token type
  "exp": 1700000000,                       // Expiration timestamp
  "iat": 1699900000                        // Issued at
}
```

### Validation Steps

1. **Decode token header** to get `kid` (key ID)
2. **Look up key in JWKS** by `kid`
3. **Verify RS256 signature** using the public key
4. **Verify claims**:
   - `iss` == Cognito domain
   - `client_id` (in `aud`) == your app's client ID
   - `token_use` == "access"
   - `exp` > now (not expired)

### Rust Example

```rust
// cognito/jwks.rs
pub async fn validate_jwt(token: &str, settings: &CognitoSettings, cache: &JwksCache) -> Result<UserClaims, AuthError> {
    // Decode without verification to get header
    let header = jsonwebtoken::decode_header(token)
        .map_err(|_| AuthError::InvalidToken)?;

    // Get the key by kid
    let key = cache.keys.get(&header.kid)
        .ok_or(AuthError::KeyNotFound)?;

    // Convert JWK to DecodingKey
    let decoding_key = jsonwebtoken::DecodingKey::from_jwk(key)
        .map_err(|_| AuthError::InvalidKey)?;

    // Verify and decode
    let token_data = jsonwebtoken::decode::<UserClaims>(
        token,
        &decoding_key,
        &jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::RS256),
    )?;

    // Verify specific claims
    let claims = &token_data.claims;

    if !claims.iss.contains(settings.domain) {
        return Err(AuthError::InvalidIssuer);
    }

    if claims.token_use != "access" {
        return Err(AuthError::InvalidTokenUse);
    }

    Ok(claims)
}
```

## Token Refresh

When the `access_token` expires (typically 1 hour), the `refresh_token` can obtain a new one without user interaction.

### Refresh Flow

```
Browser              Your Server          Cognito IdP
  │                       │                    │
  ├─ Request ────────────→ │                    │
  │                        │                    │
  │                        │ (Check token)      │
  │                        │ Token expired      │
  │                        │                    │
  │                        ├─ POST token ──────→ │
  │                        │ (refresh_token,    │
  │                        │  client_id,        │
  │                        │  client_secret)    │
  │                        │                    │
  │                        │ ←─ new access_token│
  │                        │                    │
  │                        │ (Retry original)   │
  │                        │                    │
  │ ←─ Response ──────────┤                    │
```

### Implementation

Check token expiration in middleware:

```rust
// cognito/middleware.rs
pub async fn auth_middleware(
    req: Request,
    next: Next,
    state: State<AppState>,
) -> Result<Response, AuthError> {
    let token = extract_token_from_cookie(&req)?;

    // Try to validate
    let claims = match validate_jwt(&token, &state.settings, &state.jwks).await {
        Ok(c) => c,
        Err(AuthError::TokenExpired) => {
            // Token expired, try refresh
            let refresh_token = extract_refresh_token(&req)?;
            let new_token = exchange_refresh_token(&refresh_token, &state.settings).await?;

            // Update cookie with new token
            let cookie = cookie::build("access_token", &new_token)
                .secure(true)
                .http_only(true)
                .same_site(SameSite::Lax)
                .build();

            // Validate new token
            validate_jwt(&new_token, &state.settings, &state.jwks).await?
        }
        Err(e) => return Err(e),
    };

    // Insert claims into request
    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}
```

## Multi-Tenancy via Cognito Groups

Organizations map to Cognito groups. Users belong to one or more groups (organizations).

### Cognito Groups

Admin creates groups in Cognito User Pool:

```bash
# Group: org-1 (Acme Corp)
# Group: org-2 (Widget Inc)
```

When a user is added to a group, their `id_token` and `access_token` include:

```json
{
  "cognito:groups": ["org-1"]
}
```

### OrgContext Extraction

Middleware extracts the organization context from group membership:

```rust
// cognito/org_context.rs
pub struct OrgContext {
    pub org_id: u64,
}

pub fn extract_org_context(claims: &UserClaims) -> Result<OrgContext, AuthError> {
    let groups = &claims.cognito_groups;

    if groups.is_empty() {
        return Err(AuthError::NoOrganization);
    }

    // Assume first group is the org
    // In a more complex system, the user might choose which org
    let org_name = &groups[0];
    let org_id = parse_org_id(org_name)?;  // "org-1" -> 1

    Ok(OrgContext { org_id })
}

fn parse_org_id(org_name: &str) -> Result<u64, AuthError> {
    // Map group name to org ID
    // This could query the DB or use a lookup table
    // For this template: "org-{id}" -> {id}
    let id_str = org_name.strip_prefix("org-")
        .ok_or(AuthError::InvalidOrgName)?;
    u64::from_str(id_str).map_err(|_| AuthError::InvalidOrgName)
}
```

### Service Layer Usage

Services use `OrgContext` to scope queries:

```rust
pub async fn list(
    repo: &Repository,
    org_context: &OrgContext,
) -> Result<Vec<Item>> {
    // Fetch items only for this org
    repo.get_targets::<Item>(org_context.org_id, "has_item").await
}
```

### Handler Integration

Handlers extract both claims and org context:

```rust
pub async fn list_items(
    State(state): State<AppState>,
    claims: UserClaims,           // From middleware
    org_context: OrgContext,      // From middleware
) -> Result<impl IntoResponse> {
    let service = ItemService;
    let items = service.list(&state.repo, &org_context).await?;

    Ok(Html(ItemListPage { items }))
}
```

## Cookie Security

Access tokens are stored in **HTTP-only, Secure cookies**:

```rust
// auth/middleware.rs or routes/auth.rs
let cookie = cookie::build("access_token", &token)
    .secure(true)           // Only sent over HTTPS
    .http_only(true)        // Not accessible to JavaScript (XSS protection)
    .same_site(SameSite::Lax) // Not sent to cross-site requests (CSRF protection)
    .path("/")              // Sent on all paths
    .max_age(Duration::hours(1))
    .build();

response.cookies_mut().add(cookie);
```

This prevents:
- **XSS attacks** — JavaScript can't read the token
- **CSRF attacks** — Token not sent to cross-site requests
- **Man-in-the-middle** — Token only sent over HTTPS

## Public vs Protected Paths

The auth middleware applies to all routes except those explicitly excluded.

### Rust Example

```rust
// routes/mod.rs
pub fn create_router(state: AppState) -> Router {
    Router::new()
        // Public routes (no middleware)
        .route("/health", get(health::health))
        .route("/auth/login", get(auth::login))
        .route("/auth/callback", get(auth::callback))
        .route("/auth/logout", post(auth::logout))

        // Protected routes (middleware applied)
        .nest(
            "/",
            Router::new()
                .route("/", get(dashboard::dashboard))
                .route("/item", get(item::list::list))
                .nest("/item", item::router())
                .layer(middleware::from_fn_with_state(
                    state.clone(),
                    auth_middleware,
                ))
        )
        .with_state(state)
}
```

### Adding New Public Paths

Add before the middleware layer:

```rust
Router::new()
    .route("/public/page", get(public_handler))
    .nest("/", protected_router.layer(middleware))
```

## Cognito User Pool Configuration

The CDK creates a fully configured User Pool. Key settings:

### Password Policy

```typescript
// Strong passwords required
passwordPolicy: {
    minLength: 12,
    requireLowercase: true,
    requireUppercase: true,
    requireDigits: true,
    requireSymbols: true,
}
```

### MFA

Optional OTP-based MFA:

```typescript
mfa: cognito.Mfa.OPTIONAL,
```

Users can enroll in MFA on their account settings page.

### Passkeys (WebAuthn)

Passkeys are enabled by default. Users can register a passkey as an additional sign-in method.

### Email Verification

When a user signs up or changes email, Cognito sends a verification link:

```html
<!-- shared/emails/verification.html -->
<a href="https://cognito-idp.region.amazonaws.com/verify?code=...">
    Verify your email
</a>
```

### Admin-Only Invitations

Self-signup is disabled. Users must be invited by admin:

```bash
# Admin creates user
aws cognito-idp admin-create-user \
  --user-pool-id us-east-1_xxx \
  --username alice@example.com \
  --message-action SUPPRESS

# Then admin sends custom email with password reset link
# User sets permanent password on first login
```

Or use Cognito's email template:

```bash
# Let Cognito send invitation email
aws cognito-idp admin-create-user \
  --user-pool-id us-east-1_xxx \
  --username alice@example.com \
  --message-action RESEND
```

User receives email with temporary password, resets on first login.

## Logout

Logout clears the access token cookie and invalidates the refresh token:

```rust
pub async fn logout(res: &mut impl Response) -> impl IntoResponse {
    // Clear cookie
    let cookie = cookie::build("access_token", "")
        .max_age(Duration::seconds(0))
        .build();
    res.cookies_mut().remove(cookie);

    // Optional: Call Cognito logout endpoint
    // GET https://{domain}/logout?client_id=xxx&logout_uri=xxx

    Redirect::to("/")
}
```

## Troubleshooting

### "Invalid redirect_uri"

Ensure the redirect URI in `.env` (local) and CDK config (production) matches exactly:

```bash
# Local
COGNITO_REDIRECT_URI=http://localhost:5173/auth/callback

# Production (auto-set by CDK)
COGNITO_REDIRECT_URI=https://myappdev.example.com/auth/callback
```

### "Invalid client_secret"

Use the correct client secret from Cognito console. It's long (~50 chars), not the client ID.

### "Token is not valid yet"

The server clock might be out of sync. Ensure your server has NTP enabled:

```bash
ntpstat  # Check if NTP is synchronized
```

### JWKS Cache Stale

By default, JWKS cache never expires. To refresh periodically:

```rust
pub struct JwksCache {
    keys: HashMap<String, JsonWebKey>,
    fetched_at: Instant,
}

impl JwksCache {
    fn is_stale(&self) -> bool {
        self.fetched_at.elapsed() > Duration::hours(1)
    }
}

// In validation:
if cache.is_stale() {
    // Refresh
}
```

## Summary

The auth flow provides:

- **Security** — OAuth2 with server-to-server token exchange, HTTP-only cookies
- **Simplicity** — Cognito Hosted UI handles complexity (MFA, passkeys, verification)
- **Scalability** — JWKS caching and token refresh for performance
- **Multi-tenancy** — Cognito groups map to organizations
- **Developer Experience** — Middleware extracts claims, handlers just use them

All three flavors implement this identically, with language-specific syntax variations.
