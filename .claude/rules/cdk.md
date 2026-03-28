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
npm run cdk:deploy     # Deploy stack
npm run cdk:destroy    # Destroy stack
```
