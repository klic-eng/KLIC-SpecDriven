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

> 📎 [Exit Codes](references/exit-codes.md)
