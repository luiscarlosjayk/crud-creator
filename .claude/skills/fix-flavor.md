---
description: "Build a flavor, auto-fix compilation errors in a loop until it compiles clean (runs in sub-agent to protect context)"
user-invocable: true
argument-description: "<flavor> — one of: rust, go, typescript"
---

# Fix Flavor

Build a specific flavor and automatically fix any compilation errors, repeating until the build succeeds or a maximum number of attempts is reached.

## Arguments

The user provides `$ARGUMENTS` which should be a single flavor: `rust`, `go`, or `typescript`.

If the argument is missing or invalid, ask the user to provide one of: `rust`, `go`, `typescript`.

## Execution

**You MUST use the Agent tool** to spawn a sub-agent for this task. Build output can be extremely verbose (hundreds of lines of errors) and would pollute the main conversation context.

Spawn the agent with this prompt (fill in the flavor):

---

You are fixing build errors for the **{flavor}** flavor of the crud-creator monorepo at the current working directory.

### Build command

Use the appropriate build command for the flavor:
- **Rust**: `cd rust && cargo build --bin website 2>&1`
- **Go**: `cd go && templ generate 2>&1 && CGO_ENABLED=1 go build ./cmd/server 2>&1`
- **TypeScript**: `cd typescript && npx tsc --noEmit 2>&1`

### Fix loop

1. Run the build command and capture output
2. If the build succeeds (exit code 0), you are done
3. If there are errors:
   a. Parse the error messages to identify affected files and line numbers
   b. Read the affected files
   c. Fix the errors (type mismatches, missing imports, API changes, etc.)
   d. Rebuild
4. Repeat up to **5 cycles**. If still failing after 5 attempts, stop and report the remaining errors.

### Important rules
- Read the CLAUDE.md and the relevant flavor rules in .claude/rules/ before starting
- Do not change the project architecture or patterns, only fix compilation errors
- If an error is caused by a dependency version change, adapt the code to the new API
- Do not add `#[allow(...)]` or `// @ts-ignore` to suppress real errors (warnings are OK)

### Report back

Return a concise summary:
- **Status**: Clean build / Partially fixed / Failed
- **Cycles**: How many build-fix cycles were needed
- **Fixes applied**: List each fix (file, what was wrong, what you changed)
- **Remaining errors**: If any, list them

---

After the agent completes, relay its summary to the user.
