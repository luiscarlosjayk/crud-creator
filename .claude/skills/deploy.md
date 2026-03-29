---
description: "Deploy the application to AWS via CDK"
user-invocable: true
argument-description: "[env] — optional environment name, defaults to 'dev'"
---

# Deploy

Deploy the crud-creator application to AWS using the CDK stack. This delegates to the `cdk-deployer` agent to protect the main conversation from verbose CloudFormation output.

## Arguments

`$ARGUMENTS` is an optional environment name. Defaults to `dev` if not provided.

## Setup: AWS Profile

Before deploying, check if a local AWS profile is already configured for this project:

1. Read `.claude/deploy-config.local.json` if it exists. It has the format:
   ```json
   { "awsProfile": "my-profile" }
   ```

2. If the file does **not** exist, ask the user:
   > Do you want to use a specific AWS CLI profile for deployments? (yes/no)

   - If **yes**, ask: *Which profile?* and store it:
     ```json
     { "awsProfile": "<user-provided-profile>" }
     ```
     Write this to `.claude/deploy-config.local.json`.

   - If **no**, write `{ "awsProfile": null }` to `.claude/deploy-config.local.json` (uses default credentials).

3. **This file must NEVER be committed** — it is gitignored and contains user-specific configuration.

## Pre-flight

Check `cdk/lib/config/environments/{env}.ts` to identify the configured language. If it's `go`, remind the user that:
- Go requires Docker for Lambda builds (CGO cross-compilation via `go-bundling.Dockerfile`)
- The build image and runtime must both use Amazon Linux 2023 for glibc compatibility

**IMPORTANT**: Before spawning the agent, warn the user:

> This will deploy to AWS environment **{env}**. This creates/updates real AWS resources (Lambda, CloudFront, Cognito, S3, etc.) which may incur costs. Continue?

Only proceed if the user confirms.

## Execution

**You MUST use the Agent tool** to spawn a sub-agent for this task. Use `subagent_type: "cdk-deployer"` to delegate to the dedicated deployment agent.

Pass the resolved environment and AWS profile to the agent prompt:

```
Deploy crud-creator to AWS.

Environment: {env}
AWS Profile: {awsProfile or "default (no --profile flag)"}
```

After the agent completes, relay its summary to the user.
