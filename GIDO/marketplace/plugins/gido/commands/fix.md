---
name: gido:fix
description: Use when fixing build errors, type errors, or runtime issues
cli_command: gido fix [type] [options]
category: fix
arguments:
  - name: type
    description: Error type (build, type, runtime, test, all)
    required: false
    type: string
  - name: --error
    description: Specific error message to fix
    required: false
    type: string
  - name: --file
    description: File containing the error
    required: false
    type: string
  - name: --dry-run
    description: Preview fixes without applying
    required: false
    type: boolean
examples:
  - command: gido fix build
    description: Fix build errors
  - command: gido fix type --file src/auth.rs
    description: Fix type errors in auth.rs
  - command: gido fix --error "Cannot find module"
    description: Fix specific error message
related:
  - gido:debug
  - gido:code:fix
  - gido:validate
workflows:
  - name: "Fix Workflow"
    steps:
      - gido:fix
      - Apply fixes
      - gido:validate
      - Test
---

# /gido:fix - Error Fixing

## Overview

Fix build errors, type errors, runtime issues, and test failures with systematic analysis and minimal changes.

**Core principle**: Fix the problem, not the code. Minimal changes, maximum effect.

## When to Use

**Use when:**
- Build/compilation errors
- Type checking errors
- Runtime exceptions
- Test failures
- Import/module issues

**Don't use when:**
- Systematic debugging (use `gido debug` instead)
- Security vulnerabilities (use `gido check security` instead)
- Code quality issues (use `gido quality fix` instead)

## CLI Command

```bash
gido fix [type] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `type` | string | No | Error type: build, type, runtime, test, all |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--error` | string | Specific error message to fix | All errors |
| `--file` | string | File containing the error | All files |
| `--dry-run` | flag | Preview fixes without applying | false |
| `--interactive` | flag | Interactive fix mode | false |
| `--verbose` | flag | Detailed fix process | false |

## Error Types

### 1. Build Errors

Compilation and build errors:

```bash
gido fix build
```

**Common Build Errors:**
| Error | Pattern | Fix |
|-------|---------|-----|
| Missing module | `Cannot find module './utils'` | Fix import path |
| Undefined variable | `Cannot find name 'x'` | Declare variable |
| Type mismatch | `Type 'X' is not assignable to 'Y'` | Type cast or interface |
| Syntax error | `Unexpected token` | Fix syntax |

### 2. Type Errors

Type checking errors:

```bash
gido fix type
```

**Common Type Errors:**
| Error | Pattern | Fix |
|-------|---------|-----|
| Wrong type | `Type 'string' is not assignable to 'number'` | Type correction |
| Missing property | `Property 'x' does not exist on type 'Y'` | Add property |
| Any type | `Variable is implicitly 'any'` | Add type annotation |
| Generic mismatch | `Expected X but got Y` | Fix generic type |

### 3. Runtime Errors

Runtime exceptions:

```bash
gido fix runtime
```

**Common Runtime Errors:**
| Error | Pattern | Fix |
|-------|---------|-----|
| Null reference | `Cannot read property 'x' of undefined` | Add null check |
| Undefined function | `is not defined` | Import or define |
| Array bounds | `Cannot read property 'x' of undefined` | Bounds check |

### 4. Test Failures

Test failures:

```bash
gido fix test
```

**Common Test Failures:**
| Error | Pattern | Fix |
|-------|---------|-----|
| Assertion failed | `Expected X to equal Y` | Fix implementation or test |
| Timeout | `Test timed out after 5000ms` | Optimize or increase timeout |
| Missing dependency | `Test setup failed` | Add dependency |

## Fix Process

### 1. Error Analysis

```
Error detected → Analyze error → Identify root cause → Determine fix strategy → Apply fix → Verify
```

### 2. Root Cause Analysis

```bash
gido fix --error "Cannot find module" --verbose
```

**Output:**
```markdown
## Error Analysis

### Error Message
`Cannot find module './utils'`

### Location
File: src/template/renderer.ts:42
Line: import { validate } from './utils'

### Root Cause
- Module './utils' does not exist
- Correct path is '../utils'

### Fix Strategy
Update import path: './utils' → '../utils'

### Confidence
95% - High confidence based on project structure
```

### 3. Fix Application

```diff
- import { validate } from './utils'
+ import { validate } from '../utils'
```

### 4. Verification

```bash
✅ Fix applied
✅ Build: Success
✅ Tests: 24/24 passing
```

## Usage Examples

### Fix All Build Errors

```bash
gido fix build
```

Auto-detects and fixes all build errors.

### Fix Type Errors in File

```bash
gido fix type --file src/auth.rs
```

Fixes type errors in specific file.

### Fix Specific Error

```bash
gido fix --error "Cannot find module"
```

Fixes all instances of this error.

### Dry Run

```bash
gido fix build --dry-run
```

Shows fixes without applying.

**Output:**
```markdown
## Fix Preview (Dry Run)

### Changes to be applied:

1. src/template/renderer.ts:42
   ```diff
   - import { validate } from './utils'
   + import { validate } from '../utils'
   ```

2. src/auth/login.rs:15
   ```diff
   - let token = createToken();
   + let token: Token = createToken();
   ```

### Summary
- Files affected: 2
- Lines changed: 2
- Confidence: 90%
```

### Interactive Fix

```bash
gido fix type --interactive
```

Guides through each fix with confirmation.

## Fix Principles

### 1. Minimal Changes

```diff
# Good: Minimal fix
- return x + y
+ return (x as number) + (y as number)

# Bad: Over-engineering
- return x + y
+ function add(a: any, b: any): number {
    return Number(a) + Number(b);
  }(x, y)
```

### 2. No Architecture Changes

- ✅ Fix import paths
- ✅ Add type annotations
- ✅ Fix syntax errors
- ❌ Refactor code structure
- ❌ Change algorithm
- ❌ Add new features

### 3. Spec Compliance

**K-SPEC-001**: Only fix what's broken. Don't add features.

```rust
// ✅ Good: Fix error
- pub fn authenticate(user: &str) -> Token {
+ pub fn authenticate(user: &str) -> Result<Token, AuthError> {

// ❌ Bad: Adding logging (K-SPEC-001 violation)
- pub fn authenticate(user: &str) -> Token {
+ pub fn authenticate(user: &str) -> Token {
+     println!("Authenticating: {}", user);  // Not in spec!
```

### 4. Test First

After fix, run tests to verify:

```bash
✅ Fix applied
✅ cargo test: Success
✅ All tests passing
```

## Fix Strategies

### Import Path Fixes

```diff
# Relative path issues
- import { foo } from './foo'
+ import { foo } from '../foo'

# Extension fixes
- import { Component } from './Button'
+ import { Component } from './Button.tsx'
```

### Type Annotation Fixes

```diff
# Variable types
- let result = calculate();
+ let result: number = calculate();

# Function parameters
- fn process(data) {
+ fn process(data: UserData) {

# Return types
- fn getUser() {
+ fn getUser(): User | null {
```

### Null Safety Fixes

```diff
# Null checks
- const value = obj.property;
+ const value = obj?.property ?? defaultValue;

# Optional chaining
- if (user.address.city) {
+ if (user.address?.city) {
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:debug` | Systematic debugging |
| `/gido:code:fix` | Auto-fix quality issues |
| `/gido:validate` | Validate after fixes |

## Tips

- **Dry Run First**: Use `--dry-run` to preview fixes
- **Specific Errors**: Use `--error` to target specific issues
- **File Scope**: Use `--file` to limit fix scope
- **Interactive Mode**: Use `--interactive` for review
- **Verify**: Always run tests after fixes

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Cannot auto-fix" | Manual fix required, use `gido debug` |
| "Multiple fixes possible" | Use `--interactive` to choose |
| "Fix breaks tests" | Review fix strategy |
| "Confidence low" | Manual review recommended |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Fixes applied successfully | Run tests |
| 1 | No errors found | Nothing to fix |
| 2 | Fix failed | Manual fix required |
| 3 | Build still failing | Try different approach |

## Fix Workflow

```
Error → gido fix → Analyze → Fix → Verify → Complete
                                ↓
                         Still broken?
                                ↓
                          gido debug
```
