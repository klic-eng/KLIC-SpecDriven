---
name: muse:reject
description: 제안 거부
cli_command: gido muse reject <id> [--reason <reason>]
category: muse
arguments:
  - name: id
    description: Suggestion ID to reject
    required: true
    type: string
  - name: --reason
    short: -r
    description: Reason for rejection
    required: false
    type: string
examples:
  - command: gido muse reject evolve-001
    description: Reject evolution proposal evolve-001
  - command: gido muse reject suggest-003 --reason "needs more patterns"
    description: Reject with documented reason
related:
  - gido:muse:accept
  - gido:muse:evolve
  - gido:muse:suggest
  - gido:muse:suggestions
workflows:
  - name: "MUSE Review Workflow"
    steps:
      - gido:muse:evolve or gido:muse:suggest
      - Review proposals
      - gido:muse:accept or gido:muse:reject
      - gido:muse:stats
---

# /gido:muse:reject - Reject Suggestion

## Overview

Reject a pending suggestion by ID with an optional reason. Records the rejection for future learning so MUSE can improve its proposals over time.

**Core principle**: Reject with purpose. Feedback sharpens future proposals.

## When to Use

**Use when:**
- Declining an evolution proposal that is not ready
- Rejecting a low-quality or irrelevant suggestion
- Providing feedback on why a proposal does not meet standards
- Marking a suggestion for future reconsideration

**Don't use when:**
- Accepting a proposal (use `/gido:muse:accept` instead)
- Generating proposals (use `/gido:muse:evolve` instead)
- Listing suggestions (use `/gido:muse:suggestions` instead)

## CLI Command

```bash
gido muse reject <id> [--reason <reason>]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `id` | string | Yes | Suggestion ID (e.g., evolve-001, suggest-003) |

## Options

| Option | Short | Type | Description | Default |
|--------|-------|------|-------------|---------|
| `--reason` | `-r` | string | Reason for rejection | none |

## Usage Examples

### Reject Without Reason

```bash
gido muse reject evolve-002
```

**Output:**
```markdown
## Rejected: evolve-002

### Proposal Details
  Type: COMMAND
  Domain: authentication
  Confidence: 94%
  Patterns: 38

### Status
  Marked as rejected
  No reason provided

### Feedback
  Tip: Use --reason to help MUSE learn from this rejection
  Example: gido muse reject evolve-002 --reason "patterns too fragmented"
```

### Reject With Reason

```bash
gido muse reject suggest-003 --reason "needs more patterns before codifying as a rule"
```

**Output:**
```markdown
## Rejected: suggest-003

### Proposal Details
  Type: RULE
  Name: K-ERROR-001
  Confidence: 92%
  Occurrences: 67

### Rejection
  Reason: needs more patterns before codifying as a rule
  Recorded at: 2026-03-15T14:30:00Z

### Learning Impact
  Reason recorded for future proposal refinement
  Similar proposals will require higher thresholds
  Domain: rust-error-handling threshold adjusted

### Next Steps
  Continue learning: gido muse analyze
  Re-evaluate later: gido muse evolve --domain rust-error-handling
```

### Invalid ID

```bash
gido muse reject nonexistent-id
```

**Output:**
```markdown
## Error: Suggestion not found

  ID: nonexistent-id
  Status: No pending suggestion with this ID

### Available Suggestions
  evolve-001: rust-error-handling -> SKILL (96% confidence)
  evolve-002: authentication -> COMMAND (94% confidence)
  suggest-005: K-AUTH-001 -> RULE (88% confidence)

### Tip
  List all: gido muse suggestions
```

## Rejection Reasons

Common rejection reasons and their learning impact:

| Reason | Impact |
|--------|--------|
| "needs more patterns" | Increases occurrence threshold for domain |
| "low confidence" | Increases confidence threshold for domain |
| "too fragmented" | Requires tighter clustering in future proposals |
| "not relevant" | Deprioritizes domain in future evolution |
| "duplicate" | Marks pattern as already covered |

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:accept` | Accept a pending suggestion |
| `/gido:muse:evolve` | Generate evolution proposals |
| `/gido:muse:suggest` | Generate suggestions |
| `/gido:muse:suggestions` | List pending suggestions |

## Tips

- **Always Provide Reason**: Reasons help MUSE learn and improve future proposals
- **Be Specific**: Vague reasons provide less learning signal
- **Re-evaluate Later**: Rejected proposals can be regenerated after more learning
- **Track Rejections**: Use `gido muse stats` to see rejection patterns
- **Threshold Adjustment**: Rejections automatically influence future thresholds

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Suggestion not found" | Check ID, list with `gido muse suggestions` |
| "Already rejected" | Suggestion was previously rejected |
| "Reason too long" | Keep reasons under 200 characters |
| "Recording failed" | Check MUSE data directory permissions |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Suggestion rejected | Reason recorded |
| 1 | Suggestion not found | Check ID |
| 2 | Already rejected | No action needed |
| 3 | Recording failed | Check permissions |
