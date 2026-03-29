---
description: "Sync changes from one flavor to the other two, ensuring cross-flavor consistency"
user-invocable: true
argument-description: "<source-flavor> [description] — Source flavor (rust, go, typescript) that has the changes to propagate. Optional description of what changed."
---

# Sync Flavors

Detect changes in one flavor and propagate equivalent changes to the other two flavors, maintaining cross-flavor consistency.

## Arguments

Parse `$ARGUMENTS` to extract:
- **source-flavor** (required): `rust`, `go`, or `typescript` — the flavor with recent changes
- **description** (optional): Natural language description of what changed (e.g., "added status field to Item", "new Project entity")

If source-flavor is missing, ask the user.

## Determine Target Flavors

From the source flavor, determine the two targets:
- Source `rust` → targets: `go`, `typescript`
- Source `go` → targets: `rust`, `typescript`
- Source `typescript` → targets: `rust`, `go`

## Pre-flight: Detect What Changed

If no description is provided, detect changes from git:

```bash
# Check for uncommitted changes in the source flavor
git diff --name-only -- {source_flavor}/
git diff --cached --name-only -- {source_flavor}/

# Or check recent commits
git diff HEAD~1 --name-only -- {source_flavor}/
```

Show the detected changes to the user and ask for confirmation before proceeding.

## Spawn Flavor Syncer Agent

Delegate the actual sync work to the `flavor-syncer` agent. This protects the main conversation from verbose file reading and cross-flavor translation output.

Launch with the Agent tool:
- `subagent_type`: `"flavor-syncer"`
- Include in the prompt:
  - Source flavor name
  - Target flavor names
  - Description of changes (user-provided or git-detected)
  - Any specific files that changed

Example prompt for the agent:
```
Source flavor: rust
Target flavors: go, typescript
Changes: Added a "priority" field (string enum: low/medium/high) to the Item entity. Updated the service, form fields, detail page, and card component to display it.
```

## After Sync

Report the agent's summary to the user:
1. What was synced to each target flavor
2. Which files were modified
3. Whether each target builds cleanly

Suggest follow-up:
- Run `/fix-flavor <flavor>` if any build failed
- Run `/run-flavor <flavor>` to visually verify the changes
