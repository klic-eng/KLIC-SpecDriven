---
name: gido:hooks:remove
description: Use when removing registered hooks
cli_command: gido hooks remove <id>
category: hooks
arguments:
  - name: id
    description: Hook identifier
    required: true
    type: string
options:
  - name: --force
    description: Remove without confirmation
    required: false
    type: boolean
  - name: --backup
    description: Create backup before removal
    required: false
    type: boolean
examples:
  - command: gido hooks remove fmt-rust-01
    description: Remove hook with confirmation
  - command: gido hooks remove fmt-rust-01 --force
    description: Remove hook without confirmation
related:
  - gido:hooks:list
  - gido:hooks:register
  - gido:hooks:run
workflows:
  - name: "Hook Removal Workflow"
    steps:
      - gido hooks list
      - Identify hook to remove
      - gido hooks run (final test)
      - gido hooks remove
---

# /gido:hooks:remove - Remove Hooks

## Overview

Remove registered event hooks from the system. Deletes hook configuration and stops execution.

**Core principle**: Clean removal. Remove hooks that are no longer needed or don't work correctly.

## When to Use

**Use when:**
- Removing unused hooks
- Replacing broken hooks
- Cleaning up test hooks
- Reconfiguring automation

**Don't use when:**
- Temporarily disabling hooks (disable instead of removing)
- Listing hooks (use `/gido:hooks:list` instead)
- Testing hooks (use `/gido:hooks:run` instead)

## CLI Command

```bash
gido hooks remove <id> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `id` | string | Yes | Hook identifier |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--force` | flag | Remove without confirmation | false |
| `--backup` | flag | Create backup before removal | true |
| `--purge` | flag | Also remove backup files | false |

## Usage Examples

### Remove Hook (With Confirmation)

```bash
gido hooks remove fmt-rust-01
```

**Output:**
```markdown
⚠️  Removing hook: fmt-rust-01

### Hook Details
  ID: fmt-rust-01
  Name: Format Rust Code
  Event: PostToolUse
  Created: 2026-02-09 10:00:00Z
  Times Triggered: 42
  Last Triggered: 2026-02-09 16:45

### Statistics
  Total Executions: 42
  Success Rate: 100%
  Avg Duration: 0.3s

### Action
  File: .gido/muse/hooks/fmt-rust-01.json
  Backup: .gido/muse/hooks/fmt-rust-01.json.backup

### Confirm removal? [y/N]: y

✅ Hook removed successfully

### Removed:
  ID: fmt-rust-01
  File: .gido/muse/hooks/fmt-rust-01.json
  Backup: .gido/muse/hooks/fmt-rust-01.json.backup

### To restore:
  mv .gido/muse/hooks/fmt-rust-01.json.backup \
     .gido/muse/hooks/fmt-rust-01.json
```

### Force Remove (No Confirmation)

```bash
gido hooks remove fmt-rust-01 --force
```

**Output:**
```markdown
✅ Force removing hook: fmt-rust-01

### Hook Details
  ID: fmt-rust-01
  Name: Format Rust Code
  Event: PostToolUse

### Creating backup
  → .gido/muse/hooks/fmt-rust-01.json.backup

### Removing hook
  ✅ Deleted: .gido/muse/hooks/fmt-rust-01.json
  ✅ Unregistered from system

### Removal complete
  Hook will no longer trigger
  Backup saved for recovery
```

### Remove Without Backup

```bash
gido hooks remove fmt-rust-01 --no-backup
```

**Output:**
```markdown
⚠️  Removing hook without backup: fmt-rust-01

### Warning: No backup will be created
  This action cannot be undone

### Hook Details
  ID: fmt-rust-01
  Name: Format Rust Code

### Removing hook
  ✅ Deleted: .gido/muse/hooks/fmt-rust-01.json
  ✅ Unregistered from system

### Removal complete
  No backup created
  File permanently deleted
```

### Remove and Purge Backup

```bash
gido hooks remove fmt-rust-01 --purge
```

**Output:**
```markdown
✅ Removing hook and purging backups: fmt-rust-01

### Finding all files
  Hook: .gido/muse/hooks/fmt-rust-01.json
  Backup: .gido/muse/hooks/fmt-rust-01.json.backup

### Removing files
  ✅ Deleted: .gido/muse/hooks/fmt-rust-01.json
  ✅ Deleted: .gido/muse/hooks/fmt-rust-01.json.backup

### Purge complete
  All traces of hook removed
  No recovery possible
```

### Remove Multiple Hooks

```bash
gido hooks remove fmt-rust-01 ts-check validate-spec --force
```

**Output:**
```markdown
✅ Removing multiple hooks...

### Processing: fmt-rust-01
  ✅ Removed: .gido/muse/hooks/fmt-rust-01.json
  ✅ Backup created

### Processing: ts-check
  ✅ Removed: .gido/muse/hooks/ts-check.json
  ✅ Backup created

### Processing: validate-spec
  ✅ Removed: .gido/muse/hooks/validate-spec.json
  ✅ Backup created

### Summary
  Removed: 3 hooks
  Failed: 0
  Backups: .gido/muse/hooks/*.backup
```

## Removal Safety

### Confirmation Prompt

Default behavior requires confirmation:

```
Confirm removal? [y/N]:
```

Options:
- `y` - Yes, remove the hook
- `N` - No, cancel removal (default)
- `Ctrl+C` - Cancel operation

### Backup Behavior

By default, backups are created:

```
.gido/muse/hooks/
├── fmt-rust-01.json         # Removed
├── fmt-rust-01.json.backup  # Backup kept
├── ts-check.json            # Active
└── validate-spec.json       # Active
```

Disable backup with `--no-backup`.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:hooks:list` | List registered hooks |
| `/gido:hooks:register` | Register new hook |
| `/gido:hooks:run` | Test hook execution |

## Tips

- **List First**: Use `gido hooks list` to see hook IDs
- **Test Removal**: Try disabling hook before removing
- **Keep Backups**: Default backups allow recovery
- **Force Carefully**: Use `--force` only when certain

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Hook not found" | Check hook ID with `gido hooks list` |
| "Permission denied" | Check file permissions |
| "Backup failed" | Check disk space |
| "Hook in use" | Hook may be running, wait and retry |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Hook removed | Confirm with `gido hooks list` |
| 1 | Hook not found | Check ID |
| 2 | Removal cancelled | User declined confirmation |
| 3 | Permission denied | Check permissions |
| 4 | Backup failed | Check disk space |

## Restoration

### Restore from Backup

```bash
# Restore single hook
mv .gido/muse/hooks/fmt-rust-01.json.backup \
   .gido/muse/hooks/fmt-rust-01.json

# Verify restoration
gido hooks list
```

### List Backups

```bash
# Find all hook backups
ls -la .gido/muse/hooks/*.backup

# Count backups
ls .gido/muse/hooks/*.backup | wc -l
```

### Clean Old Backups

```bash
# Remove backups older than 7 days
find .gido/muse/hooks/ -name "*.backup" -mtime +7 -delete

# Remove all backups
rm .gido/muse/hooks/*.backup
```

## Hook Removal Workflow

### Before Removal

```bash
# 1. List hooks to identify target
gido hooks list

# 2. Review hook details
gido hooks list --verbose

# 3. Test hook (final verification)
gido hooks run <id> --dry-run

# 4. If sure, remove hook
gido hooks remove <id>
```

### After Removal

```bash
# 1. Verify removal
gido hooks list

# 2. Check for backups
ls .gido/muse/hooks/*.backup

# 3. Test system still works
# (Perform normal operations)

# 4. If issues, restore from backup
```

## Bulk Removal

### Remove All Hooks for Event

```bash
# Remove all PostToolUse hooks
gido hooks list --event PostToolUse --format json | \
  jq -r '.hooks[].id' | \
  xargs -I {} gido hooks remove {} --force
```

### Remove Disabled Hooks

```bash
# Find and remove disabled hooks
gido hooks list --format json | \
  jq -r '.hooks[] | select(.enabled == false) | .id' | \
  xargs -I {} gido hooks remove {} --force
```

### Remove Failed Hooks

```bash
# Remove hooks with high failure rates
gido hooks list --format json | \
  jq -r '.hooks[] | select(.stats.success_rate < 50) | .id' | \
  xargs -I {} gido hooks remove {} --backup
```

## Safety Checklist

Before removing a hook:

- [ ] Confirmed hook ID is correct
- [ ] Reviewed hook details
- [ ] Checked backup will be created
- [ ] Verified hook is not critical
- [ ] Tested that system works without it
- [ ] Know how to restore if needed

## Removal vs Disable

| Operation | Effect | Recovery |
|-----------|--------|----------|
| Remove | Deletes hook configuration | Restore from backup |
| Disable | Keeps hook, prevents execution | Re-enable with flag |

Disable is safer for temporary changes:
```bash
# Edit hook JSON
{
  "enabled": false  # Set to false
}
```

## Common Removal Scenarios

### Replacing Hook

```bash
# 1. Remove old hook
gido hooks remove fmt-rust-old

# 2. Register new hook
gido hooks register --file fmt-rust-new.json

# 3. Test new hook
gido hooks run fmt-rust-new
```

### Cleaning Up Test Hooks

```bash
# List hooks to find test hooks
gido hooks list | grep test

# Remove all test hooks
gido hooks remove test-hook-01 test-hook-02 --force
```

### Removing Broken Hooks

```bash
# Test hook first
gido hooks run broken-hook

# If failed, remove
gido hooks remove broken-hook --backup

# Fix and re-register
# (edit JSON file)
gido hooks register --file fixed-hook.json
```
