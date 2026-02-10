---
name: gido:muse:suggestions
description: Use when listing pending MUSE suggestions (SKILL.md, rules, hooks)
cli_command: gido muse suggestions [options]
category: muse
arguments: []
options:
  - name: --type
    description: Filter by type (skill, rule, hook, all)
    required: false
    type: string
  - name: --pending
    description: Show only pending (not applied) suggestions
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido muse suggestions
    description: List all pending suggestions
  - command: gido muse suggestions --type skill
    description: List only skill suggestions
related:
  - gido:muse:suggest
  - gido:muse:analyze
  - gido:muse:evolve
workflows:
  - name: "MUSE Review Workflow"
    steps:
      - gido:muse:suggest
      - gido:muse:suggestions
      - Review and select
      - Apply or dismiss
---

# /gido:muse:suggestions - List Suggestions

## Overview

List pending MUSE suggestions. Shows generated SKILL.md files, rules, and hooks awaiting review.

**Core principle**: Visibility into pending improvements. Review suggestions before applying.

## When to Use

**Use when:**
- Reviewing generated suggestions
- Checking pending items
- Filtering suggestions by type
- Preparing to apply suggestions

**Don't use when:**
- Generating suggestions (use `/gido:muse:suggest` instead)
- Applying suggestions (use `gido muse suggest --apply` instead)
- Analyzing patterns (use `/gido:muse:analyze` instead)

## CLI Command

```bash
gido muse suggestions [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--type` | string | Filter: skill, rule, hook, all | all |
| `--pending` | flag | Show only pending (not applied) | true |
| `--format` | string | Output: text, json, markdown | text |
| `--details` | flag | Show suggestion details | false |

## Usage Examples

### List All Suggestions

```bash
gido muse suggestions
```

**Output:**
```markdown
## Pending MUSE Suggestions

### Summary
  Total: 8 suggestions
  Skills: 5
  Rules: 2
  Hooks: 1

### SKILL Suggestions (5)

| ID | Name | Confidence | Patterns | Domain | Age |
|----|------|------------|----------|--------|-----|
| S001 | error-handling | 95% | 10 | rust | 2h |
| S002 | authentication | 92% | 12 | auth | 2h |
| S003 | database | 88% | 18 | db | 2h |
| S004 | testing | 85% | 8 | test | 2h |
| S005 | api-endpoint | 83% | 15 | api | 2h |

### Rule Suggestions (2)

| ID | Name | Confidence | Occurrences | Severity |
|----|------|------------|-------------|----------|
| R001 | K-ERROR-001 | 95% | 67 | high |
| R002 | K-AUTH-001 | 88% | 42 | high |

### Hook Suggestions (1)

| ID | Event | Confidence | Action |
|----|-------|------------|--------|
| H001 | PostToolUse | 82% | format-code |

### Actions:
  View details: gido muse suggestions --details
  Apply all: gido muse suggest --apply
  Apply by ID: gido muse apply <id>
  Dismiss: gido muse dismiss <id>
```

### Filter by Type

```bash
gido muse suggestions --type skill
```

**Output:**
```markdown
## Skill Suggestions (5)

### S001: error-handling
**Confidence**: 95%
**Patterns**: 10
**Occurrences**: 67
**Domain**: rust
**Age**: 2 hours

**Patterns included:**
- Result propagation with `?` operator (95%, 67 occurrences)
- Error mapping at boundaries (88%, 23 occurrences)
- Custom error types (82%, 15 occurrences)

**Preview:**
```rust
fn authenticate(id: Uuid) -> Result<Token, Error> {
    let user = get_user(id)?;
    create_token(user)
}
```

### S002: authentication
**Confidence**: 92%
**Patterns**: 12
**Domain**: auth

**Patterns included:**
- JWT token creation (95%, 42 occurrences)
- Password hashing (88%, 15 occurrences)
- Token validation (82%, 28 occurrences)

### S003: database
**Confidence**: 88%
**Patterns**: 18
**Domain**: db

**Patterns included:**
- Diesel ORM patterns (91%, 38 occurrences)
- Transaction blocks (85%, 23 occurrences)
- Connection pooling (78%, 12 occurrences)

### S004: testing
**Confidence**: 85%
**Patterns**: 8
**Domain**: test

### S005: api-endpoint
**Confidence**: 83%
**Patterns**: 15
**Domain**: api
```

### Show Details

```bash
gido muse suggestions --details
```

**Output:**
```markdown
## S001: error-handling (SKILL)

### Metadata
- **ID**: S001
- **Type**: SKILL
- **Confidence**: 95%
- **Patterns**: 10
- **Occurrences**: 67
- **Domain**: rust
- **Created**: 2026-02-09 15:30
- **Source**: Code analysis

### Patterns

1. **Result Propagation** (95%, 67 occurrences)
   ```rust
   let result = operation()?;
   ```
   Use `?` operator for Result type error propagation

2. **Error Mapping** (88%, 23 occurrences)
   ```rust
   .map_err(|e| Error::Authentication(e.to_string()))?
   ```
   Convert errors at module boundaries

3. **Custom Error Types** (82%, 15 occurrences)
   ```rust
   #[derive(Debug, thiserror::Error)]
   enum Error { ... }
   ```
   Define domain-specific error types

### Recommended SKILL.md

```markdown
# Rust Error Handling

## Pattern: Result Propagation

Use `?` operator for error propagation.

## Pattern: Error Mapping

Convert errors at boundaries with `.map_err()`.

## Pattern: Custom Errors

Define domain errors with `thiserror`.
```

### Apply or Dismiss
  Apply: gido muse apply S001
  Dismiss: gido muse dismiss S001
  View raw: gido muse suggestions S001 --raw
```

### JSON Format

```bash
gido muse suggestions --format json
```

**Output:**
```json
{
  "total": 8,
  "skills": [
    {
      "id": "S001",
      "name": "error-handling",
      "type": "skill",
      "confidence": 0.95,
      "patterns": 10,
      "occurrences": 67,
      "domain": "rust",
      "created_at": "2026-02-09T15:30:00Z",
      "status": "pending"
    }
  ],
  "rules": [
    {
      "id": "R001",
      "name": "K-ERROR-001",
      "type": "rule",
      "confidence": 0.95,
      "occurrences": 67,
      "severity": "high",
      "created_at": "2026-02-09T15:30:00Z",
      "status": "pending"
    }
  ],
  "hooks": [
    {
      "id": "H001",
      "name": "post-edit:format",
      "type": "hook",
      "event": "PostToolUse",
      "confidence": 0.82,
      "created_at": "2026-02-09T15:30:00Z",
      "status": "pending"
    }
  ]
}
```

### Show Applied Too

```bash
gido muse suggestions --no-pending
```

**Output:**
```markdown
## All Suggestions (Including Applied)

### Pending (8)
  [Same as above]

### Applied (3)

| ID | Name | Type | Applied At |
|----|------|------|------------|
| S010 | logging | SKILL | 2026-02-08 10:00 |
| R010 | K-LOG-001 | Rule | 2026-02-08 10:05 |
| H010 | pre-commit:check | Hook | 2026-02-08 10:10 |

### Dismissed (2)

| ID | Name | Type | Dismissed At |
|----|------|------|-------------|
| S009 | unused-pattern | SKILL | 2026-02-08 09:00 |
| R009 | K-OLD-001 | Rule | 2026-02-08 09:05 |
```

## Suggestion Status

| Status | Description | Action |
|--------|-------------|--------|
| pending | Awaiting review | Apply or dismiss |
| applied | Created and active | View or remove |
| dismissed | Rejected | Can restore |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:suggest` | Generate suggestions |
| `/gido:muse:analyze` | Analyze patterns |
| `/gido:muse:evolve` | Evolve to commands/agents |

## Tips

- **Review Details**: Use `--details` to see full suggestion content
- **Filter by Type**: Use `--type` to focus on specific areas
- **JSON Output**: Use `--format json` for programmatic access
- **Age Matters**: Older suggestions may be stale

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No suggestions" | Run `gido muse suggest` first |
| "Empty list" | No pending suggestions, check with `--no-pending` |
| "Invalid format" | Use valid format: text, json, markdown |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Suggestions listed | Review output |
| 1 | No suggestions found | Run `gido muse suggest` |
| 2 | Invalid type filter | Use valid type name |

## Suggestion Lifecycle

```
Pattern Analysis
    ↓
Generate (gido muse suggest)
    ↓
Pending (gido muse suggestions)
    ↓
    ├─→ Apply (gido muse apply) → Active
    ├─→ Dismiss (gido muse dismiss) → Dismissed
    └─→ Ignore → Stale
```

## Bulk Operations

```bash
# Apply all high-confidence skills
gido muse suggestions --type skill --format json | \
  jq '.skills[] | select(.confidence >= 0.90)' | \
  xargs -I {} gido muse apply {}

# Dismiss all low-confidence
gido muse suggestions --format json | \
  jq '.[] | select(.confidence < 0.70)' | \
  xargs -I {} gido muse dismiss {}
```

## Integration with Claude Code

```bash
# Export suggestions for Claude Code review
gido muse suggestions --format json > suggestions.json

# In Claude Code:
# "Review the suggestions in suggestions.json and recommend which to apply"
```
