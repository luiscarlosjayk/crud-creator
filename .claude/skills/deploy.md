---
description: "Deploy the application to AWS via CDK (runs in sub-agent to protect context)"
user-invocable: true
argument-description: "[env] — optional environment name, defaults to 'dev'"
---

# Deploy

Deploy the crud-creator application to AWS using the CDK stack. This runs in a sub-agent to protect the main conversation from verbose CloudFormation output.

## Arguments

`$ARGUMENTS` is an optional environment name. Defaults to `dev` if not provided.

## Pre-flight

**IMPORTANT**: Before spawning the agent, warn the user:

> This will deploy to AWS environment **{env}**. This creates/updates real AWS resources (Lambda, CloudFront, Cognito, S3, etc.) which may incur costs. Continue?

Only proceed if the user confirms.

## Execution

**You MUST use the Agent tool** to spawn a sub-agent for this task. CDK deployment streams CloudFormation events for 5-15 minutes and would flood the main conversation context.

Spawn the agent with this prompt (fill in the env):

---

You are deploying the crud-creator application to AWS using the CDK stack.

**Environment**: {env}

### CDK expertise

You have expertise in AWS CDK v2 (TypeScript). If you encounter CDK-specific errors, use the context7 MCP tool to look up current documentation:
1. First call `resolve-library-id` with query "aws-cdk-lib" to get the library ID
2. Then call `query-docs` with that library ID and a relevant topic query

Reference: https://docs.aws.amazon.com/cdk/api/v2/docs/aws-construct-library.html

### Steps

1. **Check prerequisites**:
   - Verify `cdk/` directory exists
   - Check that AWS credentials are configured (`aws sts get-caller-identity`)
   - Read `cdk/lib/config/environments/{env}.ts` to confirm the environment config exists

2. **Build**:
   ```bash
   cd cdk && npm install && npm run build 2>&1
   ```
   If the build fails, diagnose TypeScript errors. Read the failing files, fix them, and rebuild. Use context7 to look up CDK API changes if needed.

3. **Deploy**:
   ```bash
   cd cdk && npx cdk deploy --require-approval never 2>&1
   ```
   Use a timeout of 600000ms (10 minutes) for this command.

4. **Extract outputs**:
   If deployment succeeds, run:
   ```bash
   cd cdk && npx cdk metadata 2>&1
   ```
   Or parse the deploy output for stack outputs (CloudFront URL, Cognito User Pool ID, etc.)

### Error handling

If deployment fails:
- Parse the CloudFormation error events
- Identify the root cause (resource creation failure, permission issue, circular dependency, etc.)
- Use context7 to look up relevant CDK docs for the failing construct
- Suggest specific fixes

### Report back

Return a concise summary:
- **Status**: Success / Failed
- **Environment**: {env}
- **Stack outputs** (if successful):
  - CloudFront URL
  - Cognito User Pool ID
  - Cognito Client ID
  - Lambda Function URL
  - Any other outputs
- **Errors** (if failed): Root cause and suggested fix
- **Duration**: Approximate deploy time

---

After the agent completes, relay its summary to the user.
