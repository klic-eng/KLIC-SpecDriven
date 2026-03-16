---
name: muse:accept
description: 제안 수락
cli_command: gido muse accept <id>
category: muse
arguments:
  - name: id
    description: Suggestion ID to accept
    required: true
    type: string
examples:
  - command: gido muse accept evolve-001
    description: Accept evolution proposal evolve-001
  - command: gido muse accept suggest-003
    description: Accept suggestion suggest-003
related:
  - gido:muse:reject
  - gido:muse:evolve
  - gido:muse:suggest
  - gido:muse:suggestions
workflows:
  - name: "MUSE Acceptance Workflow"
    steps:
      - gido:muse:evolve or gido:muse:suggest
      - Review proposals
      - gido:muse:accept
      - Verify created artifact
---

# /gido:muse:accept - Accept Suggestion

## Overview

Accept a pending suggestion by ID. Creates the suggested artifact (skill, rule, or hook) and registers it in the MUSE system.

**Core principle**: Accept what works. Turn validated proposals into permanent knowledge.

## When to Use

**Use when:**
- Approving an evolution proposal from `gido muse evolve`
- Accepting a suggestion from `gido muse suggest`
- Creating a skill/rule/hook from a validated proposal
- After reviewing and approving a pending suggestion

**Don't use when:**
- Rejecting a proposal (use `/gido:muse:reject` instead)
- Generating proposals (use `/gido:muse:evolve` instead)
- Listing suggestions (use `/gido:muse:suggestions` instead)

## CLI Command

```bash
gido muse accept <id>
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `id` | string | Yes | Suggestion ID (e.g., evolve-001, suggest-003) |

## Usage Examples

### Accept Evolution Proposal

```bash
gido muse accept evolve-001
```

**Output:**
```markdown
## Accepted: evolve-001

### Proposal Details
  Type: SKILL
  Domain: rust-error-handling
  Confidence: 96%
  Patterns: 42

### Created Artifact
  File: .gido/muse/skills/muse:skill:rust-error-handling.md
  Type: Skill definition
  Status: Active

### Registration
  Added to skill registry
  Instincts marked as promoted
  Domain status updated

### Next Steps
  View: gido muse list --type skills
  Test: Skill is now available for use
```

### Accept Suggestion

```bash
gido muse accept suggest-003
```

**Output:**
```markdown
## Accepted: suggest-003

### Proposal Details
  Type: RULE
  Name: K-ERROR-001
  Confidence: 92%
  Occurrences: 67

### Created Artifact
  File: .gido/muse/rules/error-propagation.toml
  Type: Quality rule
  Status: Active

### Registration
  Added to rules registry
  Pattern marked as codified

### Next Steps
  View: gido muse list --type rules
  Check: Rule is now enforced during quality checks
```

### Invalid ID

```bash
gido muse accept nonexistent-id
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
  Generate new: gido muse evolve
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:reject` | Reject a pending suggestion |
| `/gido:muse:evolve` | Generate evolution proposals |
| `/gido:muse:suggest` | Generate suggestions |
| `/gido:muse:suggestions` | List pending suggestions |

## Tips

- **Review First**: Always review the proposal details before accepting
- **Check Confidence**: Higher confidence proposals are more reliable
- **Verify Artifact**: Check the created file after acceptance
- **Batch Accept**: Accept multiple proposals sequentially for efficiency
- **Track Promotions**: Accepted instincts are marked as promoted

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Suggestion not found" | Check ID, list with `gido muse suggestions` |
| "Already accepted" | Suggestion was previously accepted |
| "File creation failed" | Check write permissions on `.gido/muse/` |
| "Registry update failed" | Check MUSE data integrity |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Suggestion accepted | Verify created artifact |
| 1 | Suggestion not found | Check ID |
| 2 | Already accepted | No action needed |
| 3 | File creation failed | Check permissions |
| 4 | Registry update failed | Check data integrity |
