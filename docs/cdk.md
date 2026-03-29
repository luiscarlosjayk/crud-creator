# CDK & Infrastructure Guide

This guide covers the AWS CDK infrastructure stack that deploys crud-creator to AWS Lambda + CloudFront, regardless of which language flavor you choose.

## Overview

The CDK is written in TypeScript and creates a complete, production-ready AWS infrastructure:

- **Route53** — DNS management with custom domain
- **ACM Certificate** — HTTPS support
- **Cognito User Pool** — Full authentication (MFA, passkeys, OAuth)
- **S3 Buckets** — Static assets and media uploads
- **Secrets Manager** — Encrypted credentials (database auth tokens)
- **Lambda Function** — Language-specific compute (Rust/Go/Node.js)
- **Lambda Function URL** — Public HTTP endpoint
- **CloudFront Distribution** — CDN with custom domain, caching, routing
- **S3 Deployment** — Automatic asset uploads

The stack is **parameterized by flavor** — select Rust, Go, or TypeScript via config, and the CDK automatically uses the correct Lambda builder.

## Prerequisites

Before deploying, ensure you have:

```bash
# AWS CLI configured with credentials
aws configure

# Node.js 18+
node --version

# AWS CDK CLI
npm install -g aws-cdk

# Verify CDK version
cdk --version

# Clone the repo and install CDK dependencies
cd cdk
npm install
```

### AWS Account Requirements

- An **AWS account** with CLI credentials configured
- A **Route53 hosted zone** for your domain (pre-existing, not created by CDK)
- **Sufficient IAM permissions** to create Lambda, Cognito, S3, CloudFront, etc.

## Stack Components

### Route53 + ACM

The stack expects a pre-existing **Route53 hosted zone**. It creates:
- An **A record** pointing to CloudFront distribution
- An **ACM certificate** for HTTPS (auto-validated via DNS CNAME)

```typescript
// cdk/lib/stacks/app/index.ts
const domainName = `${envConfig.domainName}.${envConfig.zoneName}`;
// e.g., "myappdev.example.com" if domainName="myappdev" and zoneName="example.com"

// Creates Route53 record and ACM certificate automatically
```

### Cognito User Pool

Fully configured with:
- **OAuth2 authorization code flow** (for third-party integrations)
- **Email-based sign-in** (no username)
- **MFA options** (optional, OTP-based)
- **Passkeys support** (WebAuthn)
- **Admin-only invitations** (no self-signup)
- **Email templates** (verification, invitation) sourced from `shared/emails/`
- **Cognito Groups** for multi-tenancy (users assigned to org groups)
- **App client** with callback URLs pointing to CloudFront domain

```typescript
const userPool = new cognito.UserPool(this, 'UserPool', {
  mfa: cognito.Mfa.OPTIONAL,
  passwordPolicy: { /* strong */ },
  accountRecovery: cognito.AccountRecovery.EMAIL_ONLY,
  selfSignUpEnabled: false, // Admin-only invitations
});

const appClient = userPool.addClient('AppClient', {
  oAuth: {
    callbackUrls: [`https://${domainName}/auth/callback`],
    logoutUrls: [`https://${domainName}`],
  },
});
```

### S3 Buckets

Two buckets are created:

1. **Assets Bucket** — Stores compiled CSS, JS, images
   - Public (CloudFront serves via origin access identity)
   - Versioning enabled
   - Lifecycle rule to delete old versions after 30 days

2. **Media Bucket** — For user uploads (optional)
   - Private (CORS-enabled for direct uploads)
   - Encryption enabled
   - Passed to Lambda via environment variable

### Secrets Manager

Database credentials (for remote Turso) are stored in Secrets Manager:

```json
{
  "db_url": "libsql://mydb-myorg.turso.io",
  "db_token": "eyJhbGc..."
}
```

Lambda retrieves via `DB_SECRET_NAME` environment variable on startup. The TypeScript flavor reads these fields from Secrets Manager using `@aws-sdk/client-secrets-manager` and passes them to `@libsql/client/web`. For local dev, credentials come from `.env` (`TURSO_CONNECTION_URL`, `TURSO_AUTH_TOKEN`).

### Lambda Function

Language-specific. Three builders available:

| Language | Builder | Runtime | Build Tool | Layer |
|----------|---------|---------|-----------|-------|
| Rust | `RustLambdaFunctionBuilder` | provided.al2023 | cargo-lambda-cdk | Lambda Web Adapter |
| Go | `GoLambdaFunctionBuilder` | provided.al2023 | @aws-cdk/aws-lambda-go-alpha | Lambda Web Adapter |
| TypeScript | `NodeLambdaFunctionBuilder` | nodejs22.x | aws-cdk-lib NodejsFunction | None (native Hono) |

Each builder handles cross-compilation, bundling, and linking the Lambda Web Adapter (where applicable).

#### Lambda Function URL

A public HTTPS endpoint is generated automatically (no API Gateway):

```
https://abcd1234.lambda-url.us-east-1.amazonaws.com/
```

However, **it's not used directly** — CloudFront sits in front and serves via the custom domain.

### CloudFront Distribution

Routes traffic:
- **`/*` → Lambda Function URL** (dynamic content)
- **`/assets/*` → S3 Bucket** (static assets, cached)

With caching policies:
- Assets: 1 year (immutable files)
- Dynamic: No caching (cache-control from Lambda)

## Configuration

### Environment-Specific Config

Each environment (dev, prod) has its own config file in `cdk/lib/config/environments/`:

#### `dev.ts`

```typescript
import type { Environment } from "../../types/environment";

const environment: Environment = {
    orgName: "myorg",              // Your organization name (for naming AWS resources)
    envName: "dev",                // Environment name (dev, staging, prod)
    appName: "myapp",              // Application name
    flavor: "rust",                // "rust" | "go" | "typescript"
    region: "us-east-1",           // AWS region
    provisionedConcurrencyEnabled: false, // Lambda provisioned concurrency (for always-hot)
    logLevel: "debug",             // Log level for Lambda
    domainName: "myappdev",        // Subdomain (e.g., myappdev.example.com)
    zoneName: "example.com",       // Route53 hosted zone
};

export default environment;
```

#### Key Fields Explained

- **`flavor`** — Changes which Lambda builder is used. Must match your chosen flavor directory (`rust/`, `go/`, or `typescript/`).
- **`domainName`** + **`zoneName`** — Combined form the full domain. Requires pre-existing Route53 zone.
- **`provisionedConcurrencyEnabled`** — Keep false for dev. Set true for prod to ensure fast cold starts.
- **`logLevel`** — Passed to Lambda as env var; controls verbosity.

### Adding a New Environment

Copy `dev.ts` to `prod.ts`, adjust values:

```typescript
// cdk/lib/config/environments/prod.ts
const environment: Environment = {
    orgName: "myorg",
    envName: "prod",
    appName: "myapp",
    flavor: "rust",                // Same flavor as dev (can't mix in one CDK app)
    region: "us-east-1",
    provisionedConcurrencyEnabled: true,  // Provisioned concurrency for prod
    logLevel: "info",              // Less verbose in production
    domainName: "myapp",           // No "dev" suffix for prod
    zoneName: "example.com",
};
```

Then deploy via:

```bash
cdk deploy --context env=prod
```

## Deploying Your App

### Prerequisites Checklist

Before first deploy:

1. **Ensure a Route53 hosted zone exists** for your domain
   ```bash
   aws route53 list-hosted-zones
   # Look for your zone (e.g., example.com)
   ```

2. **Set your config** (`cdk/lib/config/environments/dev.ts`)
   - Update `orgName`, `appName`, `domainName`, `zoneName`
   - Set `flavor` to your chosen flavor

3. **Build your app** (flavor-specific)
   ```bash
   # Rust
   cd rust && cargo lambda build --arm64 && cd ..

   # Go
   cd go && CGO_ENABLED=1 GOOS=linux GOARCH=arm64 go build -o bootstrap ./cmd/server && cd ..

   # TypeScript
   cd typescript && npm run build-lambda && cd ..
   ```

### First-Time Deployment (Two Stages)

The first deploy to a new environment requires two stages because Cognito custom domains need the ACM certificate to be fully validated before they can be created:

```bash
cd cdk && npm install && npm run build

# Stage 1: Deploy without Cognito domain (creates cert, infra, Lambda, CloudFront)
npm run cdk:deploy -- --context skipCognitoDomain=true [--profile <aws-profile>]

# Stage 2: Add Cognito domain, managed login branding, auth DNS record
npm run cdk:deploy [-- --profile <aws-profile>]
```

The `skipCognitoDomain` context variable is checked in the stack via `this.node.tryGetContext("skipCognitoDomain")`.

### Subsequent Deployments

After the first two-stage deploy, a single command is sufficient:

```bash
cd cdk && npm run build && npm run cdk:deploy [-- --profile <aws-profile>]
```

### Post-Deployment

1. **Wait for certificate validation** (~5 minutes)
   - ACM certificate is validated via DNS CNAME automatically

2. **Update Turso credentials in Secrets Manager** (CDK creates the secret with placeholder values)
   ```bash
   aws secretsmanager update-secret \
     --secret-id myorg-myapp-dev-db-secret \
     --secret-string '{"db_url":"libsql://mydb-myorg.turso.io", "db_token":"eyJhbGc..."}'
   ```

3. **Create first Cognito user**
   ```bash
   aws cognito-idp admin-create-user \
     --user-pool-id us-east-1_xxx \
     --username alice@example.com \
     --message-action SUPPRESS \
     --temporary-password TempPass123!
   ```

4. **Update Lambda environment** (if using remote DB)
   ```bash
   aws lambda update-function-configuration \
     --function-name myorg-myapp-dev-function \
     --environment Variables={DB_SECRET_NAME=myorg-myapp-dev-db}
   ```

5. **Test your domain**
   ```bash
   curl https://myappdev.example.com
   ```

## Cognito User Pool Setup

The stack creates a Cognito User Pool with sensible defaults. Important features:

### Email Templates

Email templates for verification and invitation are sourced from `shared/emails/`:

- **`verification.html`** — Sent when user requests verification
- **`invitation.html`** — Sent when admin invites user

The stack uploads these templates to Cognito automatically.

### MFA Configuration

By default, MFA is **optional**:

```typescript
mfa: cognito.Mfa.OPTIONAL,
```

To require MFA for all users:

```typescript
mfa: cognito.Mfa.REQUIRED,
```

To disable MFA:

```typescript
mfa: cognito.Mfa.OFF,
```

### Passkeys Support

Passkeys (WebAuthn) are enabled by default. Users can register a passkey as an additional sign-in method.

### Admin-Only Invitations

Self-signup is disabled. Users must be invited by an admin:

```typescript
selfSignUpEnabled: false,
```

To create users programmatically:

```bash
# Admin creates user with temporary password
aws cognito-idp admin-create-user \
  --user-pool-id $USER_POOL_ID \
  --username alice@example.com \
  --message-action SUPPRESS

# User sets permanent password on first login
```

## Environment Variables Passed to Lambda

The Lambda function receives these environment variables from CDK:

```bash
APP_ENV=dev|prod                    # From config.envName
LOG_LEVEL=debug|info                # From config.logLevel
COGNITO_USER_POOL_ID=us-east-1_xxx  # Automatically set
COGNITO_CLIENT_ID=xxx               # Automatically set
COGNITO_CLIENT_SECRET=xxx           # Automatically set
COGNITO_DOMAIN=https://auth.myappdev.example.com    # Full URL with https://
COGNITO_REGION=us-east-1            # From config.region
COGNITO_REDIRECT_URI=https://myappdev.example.com/auth/callback # Auto-generated
COGNITO_LOGOUT_URI=https://myappdev.example.com
DB_SECRET_NAME=myorg-myapp-dev-db   # For remote Turso credentials
MEDIA_BUCKET_NAME=myorg-myapp-dev-media # S3 bucket for uploads
```

**Note:** For local development, you need to manually create a `.env` file with Cognito settings. In Lambda, the stack injects these automatically.

## The Domain Chicken-and-Egg Problem

Why is a custom domain required before deploy?

CloudFront needs to know its domain at stack synthesis time:
- It generates TLS certificates with that domain
- It sets Cognito callback URLs to that domain
- It configures CloudFront distribution with that domain

Lambda's Function URL is generated **at deploy time**, so we can't use it as a callback URL.

**Solution:** Require a pre-existing Route53 zone and custom domain in config. This breaks the circular dependency.

## Language-Specific Lambda Builders

### RustLambdaFunctionBuilder

Uses `cargo-lambda-cdk` to build Rust for Lambda:

```typescript
// src/cdk/constructs/lambda/rust-lambda-function-builder.ts
export class RustLambdaFunctionBuilder extends LambdaFunctionBuilderBase {
  build(scope: Construct, props: BuilderProps) {
    return new RustFunction(this, 'Function', {
      entry: '../rust/packages/website',
      runtime: lambda.Runtime.PROVIDED_AL2023,
      architecture: lambda.Architecture.ARM_64,
      layers: [
        lambda.LayerVersion.fromLayerVersionArn(
          this,
          'WebAdapterLayer',
          'arn:aws:lambda:...:layers/aws-lambda-web-adapter-arm64:latest'
        ),
      ],
      environment: { ...props.environment },
    });
  }
}
```

### GoLambdaFunctionBuilder

Uses `@aws-cdk/aws-lambda-go-alpha` with Docker bundling for CGO:

```typescript
export class GoLambdaFunctionBuilder extends LambdaFunctionBuilderBase {
  build(scope: Construct, props: BuilderProps) {
    return new go.GoFunction(this, 'Function', {
      entry: '../go',
      runtime: lambda.Runtime.PROVIDED_AL2023,
      architecture: lambda.Architecture.ARM_64,
      bundling: {
        dockerImage: DockerImage.fromRegistry('golang:1.23-amazonlinux2023'),
        command: ['bash', '-c', 'yum install -y gcc && go build -o bootstrap ./cmd/server'],
      },
      layers: [
        lambda.LayerVersion.fromLayerVersionArn(
          this,
          'WebAdapterLayer',
          'arn:aws:lambda:...:layers/aws-lambda-web-adapter-arm64:latest'
        ),
      ],
      environment: { ...props.environment },
    });
  }
}
```

### NodeLambdaFunctionBuilder

Uses `aws-cdk-lib` NodejsFunction with esbuild. No Web Adapter needed (Hono handles Lambda natively).

The TypeScript flavor uses `@libsql/client/web` (pure JS HTTP client) for the Turso database, which eliminates all native binding/cross-platform issues. The bundling config marks `@libsql/client` as external and installs it via `afterBundling` so the `/web` subpath is available at runtime:

```typescript
.withBundling({
    format: nodejsLambda.OutputFormat.ESM,
    mainFields: ["module", "main"],
    banner: 'import { createRequire } from "module"; const require = createRequire(import.meta.url);',
    externalModules: ["@libsql/client"],
    commandHooks: {
        afterBundling: (_inputDir, outputDir) => [
            `cd "${outputDir}" && npm init -y --silent 2>/dev/null && npm install @libsql/client --omit=dev --no-package-lock`,
        ],
    },
})
```

## Destroying Your Stack

To delete all AWS resources (CloudFormation, Lambda, Cognito, etc.):

```bash
cdk destroy
```

This is destructive and cannot be undone. Use with caution.

## Troubleshooting

### Certificate Validation Stuck

CloudFront certificate validation can take 5-10 minutes. Check status:

```bash
aws acm describe-certificate --certificate-arn <arn> --region us-east-1
```

### Lambda Function Cold Starts

Go flavor cold starts are slow due to CGO initialization. Mitigate with provisioned concurrency:

```typescript
// In config
provisionedConcurrencyEnabled: true
```

### Cognito Redirect URI Mismatch

Ensure callback URL in `.env` matches the domain configured in CDK:

```bash
# .env (local dev)
COGNITO_REDIRECT_URI=http://localhost:5173/auth/callback

# Lambda (production, auto-injected by CDK)
COGNITO_REDIRECT_URI=https://myappdev.example.com/auth/callback
```

## Next Steps

1. Clone crud-creator
2. Delete the flavors you don't need (keep only Rust, Go, or TypeScript)
3. Update `cdk/lib/config/environments/dev.ts` with your settings
4. Build your chosen flavor for Lambda
5. Run `cdk deploy` from the `cdk/` directory
6. Wait for CloudFront to become available (~10 minutes)
7. Visit your domain and set up your first Cognito user
