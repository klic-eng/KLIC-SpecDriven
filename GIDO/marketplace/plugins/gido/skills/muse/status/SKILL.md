---
name: muse:status
description: MUSE 시스템 상태 확인
cli_command: gido muse status [--memory-domain <domain>]
category: muse
arguments:
  - name: --memory-domain
    description: Filter by specific memory domain
    required: false
    type: string
examples:
  - command: gido muse status
    description: Show overall MUSE system status
  - command: gido muse status --memory-domain rust-error-handling
    description: Show domain-specific status and thresholds
related:
  - gido:muse:stats
  - gido:muse:evolve
  - gido:muse:list
  - gido:muse:suggest
workflows:
  - name: "MUSE Health Check Workflow"
    steps:
      - gido:muse:status
      - gido:muse:stats
      - gido:muse:evolve
---

# /gido:muse:status - MUSE System Status

## Overview

Show MUSE system status including instinct count, skill count, domain list, and promotion readiness. Provides a quick overview of the self-improvement engine's current state.

**Core principle**: Know the state of your learning engine before taking action.

## When to Use

**Use when:**
- Checking how many instincts and skills exist
- Viewing available memory domains
- Checking promotion readiness (500+ occurrences, 95%+ confidence)
- Reviewing domain-specific thresholds from config.toml
- Starting a MUSE session to understand current state

**Don't use when:**
- Viewing detailed statistics (use `/gido:muse:stats` instead)
- Generating evolution proposals (use `/gido:muse:evolve` instead)
- Listing MUSE files (use `/gido:muse:list` instead)

## CLI Command

```bash
gido muse status [--memory-domain <domain>]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--memory-domain` | string | Filter by specific domain | All domains |

## Usage Examples

### Overall Status

```bash
gido muse status
```

**Output:**
```markdown
## MUSE System Status

### Summary
  Instincts: 156
  Skills: 12
  Domains: 5

### Domains
  rust-error-handling (42 instincts)
  authentication (38 instincts)
  database (28 instincts)
  testing (25 instincts)
  api-design (23 instincts)

### Promotion Readiness
  rust-error-handling: READY (520 occurrences, 96% confidence)
  authentication: NOT READY (380 occurrences, 92% confidence)
  database: NOT READY (210 occurrences, 88% confidence)

### Thresholds (default)
  Min Occurrences: 500
  Min Confidence: 95%
```

### Domain-Specific Status

```bash
gido muse status --memory-domain rust-error-handling
```

**Output:**
```markdown
## MUSE Status: rust-error-handling

### Instincts: 42
### Skills: 3
### Avg Confidence: 96%
### Total Occurrences: 520

### Promotion Readiness: READY
  Occurrences: 520 / 500 (threshold)
  Confidence: 96% / 95% (threshold)

### Domain Thresholds (from config.toml)
  min_occurrences: 500
  min_confidence: 95

### Top Instincts
| Pattern | Confidence | Occurrences |
|---------|------------|-------------|
| result_propagation | 98% | 180 |
| error_mapping | 95% | 120 |
| custom_error_types | 94% | 110 |
| early_return | 92% | 110 |

### Next Steps
  Domain is ready for evolution
  Run: gido muse evolve --domain rust-error-handling
```

### No Domains Yet

```bash
gido muse status
```

**Output:**
```markdown
## MUSE System Status

### Summary
  Instincts: 0
  Skills: 0
  Domains: 0

### No domains found
  Run: gido muse analyze to start learning patterns
  Run: gido muse init to initialize MUSE memory
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:stats` | Detailed statistics with histograms |
| `/gido:muse:evolve` | Generate evolution proposals |
| `/gido:muse:list` | List MUSE files |
| `/gido:muse:suggest` | Generate suggestions |

## Tips

- **Quick Health Check**: Run `gido muse status` before any MUSE operation
- **Domain Focus**: Use `--memory-domain` to drill into specific areas
- **Promotion Tracking**: Monitor readiness to know when instincts can evolve
- **Config Thresholds**: Per-domain thresholds override defaults in config.toml

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No instincts found" | Run `gido muse analyze` first |
| "Domain not found" | Check domain name, list with `gido muse status` |
| "Thresholds not loading" | Check `config.toml` for `[muse.domains.<name>]` section |
| "Promotion stuck" | Increase occurrences via more analysis sessions |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Status displayed | Review output |
| 1 | MUSE not initialized | Run `gido muse init` |
| 2 | Domain not found | Check domain name |
| 3 | Config read failed | Check config.toml permissions |
