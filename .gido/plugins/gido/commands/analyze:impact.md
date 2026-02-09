---
name: gido:analyze:impact
description: Use when analyzing the impact scope of spec or code changes, identifying affected components
cli_command: gido analyze impact <target>
category: analyze
arguments:
  - name: target
    description: Target to analyze (spec:<name> or file:<path>)
    required: true
    type: string
  - name: --simulate
    description: Simulation mode without actual changes
    required: false
    type: boolean
  - name: --reverse
    description: Reverse analysis (what affects this target)
    required: false
    type: boolean
  - name: --depth
    description: Analysis depth level (1-5)
    required: false
    type: number
  - name: --format
    description: Output format (text, json, mermaid, graphviz)
    required: false
    type: string
examples:
  - command: gido analyze impact spec:user-auth
    description: Analyze impact of user-auth spec changes
  - command: gido analyze impact file:src/auth.rs --reverse
    description: Reverse analysis - what affects auth.rs
  - command: gido analyze impact file:src/auth.rs --format mermaid
    description: Generate mermaid dependency graph
related:
  - gido:analyze:mapping
  - gido:analyze:gap
  - gido:analyze:diff
workflows:
  - name: "Impact Analysis Workflow"
    steps:
      - Plan changes
      - gido:analyze:impact (forward)
      - gido:analyze:impact (reverse)
      - Review affected components
      - Implement with confidence
---

# /gido:analyze:impact - Change Impact Analysis

## Overview

Analyze the impact scope of spec or code changes. Identifies directly and indirectly affected components, tests, and dependencies.

**Core principle**: Know before changing. Impact analysis prevents breaking changes.

## When to Use

**Use when:**
- Planning spec changes
- Modifying core components
- Before refactoring
- Estimating change effort
- Risk assessment

**Don't use when:**
- Just viewing code structure (use editor instead)
- Simple bug fixes with clear scope
- Trivial changes

## CLI Command

```bash
gido analyze impact <target> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `target` | string | Yes | Target: `spec:<name>` or `file:<path>` |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--simulate` | flag | Simulation mode (no actual changes) | false |
| `--reverse` | flag | Reverse analysis (what affects this) | false |
| `--depth` | number | Analysis depth level (1-5) | 3 |
| `--format` | string | Output: text, json, mermaid, graphviz | text |

## Impact Scope

### Direct Impact

Components that directly reference the target:
- Functions calling this function
- Modules importing this module
- Tests testing this code
- API endpoints using this service

### Indirect Impact

Components transitively affected:
- Callers of callers
- Downstream dependencies
- Dependent features

### Test Impact

Tests affected by changes:
- Unit tests for target
- Integration tests using target
- E2E tests covering target functionality

## Usage Examples

### Forward Analysis (What This Affects)

```bash
gido analyze impact spec:user-auth
```

**Output:**
```markdown
## Impact Analysis: user-auth

### Direct Impact (5 components)

| Component | Type | Risk | Action |
|-----------|------|------|--------|
| src/api/auth.rs | API endpoint | HIGH | Review token handling |
| src/middleware/auth.rs | Middleware | HIGH | Update auth check |
| tests/auth_test.rs | Test | MEDIUM | Update test cases |
| src/services/user.rs | Service | MEDIUM | Verify auth flow |
| web/src/pages/Login.tsx | Frontend | LOW | Check API calls |

### Indirect Impact (3 components)

| Component | Path | Risk |
|-----------|------|------|
| Payment flow | → api/auth → services/payment | MEDIUM |
| Admin panel | → middleware/auth → admin/routes | LOW |
| User profile | → services/user → api/profile | LOW |

### Test Impact (4 tests)

| Test | File | Status |
|------|------|--------|
| test_login | tests/auth_test.rs:15 | Needs update |
| test_token_refresh | tests/auth_test.rs:42 | Needs update |
| test_logout | tests/auth_test.rs:67 | OK |
| test_auth_middleware | tests/middleware_test.rs:23 | Needs review |

### Estimated Effort
- High risk changes: 2
- Medium risk changes: 3
- Tests to update: 2
- **Total effort**: ~4 hours

### Recommendations
1. Update middleware/auth.rs for new token format
2. Add tests for token refresh edge cases
3. Verify payment flow integration
```

### Reverse Analysis (What Affects This)

```bash
gido analyze impact file:src/auth.rs --reverse
```

Shows what would break if src/auth.rs changes.

### Dependency Graph (Mermaid)

```bash
gido analyze impact file:src/auth.rs --format mermaid
```

**Output:**
```mermaid
graph TD
    A[src/auth.rs] --> B[src/api/auth.rs]
    A --> C[src/middleware/auth.rs]
    A --> D[src/services/user.rs]
    B --> E[web/src/pages/Login.tsx]
    C --> F[src/routes/admin.rs]
    D --> G[src/services/payment.rs]
```

### Deep Analysis

```bash
gido analyze impact spec:user-auth --depth 5
```

Analyzes 5 levels of dependencies.

### Simulation Mode

```bash
gido analyze impact spec:user-auth --simulate
```

Shows impact without making any changes.

## Impact Levels

| Level | Description | Example |
|-------|-------------|---------|
| **CRITICAL** | Breaking change for many components | Auth service API change |
| **HIGH** | Affects multiple components | Database schema change |
| **MEDIUM** | Affects some components | Utility function change |
| **LOW** | Minimal impact | Comment update, typo fix |

## Risk Assessment

### Change Risk Matrix

| Impact | Likelihood | Risk | Action |
|--------|------------|------|--------|
| High | High | CRITICAL | Block, extensive testing |
| High | Medium | HIGH | Careful review, full test suite |
| High | Low | MEDIUM | Review, targeted tests |
| Medium | High | MEDIUM | Review, targeted tests |
| Medium | Medium | LOW | Review |
| Low | Any | LOW | Standard process |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:analyze:mapping` | View spec-code mappings |
| `/gido:analyze:gap` | Check spec vs implementation |
| `/gido:analyze:diff` | Git-based diff analysis |

## Workflow Context

```mermaid
graph LR
    A[Plan Change] --> B["/gido:analyze:impact"]
    B --> C{Review Impact}
    C -->|CRITICAL| D[Reconsider]
    C -->|HIGH| E[Plan Tests]
    C -->|MEDIUM/LOW| F[Implement]
    E --> F
    F --> G[Run Tests]
```

## Tips

- **Analyze Both Directions**: Forward and reverse for complete picture
- **Check Depth**: Higher depth = more comprehensive but slower
- **Review Tests**: Always check test impact
- **Estimate Effort**: Use impact count for time estimation
- **Document Dependencies**: Update docs after changes

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Target not found" | Check spec name or file path |
| "No dependencies found" | Target may have no dependencies |
| "Analysis too slow" | Reduce `--depth` level |
| "Circular dependency" | Review and refactor |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Analysis complete | Review results |
| 1 | Target not found | Check target format |
| 2 | Invalid depth | Use 1-5 |
| 3 | Parse error | Fix target spec/code |

## Impact Analysis Checklist

Before making changes:
- [ ] Forward analysis complete
- [ ] Reverse analysis complete
- [ ] Test impact assessed
- [ ] Effort estimated
- [ ] High-risk components identified
- [ ] Tests planned for affected areas

## Use Cases

### Use Case 1: Spec Change Impact

```bash
# Planning to add MFA to auth
gido analyze impact spec:user-auth

# Result: Shows 8 components affected
# Decision: Plan for 1 day of testing
```

### Use Case 2: Refactoring Impact

```bash
# Refactoring auth service
gido analyze impact file:src/auth.rs --reverse

# Result: 12 components depend on auth.rs
# Decision: Create feature branch, extensive tests
```

### Use Case 3: Risk Assessment

```bash
# Before changing database schema
gido analyze impact spec:database --depth 5

# Result: 25+ components affected at depth 5
# Decision: Schedule migration window, create rollback plan
```
