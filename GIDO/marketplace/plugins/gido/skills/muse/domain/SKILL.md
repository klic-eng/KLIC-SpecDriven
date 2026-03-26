---
name: muse:domain
description: MUSE 메모리 도메인 관리
cli_command: gido muse domain <subcommand>
category: muse
arguments:
  - name: subcommand
    description: "Sub-command: list, create, status"
    required: true
    type: string
  - name: name
    description: Domain name (for create/status)
    required: false
    type: string
  - name: --description
    description: Domain description (for create)
    required: false
    type: string
  - name: --min-occurrences
    description: Minimum occurrences threshold for promotion
    required: false
    type: number
  - name: --min-confidence
    description: Minimum confidence threshold for promotion
    required: false
    type: number
examples:
  - command: gido muse domain list
    description: List all memory domains
  - command: "gido muse domain create security --description \"Security patterns\" --min-occurrences 50"
    description: Create a new security domain with custom thresholds
  - command: gido muse domain status rust
    description: Show status of the rust domain
related:
  - gido:muse:promote
  - gido:muse:demote
  - gido:muse:analyze
  - gido:muse:suggest
workflows:
  - name: "MUSE Domain Setup Workflow"
    steps:
      - gido:muse:domain create
      - gido:muse:analyze
      - gido:muse:suggest
      - gido:muse:promote
---

# /gido:muse:domain - Memory Domain Management

## Overview

Manage MUSE memory domains. Domains organize learned patterns by topic area (e.g., `rust`, `authentication`, `database`). Each domain has its own instincts, skills, thresholds, and promotion readiness state.

**Core principle**: Organize learning by domain. Domain-specific thresholds enable fine-grained control over pattern maturity.

## When to Use

**Use when:**
- Listing available memory domains
- Creating a new domain for pattern organization
- Checking domain status and promotion readiness
- Configuring domain-specific thresholds

**Don't use when:**
- Analyzing patterns (use `/gido:muse:analyze` instead)
- Promoting skills (use `/gido:muse:promote` instead)
- Generating suggestions (use `/gido:muse:suggest` instead)

## CLI Command

```bash
gido muse domain <subcommand> [args] [options]
```

## Sub-commands

| Sub-command | Description | Arguments |
|-------------|-------------|-----------|
| `list` | List all memory domains | None |
| `create` | Create a new domain | `<name>` (required) |
| `status` | Show domain status | `<name>` (required) |

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `subcommand` | string | Yes | list, create, or status |
| `name` | string | For create/status | Domain name |

## Options (for `create`)

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--description` | string | Domain description | "" |
| `--min-occurrences` | number | Minimum occurrences for promotion | 100 |
| `--min-confidence` | number | Minimum confidence for promotion (0.0-1.0) | 0.85 |

## Usage Examples

### List All Domains

```bash
gido muse domain list
```

**Output:**
```markdown
## MUSE Memory Domains

| Domain | Instincts | Skills | Min Occurrences | Min Confidence | Status |
|--------|-----------|--------|-----------------|----------------|--------|
| rust | 42 | 5 | 100 | 0.85 | active |
| authentication | 28 | 3 | 100 | 0.85 | active |
| database | 18 | 2 | 100 | 0.85 | active |
| testing | 31 | 4 | 50 | 0.80 | active |
| security | 12 | 1 | 200 | 0.90 | active |

### Summary
  Total domains: 5
  Total instincts: 131
  Total skills: 15
  Promotion-ready skills: 8
```

### Create a New Domain

```bash
gido muse domain create security --description "Security patterns and best practices" --min-occurrences 200 --min-confidence 0.90
```

**Output:**
```markdown
## MUSE Domain Created

### Domain: security
  Description: Security patterns and best practices
  Min Occurrences: 200
  Min Confidence: 0.90

### Directory Structure Created
  .gido/muse/domains/security/
  .gido/muse/domains/security/instincts/
  .gido/muse/domains/security/skills/
  .gido/muse/domains/security/config.toml

### config.toml
  [domain]
  name = "security"
  description = "Security patterns and best practices"
  min_occurrences = 200
  min_confidence = 0.90

### Next Steps
  1. Run analysis: gido muse analyze --domain security
  2. Generate suggestions: gido muse suggest --domain security
  3. Check status: gido muse domain status security
```

### Create with Defaults

```bash
gido muse domain create api
```

**Output:**
```markdown
## MUSE Domain Created

### Domain: api
  Description: (none)
  Min Occurrences: 100 (default)
  Min Confidence: 0.85 (default)

### Directory Structure Created
  .gido/muse/domains/api/
  .gido/muse/domains/api/instincts/
  .gido/muse/domains/api/skills/
  .gido/muse/domains/api/config.toml
```

### Show Domain Status

```bash
gido muse domain status rust
```

**Output:**
```markdown
## MUSE Domain Status: rust

### Configuration
  Min Occurrences: 100
  Min Confidence: 0.85

### Instincts
  Total: 42
  High Confidence (85%+): 28
  Medium Confidence (70-84%): 10
  Low Confidence (<70%): 4

### Skills
  Total: 5
  Promoted: 3
  Domain-only: 2

### Promotion Readiness

| Skill | Confidence | Occurrences | Ready |
|-------|------------|-------------|-------|
| error-handling | 92% | 67 | YES |
| result-patterns | 88% | 45 | YES |
| trait-design | 78% | 120 | NO (confidence below 0.85) |
| macro-patterns | 91% | 8 | NO (occurrences below 100) |
| module-structure | 86% | 110 | YES |

### Thresholds
  Promotion-ready: 3 / 5 skills
  Average confidence: 87%
  Total occurrences: 350

### Trend (last 4 weeks)
  Instincts: +12 (30 -> 42)
  Skills: +2 (3 -> 5)
  Avg Confidence: +3% (84% -> 87%)
```

## Domain Directory Structure

```
.gido/muse/domains/{domain}/
├── config.toml              # Domain configuration (thresholds)
├── instincts/               # Domain-specific instincts (JSONL)
│   └── instincts.jsonl
└── skills/                  # Domain-specific skills
    ├── error-handling/
    │   └── SKILL.md
    └── result-patterns/
        └── SKILL.md
```

### config.toml Format

```toml
[domain]
name = "rust"
description = "Rust language patterns"
min_occurrences = 100
min_confidence = 0.85
created_at = "2026-03-15T10:00:00Z"
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:promote` | Promote skill from domain to plugin |
| `/gido:muse:demote` | Demote skill back to domain |
| `/gido:muse:analyze` | Analyze patterns within a domain |
| `/gido:muse:suggest` | Generate suggestions for a domain |

## Tips

- **Custom Thresholds**: Security domains should have higher thresholds (0.90+)
- **Domain Naming**: Use lowercase, single-word names (e.g., `rust`, `database`)
- **Status Check**: Run `status` before promoting to verify readiness
- **Incremental Growth**: Domains grow as patterns are analyzed and learned
- **Threshold Tuning**: Adjust thresholds based on domain maturity

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Domain already exists" | Use a different name or check existing domains |
| "Domain not found" | Verify domain name with `gido muse domain list` |
| "No instincts in domain" | Run `gido muse analyze --domain <name>` first |
| "Config parse error" | Check config.toml syntax |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Command successful | Review output |
| 1 | Domain not found | Check domain name |
| 2 | Domain already exists | Use different name |
| 3 | Invalid configuration | Check threshold values |
| 4 | Directory creation failed | Check permissions |
