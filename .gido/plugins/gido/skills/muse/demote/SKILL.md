---
name: muse:demote
description: MUSE 스킬 디모션
cli_command: gido muse demote <spec>
category: muse
arguments:
  - name: spec
    description: "Domain:skill-name format (e.g., rust:error-handling)"
    required: true
    type: string
  - name: --dry-run
    description: Preview demotion without moving files
    required: false
    type: boolean
  - name: --force
    description: Demote even if domain copy already exists
    required: false
    type: boolean
examples:
  - command: gido muse demote rust:error-handling
    description: Demote error-handling skill back to rust domain
  - command: gido muse demote authentication:jwt-flow --dry-run
    description: Preview demotion of jwt-flow skill
related:
  - gido:muse:promote
  - gido:muse:suggest
  - gido:muse:domain
workflows:
  - name: "MUSE Skill Demotion Workflow"
    steps:
      - gido:muse:demote
      - Verify domain backup
      - Remove from plugin mirrors
---

# /gido:muse:demote - Demote Skill to MUSE Domain

## Overview

Demote a skill from plugin path back to MUSE domain space. Reverse of promote -- moves the skill from `GIDO/marketplace/plugins/gido/skills/muse/` back to `.gido/muse/domains/{domain}/skills/`, keeping a backup in the domain directory.

**Core principle**: Skills that no longer meet quality standards or need further refinement should return to domain space for improvement.

## When to Use

**Use when:**
- A promoted skill needs further refinement
- Skill confidence has dropped below threshold
- Skill is no longer relevant to the plugin
- Cleaning up plugin path from experimental skills
- Reverting a premature promotion

**Don't use when:**
- Promoting a skill (use `/gido:muse:promote` instead)
- Deleting a skill entirely (manually remove files)
- Moving between domains (demote + re-promote)

## CLI Command

```bash
gido muse demote <spec>
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec` | string | Yes | Domain:skill-name format (e.g., `rust:error-handling`) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--dry-run` | flag | Preview demotion without moving files | false |
| `--force` | flag | Demote even if domain copy exists | false |
| `--keep-plugin` | flag | Keep copy in plugin path (copy instead of move) | false |
| `--no-backup` | flag | Skip backup creation | false |

## Usage Examples

### Demote a Skill

```bash
gido muse demote rust:error-handling
```

**Output:**
```markdown
## MUSE Skill Demotion

### Source (Plugin Path)
  Path: GIDO/marketplace/plugins/gido/skills/muse/error-handling/SKILL.md

### Target (Domain)
  Domain: rust
  Path: .gido/muse/domains/rust/skills/error-handling/SKILL.md

### Backup
  Created: .gido/muse/domains/rust/skills/error-handling/SKILL.md.bak

### Demotion
  Plugin skill removed: GIDO/marketplace/plugins/gido/skills/muse/error-handling/
  Domain skill restored: .gido/muse/domains/rust/skills/error-handling/SKILL.md
  Status: demoted

### Next Steps
  1. Refine skill in domain space
  2. Clean mirrors: bash scripts/check-plugin-drift.sh
  3. Re-promote when ready: gido muse promote rust:error-handling
```

### Dry Run Preview

```bash
gido muse demote authentication:jwt-flow --dry-run
```

**Output:**
```markdown
## MUSE Skill Demotion (DRY RUN)

### Would demote:
  From: GIDO/marketplace/plugins/gido/skills/muse/jwt-flow/SKILL.md
  To:   .gido/muse/domains/authentication/skills/jwt-flow/SKILL.md

### Backup:
  Would create: .gido/muse/domains/authentication/skills/jwt-flow/SKILL.md.bak

### Status: WOULD SUCCEED

### No files were modified (dry run)
```

### Force Demote with Existing Domain Copy

```bash
gido muse demote rust:error-handling --force
```

**Output:**
```markdown
## MUSE Skill Demotion (FORCE)

### Existing domain copy found
  Backup: .gido/muse/domains/rust/skills/error-handling/SKILL.md.bak.2026-03-15

### Overwriting domain copy with plugin version
  Plugin version removed
  Domain version updated
  Status: demoted (forced)
```

## Demotion Flow

```
GIDO/marketplace/plugins/gido/skills/muse/{name}/SKILL.md
    |
    | gido muse demote {domain}:{name}
    |
    v
1. Verify skill exists in plugin path
2. Create backup in domain directory
3. Move SKILL.md to domain path
4. Remove skill directory from plugin path
5. Report demotion status
    |
    v
.gido/muse/domains/{domain}/skills/{name}/SKILL.md
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:muse:promote` | Promote skill to plugin path |
| `/gido:muse:suggest` | Generate new skills from patterns |
| `/gido:muse:domain` | Manage memory domains |
| `/gido:muse:analyze` | Re-analyze patterns for improvement |

## Tips

- **Dry Run First**: Always preview with `--dry-run` before demoting
- **Backup Preserved**: Domain backups are kept by default for safety
- **Mirror Sync**: Run drift check after demotion to clean mirrors
- **Re-promote**: Demoted skills can be promoted again after refinement
- **Force Sparingly**: Only use `--force` when you understand the conflict

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Skill not found in plugin path" | Verify skill name matches plugin directory |
| "Domain directory not found" | Create domain first with `gido muse domain create` |
| "Domain copy already exists" | Use `--force` to overwrite or check for conflicts |
| "Permission denied" | Check write permissions on both paths |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Demotion successful | Review domain copy |
| 1 | Skill not found in plugin | Check skill name |
| 2 | Domain not found | Create domain first |
| 3 | Domain copy conflict | Use --force or resolve manually |
| 4 | File operation failed | Check permissions |
