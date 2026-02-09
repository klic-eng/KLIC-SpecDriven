---
name: gido:analyze:diff
description: Use when comparing spec changes across Git history, tracking evolution over time
cli_command: gido analyze diff <spec>
category: analyze
arguments:
  - name: spec
    description: Spec name to compare
    required: true
    type: string
  - name: --commit
    description: Compare against specific commit (default: HEAD~1)
    required: false
    type: string
  - name: --format
    description: Output format (text, json, html)
    required: false
    type: string
  - name: --stat
    description: Summary statistics only
    required: false
    type: boolean
examples:
  - command: gido analyze diff user-auth
    description: Compare user-auth spec with previous commit
  - command: gido analyze diff user-auth --commit HEAD~3
    description: Compare against 3 commits ago
  - command: gido analyze diff user-auth --format html
    description: Generate HTML diff report
related:
  - gido:analyze:gap
  - gido:analyze:sync
  - gido:util:export
workflows:
  - name: "Spec Diff Workflow"
    steps:
      - Make spec changes
      - gido:analyze:diff
      - Review evolution
      - Commit or adjust
---

# /gido:analyze:diff - Git-Based Spec Change Comparison

## Overview

Compare spec changes across Git history. Tracks requirement additions, modifications, and deletions over time.

**Core principle**: History matters. Understand how specs evolved.

## When to Use

**Use when:**
- Reviewing spec changes before commit
- Understanding spec evolution
- Tracking requirement history
- Investigating when something changed
- Release notes generation

**Don't use when:**
- Just viewing current spec (use `/gido:spec` instead)
- Comparing spec vs code (use `/gido:analyze:gap` instead)

## CLI Command

```bash
gido analyze diff <spec> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec` | string | Yes | Spec name to compare |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--commit` | string | Compare against commit (HEAD~1, hash, tag) | HEAD~1 |
| `--format` | string | Output: text, json, html | text |
| `--stat` | flag | Summary statistics only | false |

## Change Categories

### Added Requirements

New requirements added since comparison point:

```markdown
### Added (2)

+ ✅ **[G-SFR-AUTH-006]** MVP
+ WHEN user requests password reset
+ THE SYSTEM SHALL send reset email (MUST)

+ 🔵 **[G-SFR-AUTH-007]** Core
+ WHEN user provides valid TOTP code
+ THE SYSTEM SHALL enable 2FA (SHOULD)
```

### Modified Requirements

Requirements changed since comparison point:

```markdown
### Modified (1)

~ ✅ **[G-SFR-AUTH-002]** MVP
- WHEN user submits credentials
- THE SYSTEM SHALL validate password (MUST)
+ WHEN user submits credentials
+ THE SYSTEM SHALL validate password with Argon2id (MUST)

**Change**: Added specific algorithm requirement
```

### Deleted Requirements

Requirements removed since comparison point:

```markdown
### Deleted (1)

- 🔵 **[G-SFR-AUTH-005]** Core
- WHEN user is inactive for 30 days
- THE SYSTEM SHALL suspend account (SHOULD)

**Reason**: Feature postponed to Product tier
```

## Usage Examples

### Basic Diff

```bash
gido analyze diff user-auth
```

**Output:**
```markdown
## Spec Diff: user-auth

**Comparing**: HEAD vs HEAD~1
**Date**: 2026-02-09 14:30:00

### Summary
| Change | Count |
|--------|-------|
| Added | 2 |
| Modified | 1 |
| Deleted | 1 |
| Unchanged | 5 |

### Details

#### Added Requirements

+ ✅ **[G-SFR-AUTH-006]** MVP
  WHEN user requests password reset
  THE SYSTEM SHALL send reset email (MUST)

+ 🔵 **[G-SFR-AUTH-007]** Core
  WHEN user provides valid TOTP code
  THE SYSTEM SHALL enable 2FA (SHOULD)

#### Modified Requirements

~ ✅ **[G-SFR-AUTH-002]** MVP
  - WHEN user submits credentials
  - THE SYSTEM SHALL validate password (MUST)
  + WHEN user submits credentials
  + THE SYSTEM SHALL validate password with Argon2id (MUST)

**Change**: Added Argon2id specification

#### Deleted Requirements

- 🔵 **[G-SFR-AUTH-005]** Core
  WHEN user is inactive for 30 days
  THE SYSTEM SHALL suspend account (SHOULD)

**Reason**: Moved to Product tier
```

### Compare with Specific Commit

```bash
gido analyze diff user-auth --commit abc1234
```

Compares against specific commit hash.

### Compare Multiple Commits Back

```bash
gido analyze diff user-auth --commit HEAD~5
```

Shows changes from 5 commits ago.

### Statistics Only

```bash
gido analyze diff user-auth --stat
```

**Output:**
```markdown
## Spec Diff Statistics: user-auth

| Metric | Count |
|--------|-------|
| Total Requirements | 8 |
| Added | 2 |
| Modified | 1 |
| Deleted | 1 |
| Unchanged | 5 |
| Net Change | +1 |

### Tier Changes
| Tier | Before | After | Change |
|------|--------|-------|--------|
| MVP | 3 | 3 | 0 |
| Core | 2 | 3 | +1 |
| Product | 1 | 2 | +1 |
| RFP | 0 | 0 | 0 |
```

### HTML Output

```bash
gido analyze diff user-auth --format html --output diff.html
```

Generates styled HTML with side-by-side comparison.

### JSON Output

```bash
gido analyze diff user-auth --format json
```

**Output:**
```json
{
  "spec": "user-auth",
  "from_commit": "abc1234",
  "to_commit": "HEAD",
  "summary": {
    "added": 2,
    "modified": 1,
    "deleted": 1,
    "unchanged": 5
  },
  "changes": [
    {
      "id": "G-SFR-AUTH-006",
      "type": "added",
      "tier": "mvp",
      "requirement": "WHEN user requests password reset THE SYSTEM SHALL send reset email (MUST)"
    }
  ]
}
```

## Diff Formats

### Text Format

Human-readable text with symbols:
- `+` Added
- `~` Modified
- `-` Deleted
- ` ` Unchanged

### JSON Format

Machine-readable for automation:
```json
{
  "changes": [
    { "id": "G-SFR-001", "type": "added", "tier": "mvp" }
  ]
}
```

### HTML Format

Styled with:
- Side-by-side comparison
- Color coding (green=added, red=deleted, yellow=modified)
- Collapsible sections
- Print-friendly

## Commit References

| Reference | Meaning | Example |
|-----------|---------|---------|
| `HEAD~1` | Previous commit | Default |
| `HEAD~3` | 3 commits ago | |
| `abc1234` | Commit hash | Specific commit |
| `v1.0.0` | Tag | Release tag |
| `main` | Branch | Branch tip |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:analyze:gap` | Spec vs implementation gap |
| `/gido:analyze:sync` | Sync status check |
| `/gido:util:export` | Export spec with history |

## Workflow Context

```mermaid
graph LR
    A[Edit Spec] --> B["/gido:analyze:diff"]
    B --> C{Review Changes}
    C -->|Accept| D[Commit]
    C -->|Reject| E[Adjust]
    E --> B
```

## Tips

- **Review Before Commit**: Check diff before committing spec changes
- **Use HTML for Reviews**: Best for sharing with team
- **Track Evolution**: Compare with tags for release history
- **Statistics First**: Use `--stat` for quick overview
- **Understand Context**: Know why requirements changed

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec not in Git history" | Spec may be new, check if exists at target commit |
| "No diff output" | No changes between commits |
| "Invalid commit" | Check commit hash or reference |
| "Merge conflicts" | Resolve conflicts first |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Diff complete | Review changes |
| 1 | Spec not found | Check spec name |
| 2 | Invalid commit | Check commit reference |
| 3 | Git error | Check Git repository |

## Use Cases

### Use Case 1: Pre-Commit Review

```bash
# Review spec changes before committing
gido analyze diff user-auth

# Result: Shows 1 modified, 2 added
# Decision: Changes look good, proceed with commit
```

### Use Case 2: Release History

```bash
# What changed since last release?
gido analyze diff user-auth --commit v1.0.0

# Result: Shows all changes since v1.0.0 tag
# Use for release notes
```

### Use Case 3: Investigation

```bash
# When was this requirement added?
gido analyze diff user-auth --commit HEAD~10

# Result: Scan for requirement in output
# Found: Added in HEAD~5
```

## Diff-Based Workflow

### 1. Edit Spec

```bash
gido spec edit user-auth
# Add new requirement G-SFR-AUTH-006
```

### 2. Review Diff

```bash
gido analyze diff user-auth
# Shows added requirement
```

### 3. Commit

```bash
git add .gido/specs/user-auth/
git commit -m "feat: add password reset requirement"
```

### 4. Track Evolution

```bash
# Later, see what changed
gido analyze diff user-auth --commit HEAD~5
```

## HTML Diff Features

When using `--format html`:

- **Side-by-side view**: Before/After comparison
- **Unified view**: Traditional diff format
- **Color coding**:
  - Green background: Added
  - Red background: Deleted
  - Yellow background: Modified
- **Line numbers**: For easy reference
- ** collapsible sections**: By requirement ID
- **Print friendly**: Optimized for PDF export

## Statistics Metrics

### Requirement Metrics

| Metric | Description |
|--------|-------------|
| Total | Total requirements in current spec |
| Added | New requirements added |
| Modified | Requirements changed |
| Deleted | Requirements removed |
| Unchanged | Requirements unchanged |
| Net Change | (+/-) Overall count |

### Tier Metrics

| Tier | Before | After | Change |
|------|--------|-------|--------|
| MVP | Count | Count | +/- |
| Core | Count | Count | +/- |
| Product | Count | Count | +/- |
| RFP | Count | Count | +/- |

### Priority Metrics

| Priority | Before | After | Change |
|----------|--------|-------|--------|
| MUST | Count | Count | +/- |
| SHOULD | Count | Count | +/- |
| MAY | Count | Count | +/- |
