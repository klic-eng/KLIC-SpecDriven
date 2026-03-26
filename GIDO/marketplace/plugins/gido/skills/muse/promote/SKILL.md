---
name: muse:promote
description: MUSE 스킬 프로모션
cli_command: gido muse promote <spec>
category: muse
arguments:
  - name: spec
    description: "Domain:skill-name format (e.g., rust:error-handling)"
    required: true
    type: string
  - name: --dry-run
    description: Preview promotion without copying files
    required: false
    type: boolean
  - name: --force
    description: Overwrite existing skill in plugin path
    required: false
    type: boolean
examples:
  - command: gido muse promote rust:error-handling
    description: Promote rust domain error-handling skill to plugin path
  - command: gido muse promote authentication:jwt-flow --dry-run
    description: Preview promotion of jwt-flow skill
related:
  - gido:muse:demote
  - gido:muse:suggest
  - gido:muse:analyze
  - gido:muse:domain
workflows:
  - name: "MUSE Skill Promotion Workflow"
    steps:
      - gido:muse:analyze
      - gido:muse:suggest
      - gido:muse:promote
      - Review promoted skill
---

# /gido:muse:promote - Promote MUSE Skill to Plugin

## Overview

Promote a MUSE-generated skill from domain space to plugin path. Copies the validated SKILL.md from `.gido/muse/domains/{domain}/skills/` to `GIDO/marketplace/plugins/gido/skills/muse/`, making it available as a first-class plugin skill.

**Core principle**: Graduate learned patterns into production skills. Only promote validated, high-confidence skills.

## When to Use

**Use when:**
- A MUSE-generated skill has reached sufficient maturity
- Skill confidence exceeds promotion threshold
- Moving a domain-local skill to plugin-wide availability
- Making a learned pattern available across projects

**Don't use when:**
- Skill confidence is below threshold (refine first with `/gido:muse:suggest`)
- Removing a skill from plugin path (use `/gido:muse:demote` instead)
- Creating a brand new skill (use `/gido:muse:suggest --apply` instead)

## CLI Command

```bash
gido muse promote <spec>
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec` | string | Yes | Domain:skill-name format (e.g., `rust:error-handling`) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--dry-run` | flag | Preview promotion without copying | false |
| `--force` | flag | Overwrite existing skill in plugin path | false |
| `--validate` | flag | Run validation before promotion | true |
| `--backup` | flag | Create backup before overwriting | true |

## Usage Examples

### Promote a Skill

```bash
gido muse promote rust:error-handling
```

**Output:**
```markdown
## MUSE Skill Promotion

### Source
  Domain: rust
  Skill: error-handling
  Path: .gido/muse/domains/rust/skills/error-handling/SKILL.md

### Validation
  Frontmatter: valid
  Name field: muse:error-handling
  Confidence: 92% (threshold: 80%)
  Occurrences: 67 (threshold: 10)

### Promotion
  Source: .gido/muse/domains/rust/skills/error-handling/SKILL.md
  Target: GIDO/marketplace/plugins/gido/skills/muse/error-handling/SKILL.md
  Status: promoted

### Next Steps
  1. Review promoted skill at target path
  2. Sync to mirrors: bash scripts/check-plugin-drift.sh
  3. Test skill invocation: /gido:muse:error-handling
```

### Dry Run Preview

```bash
gido muse promote authentication:jwt-flow --dry-run
```

**Output:**
```markdown
## MUSE Skill Promotion (DRY RUN)

### Would promote:
  From: .gido/muse/domains/authentication/skills/jwt-flow/SKILL.md
  To:   GIDO/marketplace/plugins/gido/skills/muse/jwt-flow/SKILL.md

### Validation:
  Frontmatter: valid
  Confidence: 88%
  Status: WOULD SUCCEED

### No files were modified (dry run)
```

### Force Overwrite

```bash
gido muse promote rust:error-handling --force
```

**Output:**
```markdown
## MUSE Skill Promotion (FORCE)

### Existing skill found at target
  Backup: GIDO/marketplace/plugins/gido/skills/muse/error-handling/SKILL.md.bak

### Overwriting with domain version
  Source confidence: 95% (was 88%)
  Status: promoted (overwritten)
```

## Promotion Criteria

| Criteria | Threshold | Description |
|----------|-----------|-------------|
| Confidence | 80%+ | Minimum pattern confidence |
| Occurrences | 10+ | Real-world usage count |
| Valid Frontmatter | Required | name, description fields present |
| No Conflicts | Check | Target path must not exist (unless --force) |

## Promotion Flow

```
.gido/muse/domains/{domain}/skills/{name}/
    |
    | gido muse promote {domain}:{name}
    |
    v
1. Validate SKILL.md (frontmatter, confidence, format)
2. Check target path (conflict detection)
3. Copy SKILL.md to plugin path
4. Update skill registry
5. Report promotion status
    |
    v
GIDO/marketplace/plugins/gido/skills/muse/{name}/SKILL.md
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:demote` | Reverse promotion, move back to domain |
| `/gido:muse:suggest` | Generate skills from patterns |
| `/gido:muse:analyze` | Analyze patterns for promotion candidates |
| `/gido:muse:domain` | Manage memory domains |

## Tips

- **Validate First**: Use `--dry-run` to preview before promoting
- **Check Confidence**: Only promote skills with 80%+ confidence
- **Sync After**: Run `scripts/check-plugin-drift.sh` after promotion
- **Force Carefully**: Use `--force` only when you intentionally want to overwrite
- **Domain Cleanup**: After promotion, the domain copy remains as reference

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Skill not found in domain" | Verify domain:skill-name format and path |
| "Validation failed" | Check SKILL.md frontmatter and confidence |
| "Target already exists" | Use `--force` to overwrite or `--dry-run` to preview |
| "Permission denied" | Check write permissions on plugin directory |
| "Below confidence threshold" | Refine skill with more patterns before promoting |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Promotion successful | Review promoted skill |
| 1 | Skill not found | Check domain:skill-name format |
| 2 | Validation failed | Fix SKILL.md issues |
| 3 | Target conflict | Use --force or choose different name |
| 4 | File operation failed | Check permissions |
