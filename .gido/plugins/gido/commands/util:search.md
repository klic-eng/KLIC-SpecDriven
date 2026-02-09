---
name: gido:util:search
description: Use when searching specs, requirements, or code by keyword, ID, or tag
cli_command: gido util search <query> [options]
category: util
arguments:
  - name: query
    description: Search query (keyword, requirement ID, or tag)
    required: true
    type: string
  - name: --in
    description: Search target (spec, code, all)
    required: false
    type: string
  - name: --type
    description: Search type (keyword, id, tag, regex)
    required: false
    type: string
  - name: --tier
    description: Filter by tier (mvp, core, product, rfp)
    required: false
    type: string
  - name: --category
    description: Filter by requirement category (SFR, DAR, SER, PER, TER)
    required: false
    type: string
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido util search "authentication" --in spec
    description: Search specs for authentication keyword
  - command: gido util search "G-SFR-AUTH-001" --type id
    description: Find specific requirement by ID
  - command: gido util search "security" --type tag --tier mvp
    description: Search MVP security requirements
related:
  - gido:util:list
  - gido:spec
  - gido:analyze:mapping
workflows:
  - name: "Search Workflow"
    steps:
      - gido:util:search
      - Review results
      - Navigate to spec or code
      - Edit or implement
---

# /gido:util:search - Spec and Code Search

## Overview

Search across specs, requirements, and code by keyword, requirement ID, or tag. Quickly find where features are specified or implemented.

**Core principle**: Find anything, instantly. Search is the primary navigation method.

## When to Use

**Use when:**
- Finding a specific requirement
- Locating where a feature is implemented
- Searching by keyword across all specs
- Finding requirements by tag or category
- Cross-referencing spec and code

**Don't use when:**
- Browsing all specs (use `/gido:util:list specs` instead)
- Viewing a specific spec (use `/gido:spec` instead)
- Checking implementation status (use `/gido:analyze:mapping` instead)

## CLI Command

```bash
gido util search <query> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `query` | string | Yes | Search term (keyword, ID, or tag) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--in` | string | Search target: spec, code, all | all |
| `--type` | string | Search type: keyword, id, tag, regex | keyword |
| `--tier` | string | Filter by tier: mvp, core, product, rfp | All tiers |
| `--category` | string | Filter by category: SFR, DAR, SER, PER, TER | All categories |
| `--format` | string | Output: text, json, markdown | text |
| `--case-sensitive` | flag | Case-sensitive search | false |
| `--exact` | flag | Exact match only | false |

## Search Types

### 1. Keyword Search (default)

Search for text in requirement descriptions:

```bash
gido util search "authentication"
```

**Output:**
```markdown
## Search Results: "authentication"

### Requirements Found: 8

| ID | Tier | Category | Requirement | Spec |
|----|------|----------|-------------|------|
| G-SFR-AUTH-001 | MVP | SFR | WHEN user submits credentials THE SYSTEM SHALL authenticate (MUST) | user-auth |
| G-SFR-AUTH-002 | MVP | SFR | WHEN password provided THE SYSTEM SHALL hash with Argon2id (MUST) | user-auth |
| G-SER-AUTH-001 | MVP | SER | THE SYSTEM SHALL use JWT tokens (MUST) | user-auth |

### Code Implementations: 5
| File | Lines | Requirement |
|------|-------|-------------|
| src/auth/login.rs | 42-67 | G-SFR-AUTH-001 |
| src/auth/hash.rs | 15-30 | G-SFR-AUTH-002 |
| src/api/auth.rs | 88-120 | G-SER-AUTH-001 |

### Total Results: 13
```

### 2. ID Search

Find specific requirement by ID:

```bash
gido util search "G-SFR-AUTH-001" --type id
```

**Output:**
```markdown
## Requirement: G-SFR-AUTH-001

### Specification
**Tier**: MVP
**Category**: G-SFR (Functional Requirement)
**Priority**: MUST

**EARS Format**:
WHEN user submits valid credentials
THE SYSTEM SHALL authenticate and return JWT token (MUST)

### Implementation
- **File**: src/auth/login.rs
- **Function**: `login()`
- **Lines**: 42-67
- **Test**: tests/auth_test.rs:55

### Traceability
✅ Spec → Code mapped
✅ Test exists
✅ Coverage: 100%
```

### 3. Tag Search

Search by custom tags:

```bash
gido util search "security" --type tag
```

Finds all requirements tagged with `security`.

### 4. Regex Search

Advanced pattern matching:

```bash
gido util search "G-(SFR|DAR)-.*" --type regex
```

Searches for all functional and data requirements.

## Filters

### Tier Filter

Search only specific tier:

```bash
gido util search "authentication" --tier mvp
```

### Category Filter

Search by requirement category:

| Category | Description |
|----------|-------------|
| **G-SFR** | Functional Requirements |
| **G-DAR** | Data Requirements |
| **G-SER** | Security Requirements |
| **G-PER** | Performance Requirements |
| **G-TER** | Test Requirements |

```bash
gido util search "api" --category SFR
```

## Search Targets

### Spec Search (`--in spec`)

Searches in:
- `.gido/specs/*/requirements.md`
- `.gido/specs/*/design.md`
- `.gido/specs/*/acceptance.md`

### Code Search (`--in code`)

Searches in:
- Source files (`.rs`, `.ts`, `.tsx`, `.py`, etc.)
- Test files
- Comments with requirement references

### All Search (`--in all`)

Searches both spec and code (default).

## Usage Examples

### Quick Feature Lookup

```bash
gido util search "password reset"
```

Find where password reset is specified and implemented.

### Find All MVP Requirements

```bash
gido util search "*" --tier mvp --type id
```

Lists all MVP requirement IDs.

### Find Unimplemented Requirements

```bash
gido util search "G-SFR-*" --type regex | grep "Not found"
```

### Cross-Reference

```bash
# Find requirement
gido util search "G-SFR-AUTH-001" --type id

# Find implementation
gido util search "G-SFR-AUTH-001" --in code
```

## Search Syntax

### Wildcards

| Pattern | Matches |
|---------|---------|
| `*` | Any characters |
| `?` | Single character |
| `[abc]` | Any character in set |
| `[!abc]` | Not in set |

```bash
gido util search "G-SFR-AUTH-???" --type id
```

### Boolean Operators

| Operator | Description |
|----------|-------------|
| `AND` | Both terms |
| `OR` | Either term |
| `NOT` | Exclude term |

```bash
gido util search "authentication AND password"
gido util search "login OR signup"
gido util search "api NOT graphql"
```

### Phrase Search

```bash
gido util search '"user authentication"'
```

Exact phrase match.

## Output Formats

### Text Format (default)

Human-readable table format.

### JSON Format

```bash
gido util search "auth" --format json
```

**Output:**
```json
{
  "query": "auth",
  "results": [
    {
      "id": "G-SFR-AUTH-001",
      "tier": "mvp",
      "requirement": "WHEN user submits credentials THE SYSTEM SHALL authenticate (MUST)",
      "spec": "user-auth",
      "implementation": {
        "file": "src/auth/login.rs",
        "lines": "42-67"
      }
    }
  ],
  "total": 13
}
```

### Markdown Format

```bash
gido util search "auth" --format markdown --output search-results.md
```

Generates documentation-ready output.

## Search Performance

| Scope | Files | Typical Time |
|-------|-------|--------------|
| Single spec | 1 | < 10ms |
| All specs | 10-50 | < 100ms |
| All code | 100-500 | < 500ms |
| All (spec + code) | 500+ | < 1s |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:util:list` | List all specs, tools, domains |
| `/gido:spec` | View/edit specific spec |
| `/gido:analyze:mapping` | View spec-to-code mappings |
| `/gido:analyze:gap` | Check implementation gaps |

## Workflow Context

```mermaid
graph LR
    A[Need to find something] --> B["/gido:util:search"]
    B --> C{Results?}
    C -->|Yes| D[View Spec/Code]
    C -->|No| E[Try different query]
    D --> F[Edit/Implement]
    E --> B
```

## Tips

- **Start Broad**: Use single keyword first, then refine
- **Use IDs**: Exact ID search is fastest
- **Filter Early**: Use `--tier` and `--category` to reduce results
- **Save Queries**: Use `--format json --output results.json` for documentation
- **Combine Filters**: `--tier mvp --category SFR` for precise results

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No results found" | Try broader query or different `--type` |
| "Too many results" | Add filters (`--tier`, `--category`) |
| "ID not found" | Check ID format (G-XXX-YYY-ZZZ) |
| "Search slow" | Reduce scope with `--in spec` |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Results found | Review output |
| 1 | No results | Try different query |
| 2 | Invalid search type | Use keyword, id, tag, or regex |
| 3 | Filter error | Check tier/category values |

## Search Best Practices

### 1. Use Consistent IDs

```
✅ G-SFR-AUTH-001
❌ auth-001
❌ AUTH001
```

### 2. Tag Requirements

```markdown
<!-- requirements.md -->
<!-- @tag:security @tag:mvp -->
✅ **[G-SFR-AUTH-001]** MVP
WHEN user submits credentials THE SYSTEM SHALL authenticate (MUST)
```

### 3. Reference in Code

```rust
// G-SFR-AUTH-001: User authentication
pub fn login(email: &str, password: &str) -> Result<Token> {
```

### 4. Search Workflow

```bash
# 1. Find requirement
gido util search "authentication" --tier mvp

# 2. View full requirement
gido util search "G-SFR-AUTH-001" --type id

# 3. Find implementation
gido util search "G-SFR-AUTH-001" --in code

# 4. Verify mapping
gido analyze mapping --requirement G-SFR-AUTH-001
```
