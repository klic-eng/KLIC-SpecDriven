---
name: gido:analyze:mapping
description: Use when viewing spec-to-code mappings, finding where requirements are implemented
cli_command: gido analyze mapping [options]
category: analyze
arguments:
  - name: --spec
    description: Filter by spec name
    required: false
    type: string
  - name: --code
    description: Filter by code file path
    required: false
    type: string
  - name: --requirement
    description: Filter by requirement ID
    required: false
    type: string
  - name: --output
    description: Export mapping to file
    required: false
    type: string
examples:
  - command: gido analyze mapping --spec user-auth
    description: Show all mappings for user-auth spec
  - command: gido analyze mapping --code src/auth.rs
    description: Show what requirements auth.rs implements
  - command: gido analyze mapping --requirement G-SFR-001
    description: Find where G-SFR-001 is implemented
related:
  - gido:analyze:gap
  - gido:analyze:sync
  - gido:code:create
  - gido:code:review
workflows:
  - name: "Mapping Query Workflow"
    steps:
      - gido:analyze:mapping
      - Review implementation locations
      - Navigate to code
      - Verify or update
---

# /gido:analyze:mapping - Spec-to-Code Mapping Viewer

## Overview

View and query spec-to-code mappings. Find where requirements are implemented and which code implements which requirements.

**Core principle**: Every requirement should map to code. Every code should map to requirements.

## When to Use

**Use when:**
- Finding where a requirement is implemented
- Understanding what a code file implements
- Code navigation
- Before refactoring
- Documentation generation

**Don't use when:**
- Just viewing spec (use `/gido:spec` instead)
- Quick quality check (use `/gido:check:quality` instead)

## CLI Command

```bash
gido analyze mapping [options]
```

## Arguments

No positional arguments. All options are filters.

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--spec` | string | Filter by spec name | All specs |
| `--code` | string | Filter by code file path | All files |
| `--requirement` | string | Filter by requirement ID | All requirements |
| `--output` | string | Export mapping to file | stdout |

## Query Types

### 1. Spec-Based Mapping

Show all requirements in a spec and their implementation locations:

```bash
gido analyze mapping --spec user-auth
```

**Output:**
```markdown
## Mapping: user-auth

### Requirements

| ID | Tier | Requirement | Implementation | Status |
|----|------|-------------|----------------|--------|
| G-SFR-AUTH-001 | MVP | User login with JWT | src/auth/login.rs:42 | ✅ |
| G-SFR-AUTH-002 | MVP | Password hashing | src/auth/hash.rs:15 | ✅ |
| G-SFR-API-001 | MVP | Login endpoint | src/api/auth.rs:88 | ✅ |
| G-SFR-AUTH-003 | Core | Token refresh | ⚠️ Not implemented | 🔴 |
| G-SER-API-002 | Core | Rate limiting | ⚠️ Not implemented | 🔴 |

### Implementation Files
| File | Requirements | Lines |
|------|--------------|-------|
| src/auth/login.rs | G-SFR-AUTH-001 | 42 |
| src/auth/hash.rs | G-SFR-AUTH-002 | 15 |
| src/api/auth.rs | G-SFR-AUTH-API-001 | 88 |
```

### 2. Code-Based Mapping

Show what requirements a code file implements:

```bash
gido analyze mapping --code src/auth/login.rs
```

**Output:**
```markdown
## Mapping: src/auth/login.rs

### Implements Requirements

| ID | Tier | Requirement |
|----|------|-------------|
| G-SFR-AUTH-001 | MVP | WHEN user submits valid credentials THE SYSTEM SHALL issue JWT token (MUST) |

### Implementation Details
- Function: `login()`
- Lines: 42-67
- Test: tests/auth_test.rs:55
- Coverage: 100%
```

### 3. Requirement-Based Mapping

Find where a specific requirement is implemented:

```bash
gido analyze mapping --requirement G-SFR-AUTH-001
```

**Output:**
```markdown
## Mapping: G-SFR-AUTH-001

### Requirement
**G-SFR-AUTH-001** (MVP)
WHEN user submits valid credentials
THE SYSTEM SHALL issue JWT token (MUST)

### Implementation
- **File**: src/auth/login.rs
- **Function**: `login()`
- **Lines**: 42-67
- **Test**: tests/auth_test.rs:55

### Related Code
- src/auth/token.rs - Token generation
- src/middleware/auth.rs - Token validation
- src/api/auth.rs - Login endpoint
```

### All Mappings

```bash
gido analyze mapping
```

Shows all spec-to-code mappings in the project.

## Mapping Status

| Status | Icon | Meaning | Action |
|--------|------|---------|--------|
| **Implemented** | ✅ | Code exists and mapped | None |
| **Not Found** | 🔴 | No implementation found | Implement |
| **Partial** | ⚠️ | Partially implemented | Complete |
| **Extra** | 🔵 | Code not in spec | Add to spec or remove |

## Mapping Data Structure

```json
{
  "spec": "user-auth",
  "requirement_id": "G-SFR-AUTH-001",
  "tier": "mvp",
  "implementations": [
    {
      "file": "src/auth/login.rs",
      "function": "login",
      "line_start": 42,
      "line_end": 67,
      "test_file": "tests/auth_test.rs",
      "test_line": 55,
      "coverage": 100
    }
  ]
}
```

## Usage Examples

### Find All Unimplemented Requirements

```bash
# Find all requirements with no implementation
gido analyze mapping | grep "Not implemented"
```

### Export Mapping Report

```bash
gido analyze mapping --output mapping-report.md
```

Generates comprehensive mapping documentation.

### Search by Pattern

```bash
# Find all auth-related mappings
gido analyze mapping --spec auth
```

Fuzzy matches spec names containing "auth".

## Mapping Sources

Mappings are created from:

1. **Code Comments**
```rust
// G-SFR-AUTH-001: User login
pub fn login(email: &str, password: &str) -> Result<Token> {
```

2. **Test References**
```rust
#[test]
fn test_g_sfr_auth_001_login() {
    // Test for G-SFR-AUTH-001
}
```

3. **Configuration Files**
`.gido/mappings/{spec}.json`

4. **Auto-Detection**
Automatic analysis of function names, test names, and file names.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:analyze:gap` | Find implementation gaps |
| `/gido:analyze:sync` | Check sync status |
| `/gido:code:create` | Implement missing requirements |
| `/gido:code:review` | Review mapped code |

## Workflow Context

```mermaid
graph LR
    A["/gido:analyze:mapping"] --> B{Found?}
    B -->|Yes| C[View Code]
    B -->|No| D["/gido:code:create"]
    C --> E[Verify]
    D --> E
```

## Tips

- **Use Specific Queries**: Filter by spec, code, or requirement for precision
- **Check Coverage**: Mapping shows test coverage for each requirement
- **Update Mappings**: Run after code changes to refresh mappings
- **Document Public APIs**: Mapping helps understand code structure
- **Refactoring Guide**: Check mappings before refactoring

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No mapping found" | Add spec comments to code or run mapping generator |
| "Multiple mappings" | Verify only one primary implementation |
| "Outdated mapping" | Run mapping update after code changes |
| "Can't find requirement" | Check requirement ID format (G-XXX-YYY-ZZZ) |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Mapping found | Review result |
| 1 | Spec not found | Check spec name |
| 2 | Code not found | Check file path |
| 3 | Requirement not found | Check requirement ID |

## Mapping Best Practices

### 1. Code Comments

Add requirement references in code:

```rust
// G-SFR-AUTH-001: User login with JWT token
pub fn login(email: &str, password: &str) -> Result<Token> {
    // Implementation
}
```

### 2. Test Naming

Name tests after requirements:

```rust
#[test]
fn test_g_sfr_auth_001_login_with_valid_credentials_returns_token() {
    // Test for G-SFR-AUTH-001
}
```

### 3. Consistent IDs

Use exact requirement IDs:
- ✅ G-SFR-AUTH-001
- ❌ G-SFR-AUTH1
- ❌ auth-001

### 4. File Organization

Organize code by requirement:

```
src/
├── auth/
│   ├── login.rs      # G-SFR-AUTH-001
│   ├── token.rs      # G-SFR-AUTH-003
│   └── hash.rs       # G-SFR-AUTH-002
└── api/
    └── auth.rs       # G-SFR-API-001
```

## Mapping Formats

### Text Format (Default)

Human-readable table format.

### JSON Format

Machine-readable for automation:

```bash
gido analyze mapping --spec user-auth --format json --output mapping.json
```

### Markdown Format

Documentation-friendly:

```bash
gido analyze mapping --output MAPPING.md
```

## Mapping Coverage

Track mapping coverage:

```markdown
## Mapping Coverage

| Spec | Requirements | Mapped | Coverage |
|------|-------------|--------|----------|
| user-auth | 5 | 5 | 100% |
| payment | 8 | 6 | 75% |
| cart | 4 | 2 | 50% |
| **Total** | **17** | **13** | **76%** |

**Target**: 100% mapped
```
