---
name: muse:evolve
description: 진화 제안 생성
cli_command: gido muse evolve [--domain <domain>]
category: muse
arguments:
  - name: --domain
    description: Filter by specific domain
    required: false
    type: string
examples:
  - command: gido muse evolve
    description: Generate evolution proposals from all domains
  - command: gido muse evolve --domain rust-error-handling
    description: Generate proposals for a specific domain
related:
  - gido:muse:status
  - gido:muse:suggest
  - gido:muse:accept
  - gido:muse:reject
workflows:
  - name: "MUSE Evolution Workflow"
    steps:
      - gido:muse:status
      - gido:muse:evolve
      - Review proposals
      - gido:muse:accept or gido:muse:reject
---

# /gido:muse:evolve - Generate Evolution Proposals

## Overview

Generate evolution proposals from instincts to skills, commands, and agents. Analyzes instinct clusters for promotion readiness using per-domain thresholds from config.toml.

**Core principle**: Instincts mature into structured knowledge. Evolution is the graduation ceremony.

## When to Use

**Use when:**
- Instincts have reached promotion thresholds
- Converting mature patterns to reusable skills
- Creating new commands from learned behaviors
- Promoting instinct clusters to agents
- After `gido muse status` shows READY domains

**Don't use when:**
- Checking system status (use `/gido:muse:status` instead)
- Generating raw suggestions (use `/gido:muse:suggest` instead)
- Accepting/rejecting proposals (use `/gido:muse:accept` or `/gido:muse:reject`)

## CLI Command

```bash
gido muse evolve [--domain <domain>]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--domain` | string | Filter by specific domain | All domains |

## Usage Examples

### Evolve All Domains

```bash
gido muse evolve
```

**Output:**
```markdown
## MUSE Evolution Proposals

### Scanning domains...
  5 domains found
  2 domains meet promotion thresholds

### Proposal 1: rust-error-handling -> SKILL
  ID: evolve-001
  Domain: rust-error-handling
  Instincts: 42
  Avg Confidence: 96%
  Total Occurrences: 520

  Threshold Check (from config.toml):
    Occurrences: 520 / 500 PASS
    Confidence: 96% / 95% PASS

  Proposed Artifact: skills/muse/rust-error-handling/SKILL.md
  Content Preview:
    - Result propagation with ? operator
    - Error mapping at boundaries
    - Custom error types per domain

### Proposal 2: authentication -> COMMAND
  ID: evolve-002
  Domain: authentication
  Instincts: 38
  Avg Confidence: 94%
  Total Occurrences: 510

  Threshold Check (from config.toml):
    Occurrences: 510 / 500 PASS
    Confidence: 94% / 90% PASS (domain override)

  Proposed Artifact: commands/muse/auth-patterns.md

### Skipped Domains
  database: 210 occurrences < 500 threshold
  testing: 180 occurrences < 500 threshold
  api-design: 150 occurrences < 500 threshold

### Next Steps
  Accept: gido muse accept evolve-001
  Reject: gido muse reject evolve-001 --reason "needs more patterns"
  Review: gido muse suggestions
```

### Evolve Specific Domain

```bash
gido muse evolve --domain rust-error-handling
```

**Output:**
```markdown
## MUSE Evolution: rust-error-handling

### Domain Analysis
  Instincts: 42
  Clusters: 4
  Avg Confidence: 96%
  Total Occurrences: 520

### Threshold (from config.toml)
  min_occurrences: 500
  min_confidence: 95

### Promotion Status: READY

### Proposed SKILL.md
---
name: muse:skill:rust-error-handling
description: Rust error handling patterns
confidence: 96
patterns: 42
occurrences: 520
domain: rust-error-handling
---

# Rust Error Handling

## Pattern: Result Propagation
Use `?` operator for Result type error propagation.
Confidence: 98% | Occurrences: 180

## Pattern: Error Mapping
Convert errors at module boundaries with `.map_err()`.
Confidence: 95% | Occurrences: 120

## Pattern: Custom Error Types
Define domain-specific error enums.
Confidence: 94% | Occurrences: 110

## Pattern: Early Return
Return early on validation failure.
Confidence: 92% | Occurrences: 110

### Accept this proposal?
  Accept: gido muse accept evolve-001
  Reject: gido muse reject evolve-001
```

### No Ready Domains

```bash
gido muse evolve
```

**Output:**
```markdown
## MUSE Evolution Proposals

### No domains meet promotion thresholds

### Domain Progress
| Domain | Occurrences | Threshold | Confidence | Threshold |
|--------|-------------|-----------|------------|-----------|
| database | 210 | 500 | 88% | 95% |
| testing | 180 | 500 | 91% | 95% |
| api-design | 150 | 500 | 78% | 95% |

### Tips
  Continue analyzing code to increase occurrences
  Run: gido muse analyze
  Check status: gido muse status
```

## Per-Domain Thresholds

Thresholds can be configured per domain in `config.toml`:

```toml
[muse]
min_occurrences = 500
min_confidence = 95

[muse.domains.authentication]
min_occurrences = 500
min_confidence = 90    # Lower threshold for security-critical domain

[muse.domains.rust-error-handling]
min_occurrences = 500
min_confidence = 95
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:status` | Check promotion readiness |
| `/gido:muse:suggest` | Generate raw suggestions |
| `/gido:muse:accept` | Accept an evolution proposal |
| `/gido:muse:reject` | Reject an evolution proposal |
| `/gido:muse:stats` | View detailed statistics |

## Tips

- **Check Status First**: Run `gido muse status` to see which domains are ready
- **Domain Focus**: Use `--domain` to evolve one domain at a time
- **Review Proposals**: Always review generated SKILL.md before accepting
- **Config Thresholds**: Adjust per-domain thresholds in config.toml for flexibility
- **Iterate**: Rejected proposals inform future learning

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No domains ready" | Continue analyzing code, lower thresholds in config.toml |
| "Domain not found" | Check domain name with `gido muse status` |
| "Config threshold missing" | Add `[muse.domains.<name>]` to config.toml |
| "Proposal generation failed" | Check instinct data integrity |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Proposals generated | Review and accept/reject |
| 1 | No domains ready | Continue learning |
| 2 | Domain not found | Check domain name |
| 3 | Config read failed | Check config.toml |
| 4 | Instinct data corrupted | Re-run analysis |
