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
- **Rust**: `RustLambdaFunctionBuilder` using `cargo-lambda-cdk`. Lambda Web Adapter layer. Runtime: `PROVIDED_AL2023`.
- **Go**: `GoLambdaFunctionBuilder` using `@aws-cdk/aws-lambda-go-alpha`. Lambda Web Adapter layer. Runtime: `PROVIDED_AL2023`. Docker bundling via `go-bundling.Dockerfile` (Amazon Linux 2023) for CGO/glibc compatibility.
- **TypeScript**: `NodeLambdaFunctionBuilder` using `aws-lambda-nodejs`. No Web Adapter layer.

## Go CGO / glibc Compatibility
The Go flavor uses `go-libsql` which requires CGO. CGO dynamically links against glibc, so the build environment's glibc must match the Lambda runtime's glibc. Both must use Amazon Linux 2023 (glibc 2.34):
- Build: `go-bundling.Dockerfile` based on `public.ecr.aws/amazonlinux/amazonlinux:2023`
- Runtime: `lambda.Runtime.PROVIDED_AL2023`
- Do NOT use Debian/Ubuntu build images — they ship newer glibc that is incompatible with Lambda.

## Function Name
Do NOT set explicit `functionName` on Lambda builders. Let CloudFormation auto-generate names. Hardcoded names cause collisions when switching between language builders (e.g., Rust → Go) because different CDK constructs share the same stack.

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
