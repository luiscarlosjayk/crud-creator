---
description: Compile shared CSS (TailwindCSS) and JS (tsdown) into a flavor's assets directory
user-invocable: true
argument-description: "[flavor] — optional, one of: rust, go, typescript. If omitted, builds for all flavors."
---

# Build Assets

Compile the shared CSS and JavaScript sources into the specified flavor's `assets/` directory.

## Arguments

`$ARGUMENTS` is an optional flavor: `rust`, `go`, or `typescript`. If omitted or empty, build for all three flavors.

## Steps

### 1. Determine target flavors

If a flavor is provided, validate it is one of `rust`, `go`, `typescript`. Otherwise, target all three.

### 2. Build assets for each target flavor

For each flavor, run from the repository root:

```bash
# Create assets directory
mkdir -p {flavor}/assets

# Compile CSS
npx tailwindcss -m -i shared/assets/input.css -o {flavor}/assets/styles.css

# Compile JS
npx tsdown shared/scripts/input.ts --out-dir {flavor}/assets --format iife --target es2020 --platform browser
```

### 3. Verify output

For each flavor, check that the output files exist and report their sizes:
- `{flavor}/assets/styles.css`
- `{flavor}/assets/input.iife.js`

### 4. Report

List each flavor with:
- CSS file size
- JS file size
- Any errors encountered during compilation
