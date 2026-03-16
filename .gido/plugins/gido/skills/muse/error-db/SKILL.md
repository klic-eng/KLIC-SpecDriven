---
name: muse:error-db
description: MUSE 에러 지식 베이스 관리
cli_command: gido muse error-db <subcommand>
category: muse
arguments:
  - name: subcommand
    description: "Sub-command: track, suggest, resolve, analyze, stats, search"
    required: true
    type: string
  - name: --tool
    description: Tool that produced the error (for track)
    required: false
    type: string
  - name: --type
    description: Error type classification (for track)
    required: false
    type: string
  - name: --message
    description: Error message text (for track)
    required: false
    type: string
  - name: --file
    description: File path related to the error (for track/suggest)
    required: false
    type: string
  - name: --context
    description: Additional context as JSON (for track)
    required: false
    type: string
  - name: --query
    description: Search query for suggestions (for suggest/search)
    required: false
    type: string
  - name: --limit
    description: Maximum results to return (for suggest)
    required: false
    type: number
  - name: --resolution
    description: Resolution description (for resolve)
    required: false
    type: string
  - name: --auto
    description: Enable automatic pattern detection (for analyze)
    required: false
    type: boolean
examples:
  - command: "gido muse error-db track --tool cargo --message \"cannot find type `Foo`\" --file src/main.rs"
    description: Track a cargo compilation error
  - command: gido muse error-db suggest --query "borrow checker"
    description: Get solution suggestions for borrow checker errors
  - command: gido muse error-db stats
    description: Show error statistics
  - command: gido muse error-db search "lifetime"
    description: Search error knowledge base for lifetime errors
related:
  - gido:muse:analyze
  - gido:muse:suggest
  - gido:muse:domain
workflows:
  - name: "Error Learning Workflow"
    steps:
      - gido:muse:error-db track
      - gido:muse:error-db suggest
      - Fix the error
      - gido:muse:error-db resolve
      - gido:muse:error-db analyze
---

# /gido:muse:error-db - Error Knowledge Base

## Overview

Manage the MUSE Error Knowledge Base. Track errors encountered during development, find solutions from past resolutions, and analyze error patterns to prevent recurrence.

**Core principle**: Every error is a learning opportunity. Track, resolve, and learn from errors to build institutional knowledge.

## When to Use

**Use when:**
- Tracking a new error for future reference
- Looking up solutions for recurring errors
- Recording how an error was resolved
- Analyzing error patterns across the project
- Searching for similar past errors

**Don't use when:**
- Debugging code directly (use `/gido:debug` instead)
- Analyzing code patterns (use `/gido:muse:analyze` instead)
- Fixing code issues (use `/gido:code:fix` instead)

## CLI Command

```bash
gido muse error-db <subcommand> [args] [options]
```

## Sub-commands

| Sub-command | Description | Required Args |
|-------------|-------------|---------------|
| `track` | Track a new error | `--tool`, `--message` |
| `suggest` | Suggest solutions for an error | `--query` or `--file` |
| `resolve` | Record error resolution | `<id>`, `--resolution` |
| `analyze` | Analyze error patterns | None |
| `stats` | Show error statistics | None |
| `search` | Search error knowledge base | `<query>` |

## Options

### track

| Option | Type | Required | Description | Default |
|--------|------|----------|-------------|---------|
| `--tool` | string | Yes | Tool that produced the error (cargo, npm, tsc, etc.) | - |
| `--type` | string | No | Error type (compile, runtime, test, lint) | "unknown" |
| `--message` | string | Yes | Error message text | - |
| `--file` | string | No | File path related to the error | - |
| `--context` | string | No | Additional context as JSON | - |

### suggest

| Option | Type | Required | Description | Default |
|--------|------|----------|-------------|---------|
| `--query` | string | No | Search query for matching errors | - |
| `--file` | string | No | File path to find related errors | - |
| `--limit` | number | No | Maximum suggestions to return | 3 |

### resolve

| Option | Type | Required | Description | Default |
|--------|------|----------|-------------|---------|
| `<id>` | string | Yes | Error tracking ID | - |
| `--resolution` | string | Yes | Description of how the error was resolved | - |

### analyze

| Option | Type | Required | Description | Default |
|--------|------|----------|-------------|---------|
| `--auto` | flag | No | Enable automatic pattern detection | false |

### search

| Option | Type | Required | Description | Default |
|--------|------|----------|-------------|---------|
| `<query>` | string | Yes | Search query text | - |

## Usage Examples

### Track an Error

```bash
gido muse error-db track --tool cargo --type compile --message "cannot find type \`AuthToken\` in this scope" --file src/auth/handler.rs --context '{"line": 42, "col": 15}'
```

**Output:**
```markdown
## Error Tracked

### ID: ERR-2026-0315-001
  Tool: cargo
  Type: compile
  File: src/auth/handler.rs
  Message: cannot find type `AuthToken` in this scope

### Context
  Line: 42, Column: 15

### Similar Errors Found: 2
  ERR-2026-0312-003 (resolved) - missing import for AuthToken
  ERR-2026-0310-007 (resolved) - type renamed from Token to AuthToken

### Suggested Solutions
  1. Add `use crate::auth::types::AuthToken;` (85% match)
  2. Check if type was recently renamed (72% match)
```

### Get Solution Suggestions

```bash
gido muse error-db suggest --query "borrow checker" --limit 5
```

**Output:**
```markdown
## Error Solutions: "borrow checker"

### Top 5 Suggestions

1. **ERR-2026-0314-002** (95% match)
   Error: cannot borrow `self.data` as mutable
   Resolution: Clone the data before mutation or use RefCell
   Resolved: 2026-03-14

2. **ERR-2026-0312-005** (88% match)
   Error: value borrowed after move
   Resolution: Use `.clone()` or change ownership model
   Resolved: 2026-03-12

3. **ERR-2026-0311-001** (82% match)
   Error: lifetime mismatch in return type
   Resolution: Add explicit lifetime parameter `'a`
   Resolved: 2026-03-11

4. **ERR-2026-0308-012** (75% match)
   Error: temporary value dropped while borrowed
   Resolution: Bind temporary to a variable with `let`
   Resolved: 2026-03-08

5. **ERR-2026-0305-003** (68% match)
   Error: cannot move out of borrowed content
   Resolution: Use `ref` pattern or `.as_ref()`
   Resolved: 2026-03-05
```

### Suggest by File

```bash
gido muse error-db suggest --file src/auth/handler.rs
```

**Output:**
```markdown
## Error Solutions for: src/auth/handler.rs

### Recent Errors in This File: 3

1. **ERR-2026-0315-001** (unresolved)
   cannot find type `AuthToken` in this scope
   Suggestion: Add missing import

2. **ERR-2026-0312-003** (resolved)
   unused variable `token`
   Resolution: Prefixed with underscore `_token`

3. **ERR-2026-0310-007** (resolved)
   type `Token` renamed to `AuthToken`
   Resolution: Updated all references
```

### Resolve an Error

```bash
gido muse error-db resolve ERR-2026-0315-001 --resolution "Added missing import: use crate::auth::types::AuthToken"
```

**Output:**
```markdown
## Error Resolved

### ID: ERR-2026-0315-001
  Status: resolved
  Resolution: Added missing import: use crate::auth::types::AuthToken
  Resolved at: 2026-03-15T14:30:00Z

### Pattern Update
  Similar errors: 3
  Resolution pattern: "missing import" (confidence +5%)
  Knowledge base updated
```

### Analyze Error Patterns

```bash
gido muse error-db analyze --auto
```

**Output:**
```markdown
## Error Pattern Analysis

### Summary
  Total errors tracked: 156
  Resolved: 142 (91%)
  Unresolved: 14 (9%)

### Top Error Patterns

| Pattern | Count | Resolved | Recurrence |
|---------|-------|----------|------------|
| Missing imports | 23 | 23 (100%) | Weekly |
| Borrow checker | 18 | 16 (89%) | Daily |
| Type mismatch | 15 | 15 (100%) | Weekly |
| Unused variables | 12 | 12 (100%) | Daily |
| Lifetime errors | 8 | 6 (75%) | Monthly |

### Auto-detected Patterns
  NEW: "missing derive macro" (5 occurrences, 100% resolved)
  NEW: "wrong number of arguments" (4 occurrences, 75% resolved)

### Recommendations
  1. Create rule for automatic import suggestions
  2. Add pre-commit hook for unused variable warnings
  3. Create skill for borrow checker resolution patterns

### Error Trend (last 4 weeks)
  Week 1: 45 errors (38 resolved)
  Week 2: 42 errors (40 resolved)
  Week 3: 38 errors (36 resolved)
  Week 4: 31 errors (28 resolved)
  Trend: decreasing (-31%)
```

### Show Statistics

```bash
gido muse error-db stats
```

**Output:**
```markdown
## Error Knowledge Base Statistics

### Overview
  Total errors: 156
  Resolved: 142 (91.0%)
  Unresolved: 14 (9.0%)
  Avg resolution time: 12 minutes

### By Tool
| Tool | Count | Resolved | Avg Time |
|------|-------|----------|----------|
| cargo | 89 | 85 (96%) | 8 min |
| npm | 32 | 28 (88%) | 15 min |
| tsc | 21 | 19 (90%) | 12 min |
| clippy | 14 | 10 (71%) | 20 min |

### By Type
| Type | Count | Resolved |
|------|-------|----------|
| compile | 78 | 75 (96%) |
| runtime | 35 | 30 (86%) |
| test | 28 | 25 (89%) |
| lint | 15 | 12 (80%) |

### Top Resolutions
  1. Missing import (23 times)
  2. Clone/borrow fix (18 times)
  3. Type annotation (15 times)

### Knowledge Base Size
  Entries: 156
  Patterns: 42
  Resolution templates: 28
```

### Search Error Knowledge Base

```bash
gido muse error-db search "lifetime"
```

**Output:**
```markdown
## Search Results: "lifetime"

### 8 errors found

1. **ERR-2026-0311-001** (resolved)
   lifetime mismatch in return type
   Tool: cargo | Type: compile
   Resolution: Add explicit lifetime parameter

2. **ERR-2026-0309-004** (resolved)
   borrowed value does not live long enough
   Tool: cargo | Type: compile
   Resolution: Extend scope of borrowed value

3. **ERR-2026-0307-008** (unresolved)
   lifetime bound not satisfied
   Tool: cargo | Type: compile

### Common Solutions for "lifetime" Errors
  1. Add explicit lifetime annotations (75% of cases)
  2. Use owned types instead of references (15%)
  3. Restructure code to satisfy borrow checker (10%)
```

## Error Database Structure

```
.gido/muse/error-db/
├── errors.jsonl             # All tracked errors (append-only)
├── patterns.json            # Detected error patterns
├── resolutions.json         # Resolution templates
└── stats.json               # Aggregated statistics
```

### Error Entry Format

```json
{
  "id": "ERR-2026-0315-001",
  "tool": "cargo",
  "type": "compile",
  "message": "cannot find type `AuthToken` in this scope",
  "file": "src/auth/handler.rs",
  "context": {"line": 42, "col": 15},
  "status": "resolved",
  "resolution": "Added missing import",
  "tracked_at": "2026-03-15T14:00:00Z",
  "resolved_at": "2026-03-15T14:30:00Z"
}
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:analyze` | Analyze code patterns |
| `/gido:muse:suggest` | Generate suggestions from patterns |
| `/gido:muse:domain` | Manage memory domains |
| `/gido:code:fix` | Fix code issues |

## Tips

- **Track Early**: Track errors as soon as they occur for accurate context
- **Resolve Promptly**: Record resolutions immediately after fixing
- **Search First**: Check knowledge base before debugging from scratch
- **Analyze Weekly**: Run `analyze --auto` weekly to detect new patterns
- **Suggest by File**: Use `--file` to find file-specific error history

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Error ID not found" | Verify ID format (ERR-YYYY-MMDD-NNN) |
| "No suggestions found" | Broaden query or lower match threshold |
| "Database empty" | Start tracking errors with `track` command |
| "Pattern detection failed" | Ensure enough resolved errors exist (10+) |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Command successful | Review output |
| 1 | Error/ID not found | Check input parameters |
| 2 | No matching results | Broaden search query |
| 3 | Database write failed | Check file permissions |
| 4 | Invalid JSON context | Fix --context JSON format |
