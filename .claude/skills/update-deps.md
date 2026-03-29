---
description: "Update dependencies to latest versions for a flavor or CDK, audit for vulnerabilities, and report changes"
user-invocable: true
argument-description: "<target> — one of: rust, go, typescript, cdk, all"
---

# Update Dependencies

Update all dependencies to their latest compatible versions for the specified target, run a security audit, and report what changed.

## Arguments

The user provides `$ARGUMENTS` which should be one of: `rust`, `go`, `typescript`, `cdk`, or `all`.

If the argument is missing or invalid, ask the user to provide one of: `rust`, `go`, `typescript`, `cdk`, `all`.

When `all` is specified, update all four targets.

## Execution

**You MUST use the Agent tool** to spawn a sub-agent for this task. Dependency update output can be very verbose, especially for npm and cargo. The sub-agent should handle the full update cycle and return a concise summary.

Spawn the agent with this prompt (fill in the target):

---

You are updating dependencies for **{target}** in the crud-creator monorepo at the current working directory.

Read `.claude/CLAUDE.md` and the relevant rules in `.claude/rules/` before starting.

If target is `all`, run the steps below for each of: `rust`, `go`, `typescript`, `cdk` (in that order).

### Rust (from `rust/`)

1. **Update dependencies**:
   ```bash
   cd rust && cargo update 2>&1
   ```

2. **Check for major version upgrades** available beyond Cargo.toml semver ranges:
   ```bash
   cargo outdated --root-deps-only 2>&1
   ```
   If `cargo-outdated` is not installed, install it: `cargo install cargo-outdated`

3. **Security audit**:
   ```bash
   cargo audit 2>&1
   ```
   If `cargo-audit` is not installed, install it: `cargo install cargo-audit`

4. **Verify build**:
   ```bash
   cargo build --bin website 2>&1
   ```
   If the build fails, fix the errors (API changes from dependency upgrades). Read the relevant files, apply fixes, and rebuild. Repeat up to 3 times.

5. **Report**: List updated crates (from cargo update output), any major upgrades available, audit results, and build status.

### Go (from `go/`)

1. **Update dependencies**:
   ```bash
   cd go && go get -u ./... 2>&1
   go mod tidy 2>&1
   ```

2. **Check for vulnerabilities**:
   ```bash
   go install golang.org/x/vuln/cmd/govulncheck@latest 2>&1
   govulncheck ./... 2>&1
   ```

3. **Regenerate templates** (templ may have updated):
   ```bash
   templ generate 2>&1
   ```

4. **Verify build**:
   ```bash
   CGO_ENABLED=1 go build ./cmd/server 2>&1
   ```
   If the build fails, fix the errors. Read the relevant files, apply fixes, and rebuild. Repeat up to 3 times.

5. **Report**: List updated modules (from go get output), vulnerability scan results, and build status.

### TypeScript (from `typescript/`)

1. **Update dependencies**:
   ```bash
   cd typescript && npm update 2>&1
   ```

2. **Check for major version upgrades**:
   ```bash
   npm outdated 2>&1
   ```

3. **Security audit**:
   ```bash
   npm audit 2>&1
   ```
   If there are fixable vulnerabilities: `npm audit fix 2>&1`

4. **Verify type-check**:
   ```bash
   npx tsc --noEmit 2>&1
   ```
   If it fails, fix the type errors. Repeat up to 3 times.

5. **Report**: List updated packages, any major upgrades available, audit results, and type-check status.

### CDK (from `cdk/`)

1. **Update dependencies**:
   ```bash
   cd cdk && npm update 2>&1
   ```

2. **Check for major version upgrades**:
   ```bash
   npm outdated 2>&1
   ```

3. **If outdated packages exist**, update them to latest:
   ```bash
   npm install <package>@latest 2>&1
   ```
   Pay special attention to:
   - `aws-cdk-lib` — the core CDK library
   - `aws-cdk` (devDep) — the CDK CLI
   - `@aws-cdk/aws-lambda-go-alpha` — experimental, may have breaking changes
   - `cargo-lambda-cdk` — Rust Lambda builder

4. **Security audit**:
   ```bash
   npm audit 2>&1
   ```
   If there are fixable vulnerabilities: `npm audit fix 2>&1`
   Note: Some vulnerabilities may be in bundled transitive deps of `aws-cdk-lib` or `cargo-lambda-cdk` and cannot be fixed via overrides.

5. **Verify build**:
   ```bash
   npm run build 2>&1
   ```
   If the build fails, fix TypeScript errors. Use the context7 MCP tool to look up CDK API changes:
   - Call `resolve-library-id` with query "aws-cdk-lib"
   - Then `query-docs` with the library ID and the relevant topic
   Repeat up to 3 times.

6. **Report**: List updated packages, audit results (distinguishing fixable vs bundled-transitive), and build status.

### Final summary

Return a concise report organized by target:

```
## Dependency Update Report

### {target}
- **Updated**: list of packages with old -> new versions
- **Major upgrades available**: packages beyond current semver range
- **Security audit**: number of vulnerabilities (with severity), which are fixable
- **Build status**: Pass / Fail (with error summary if failed)
- **Fixes applied**: any code changes made to adapt to new APIs
```

---

After the agent completes, relay its summary to the user.
