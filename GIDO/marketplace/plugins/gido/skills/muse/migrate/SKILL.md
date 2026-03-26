---
name: muse:migrate
description: 도메인 기반 디렉토리 구조로 마이그레이션
cli_command: gido muse migrate
category: muse
arguments:
  - name: --dry-run
    description: Preview migration without making changes
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido muse migrate
    description: Migrate flat instincts to domain-based structure
  - command: gido muse migrate --dry-run
    description: Preview migration without changes
related:
  - gido:muse:list
  - gido:muse:analyze
  - gido:muse:init
workflows:
  - name: "MUSE Migration Workflow"
    steps:
      - gido:muse:migrate --dry-run
      - Review migration plan
      - gido:muse:migrate
      - gido:muse:list
---

# /gido:muse:migrate - Domain Structure Migration

## Overview

Migrate from flat `instincts.jsonl` to domain-based directory structure. Moves instincts into `domains/` subdirectories based on their domain field and creates domain configs from existing patterns.

**Core principle**: Organize knowledge by domain. Scale MUSE memory as patterns grow.

## When to Use

**Use when:**
- Upgrading from flat instincts.jsonl to domain directories
- Reorganizing patterns after significant growth
- First-time domain structure setup
- Consolidating patterns into domain-specific files

**Don't use when:**
- Already using domain-based structure
- Just adding new patterns (use `/gido:muse:append` instead)
- Analyzing patterns (use `/gido:muse:analyze` instead)

## CLI Command

```bash
gido muse migrate
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--dry-run` | flag | Preview migration without making changes | false |
| `--format` | string | Output: text, json, markdown | text |

## Usage Examples

### Preview Migration (Dry Run)

```bash
gido muse migrate --dry-run
```

**Output:**
```markdown
## MUSE Migration Plan (dry run)

### Source
  File: .gido/muse/instincts.jsonl
  Total instincts: 156

### Domain Distribution
| Domain | Count | Percentage |
|--------|-------|-----------|
| rust | 42 | 27% |
| authentication | 28 | 18% |
| database | 23 | 15% |
| testing | 19 | 12% |
| api | 15 | 10% |
| error-handling | 12 | 8% |
| observability | 9 | 6% |
| uncategorized | 8 | 5% |

### Planned Structure
  .gido/muse/domains/
  ├── rust/
  │   ├── config.toml          (NEW)
  │   └── instincts.jsonl      (42 entries)
  ├── authentication/
  │   ├── config.toml          (NEW)
  │   └── instincts.jsonl      (28 entries)
  ├── database/
  │   ├── config.toml          (NEW)
  │   └── instincts.jsonl      (23 entries)
  ├── testing/
  │   ├── config.toml          (NEW)
  │   └── instincts.jsonl      (19 entries)
  ├── api/
  │   ├── config.toml          (NEW)
  │   └── instincts.jsonl      (15 entries)
  ├── error-handling/
  │   ├── config.toml          (NEW)
  │   └── instincts.jsonl      (12 entries)
  ├── observability/
  │   ├── config.toml          (NEW)
  │   └── instincts.jsonl      (9 entries)
  └── uncategorized/
      ├── config.toml          (NEW)
      └── instincts.jsonl      (8 entries)

### Actions
  Directories to create: 8
  Config files to generate: 8
  Instinct files to write: 8
  Original file: BACKUP to instincts.jsonl.bak

### No changes made (dry run)
  Run `gido muse migrate` to execute
```

### Execute Migration

```bash
gido muse migrate
```

**Output:**
```markdown
## MUSE Migration Complete

### Migration Summary
  Source: .gido/muse/instincts.jsonl (156 entries)
  Backup: .gido/muse/instincts.jsonl.bak

### Domains Created: 8
| Domain | Instincts | Config | Status |
|--------|-----------|--------|--------|
| rust | 42 | generated | migrated |
| authentication | 28 | generated | migrated |
| database | 23 | generated | migrated |
| testing | 19 | generated | migrated |
| api | 15 | generated | migrated |
| error-handling | 12 | generated | migrated |
| observability | 9 | generated | migrated |
| uncategorized | 8 | generated | migrated |

### Domain Config Example (rust/config.toml)
  [domain]
  name = "rust"
  description = "Rust language patterns"
  instinct_count = 42
  avg_confidence = 0.87
  created_at = "2026-03-15"

  [thresholds]
  min_confidence = 0.7
  evolve_threshold = 0.9

### Verification
  Total instincts migrated: 156/156
  Integrity check: PASSED
  No data loss detected

### Next Steps
  1. Review domain configs: `gido muse list --type domains`
  2. Analyze by domain: `gido muse analyze --domain rust`
  3. Search across domains: `gido muse search "pattern"`
```

### JSON Output

```bash
gido muse migrate --dry-run --format json
```

**Output:**
```json
{
  "dry_run": true,
  "source": ".gido/muse/instincts.jsonl",
  "total_instincts": 156,
  "domains": [
    {
      "name": "rust",
      "count": 42,
      "percentage": 27,
      "avg_confidence": 0.87
    },
    {
      "name": "authentication",
      "count": 28,
      "percentage": 18,
      "avg_confidence": 0.85
    }
  ],
  "actions": {
    "directories_to_create": 8,
    "configs_to_generate": 8,
    "instinct_files_to_write": 8
  }
}
```

## Migration Structure

### Before (Flat)

```
.gido/muse/
├── instincts.jsonl       # All 156 instincts in one file
├── memory.md
└── skills/
```

### After (Domain-Based)

```
.gido/muse/
├── instincts.jsonl.bak   # Backup of original
├── memory.md
├── skills/
└── domains/
    ├── rust/
    │   ├── config.toml
    │   └── instincts.jsonl
    ├── authentication/
    │   ├── config.toml
    │   └── instincts.jsonl
    └── .../
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:list` | List MUSE files and domains |
| `/gido:muse:analyze` | Analyze patterns by domain |
| `/gido:muse:init` | Initialize MUSE system |
| `/gido:muse:search` | Search across domains |

## Tips

- **Dry Run First**: Always preview with `--dry-run` before migrating
- **Backup**: Migration automatically creates `.bak` backup of original file
- **Idempotent**: Running migrate again on already-migrated data is safe
- **Uncategorized**: Instincts without a domain field go to `uncategorized/`
- **Config Tuning**: Edit domain `config.toml` files to customize per-domain thresholds

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No instincts.jsonl found" | Run `gido muse analyze` first to generate instincts |
| "Already migrated" | Domain structure already exists, no action needed |
| "Domain parse error" | Check instinct entries have valid domain field |
| "Permission denied" | Check write access to .gido/muse/ directory |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Migration complete | Verify with `gido muse list` |
| 1 | No instincts file found | Run `gido muse analyze` first |
| 2 | Already migrated | No action needed |
| 3 | Write failed | Check directory permissions |
