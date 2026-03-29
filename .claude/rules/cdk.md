---
description: Rules for working with the CDK infrastructure
globs: ["cdk/**"]
---

# CDK Rules

## Structure
- CDK is always TypeScript regardless of the app language
- Language selection via `environment.language` field in config
- Lambda builders inherit from `LambdaFunctionBuilder` base class

## Language-Specific Builders
- **Rust**: `RustLambdaFunctionBuilder` using `cargo-lambda-cdk`. Lambda Web Adapter layer.
- **Go**: `GoLambdaFunctionBuilder` using `@aws-cdk/aws-lambda-go-alpha`. Lambda Web Adapter layer. Docker bundling for CGO.
- **TypeScript**: `NodeLambdaFunctionBuilder` using `aws-lambda-nodejs`. No Web Adapter layer.

## Critical: Domain Dependency
A custom domain via Route53 is required to break the circular dependency:
- CloudFront needs a known domain name
- Cognito callback URLs need the CloudFront domain
- Lambda Function URL is only generated at deploy time
The Route53 hosted zone must exist BEFORE first deploy.

## Two-Stage First Deployment
The first deploy to a new environment requires two stages because Cognito custom domains need the ACM certificate to be fully validated before they can be created:

1. **Stage 1**: Deploy with `--context skipCognitoDomain=true` — creates all resources except Cognito domain, auth DNS record, and managed login branding.
2. **Stage 2**: Deploy again without the flag — adds Cognito custom domain, Route53 auth record, and managed login branding.

Subsequent deploys only need a single `npm run cdk:deploy`. The `skipCognitoDomain` context variable is checked in the stack via `this.node.tryGetContext("skipCognitoDomain")`.

## Environment Variables
All Lambda functions receive:
- AWS_LAMBDA_EXEC_WRAPPER=/opt/bootstrap (Rust/Go only)
- AWS_LWA_PORT=5173 (Rust/Go only)
- COGNITO_* settings
- DB_SECRET_NAME
- MEDIA_BUCKET_NAME
- APP_ENV, LOG_LEVEL

## Naming Convention
All AWS resources use: `{appName}-{envName}-{resourceName}` via `getNamePrefixed()`.

## Deploy Commands
```bash
npm run build          # Compile TypeScript
npm run cdk:deploy     # Deploy stack (use -- --profile <name> for specific AWS profile)
npm run cdk:destroy    # Destroy stack

# First-time deploy (two stages):
npm run cdk:deploy -- --context skipCognitoDomain=true [--profile <aws-profile>]
npm run cdk:deploy [-- --profile <aws-profile>]
```
