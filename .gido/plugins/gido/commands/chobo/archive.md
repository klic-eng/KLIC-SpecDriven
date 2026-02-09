---
name: gido:chobo:archive
description: Use when archiving completed Chobo specs
cli_command: gido chobo archive <spec-name> [options]
category: chobo
arguments:
  - name: spec-name
    description: Name of the spec to archive
    required: true
    type: string
  - name: --force
    description: Archive even if incomplete
    required: false
    type: boolean
  - name: --keep-original
    description: Keep original in place
    required: false
    type: boolean
examples:
  - command: gido chobo archive user-login
    description: Archive completed user-login spec
  - command: gido chobo archive payment --force
    description: Force archive incomplete spec
related:
  - gido:chobo:status
  - gido:chobo:convert
  - gido:chobo:list
workflows:
  - name: "Chobo Completion Workflow"
    steps:
      - Complete PDCA files
      - Write report.md
      - gido:chobo:validate
      - gido:chobo:archive
      - (Optional) gido:chobo:convert
---

# /gido:chobo:archive - Archive Spec

## Overview

Archives completed Chobo specs to the archive directory. Preserves final state with metadata for future reference.

**Core principle**: Completed specs should be archived. Clean workspace, preserved history.

## When to Use

**Use when:**
- PDCA cycle is complete (all 5 files done)
- Report.md is written
- Spec is no longer actively worked on
- Want to clean up workspace

**Don't use when:**
- Still working on PDCA files (complete them first)
- Planning to convert to GIDO (use `/gido:chobo:convert` instead)
- Need to keep spec in active workspace

## CLI Command

```bash
gido chobo archive <spec-name> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `spec-name` | string | Yes | Name of the spec to archive |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--force` | flag | Archive even if incomplete | false |
| `--keep-original` | flag | Keep original in place (copy, not move) | false |
| `--reason` | string | Archive reason | "Completed" |

## Archive Criteria

### Standard Archive (No --force)

All must be true:
- ✅ requirements.md exists and has content
- ✅ design.md exists and has content
- ✅ tasks.md exists and has content
- ✅ acceptance.md exists and has content
- ✅ report.md exists and has content

### Force Archive (--force)

Archives regardless of completion status.
Useful for:
- Cancelled projects
- Deprecated specs
- Workspace cleanup

## Archive Location

```
.gido/specs/chobo/archive/{spec-name}/
├── requirements.md
├── design.md
├── tasks.md
├── acceptance.md
├── report.md
└── metadata.json
```

### metadata.json Structure

```json
{
  "spec_name": "user-login",
  "archived_at": "2026-02-09T17:00:00Z",
  "archived_by": "pm-user",
  "original_location": ".gido/specs/chobo/user-login/",
  "completion_status": "complete",
  "progress": 100,
  "reason": "Completed",
  "pdca_complete": true
}
```

## Usage Examples

### Archive Completed Spec

```bash
gido chobo archive user-login
```

**Output:**
```markdown
✅ Archiving Chobo spec: user-login

### Checking completion status...
  ✅ requirements.md - Complete
  ✅ design.md - Complete
  ✅ tasks.md - Complete
  ✅ acceptance.md - Complete
  ✅ report.md - Complete

### All PDCA phases complete! Proceeding with archive.

### Archive Details:
  📁 Source: .gido/specs/chobo/user-login/
  📁 Target: .gido/specs/chobo/archive/user-login/
  📄 Files: 5

### Archived Files:
  ✅ requirements.md (Plan)
  ✅ design.md (Design)
  ✅ tasks.md (Check)
  ✅ acceptance.md (Act)
  ✅ report.md (Report)
  ✅ metadata.json (Archive metadata)

### Archive Summary:
  - Completion: 100%
  - PDCA Complete: Yes
  - Archived: 2026-02-09 17:00:00
  - Reason: Completed

### Original Location:
  Source files removed from .gido/specs/chobo/user-login/

### Next Steps:
  - Convert to GIDO: gido chobo convert user-login
  - Or leave archived as reference
```

### Force Archive Incomplete Spec

```bash
gido chobo archive incomplete-feature --force
```

**Output:**
```markdown
⚠️ Force archiving Chobo spec: incomplete-feature

### Checking completion status...
  ✅ requirements.md - Complete
  ✅ design.md - Complete
  🔄 tasks.md - In Progress (60%)
  ⬜ acceptance.md - Not Started
  ⬜ report.md - Not Started

### Warning: Spec is incomplete!
  - Progress: 40%
  - Missing: acceptance.md, report.md

### Proceeding with force archive...

### Archive Details:
  📁 Source: .gido/specs/chobo/incomplete-feature/
  📁 Target: .gido/specs/chobo/archive/incomplete-feature/
  📄 Files: 3
  ⚠️ Status: incomplete

### Archived Files:
  ✅ requirements.md (Plan)
  ✅ design.md (Design)
  ✅ tasks.md (Check)
  ⬜ acceptance.md - Missing
  ⬜ report.md - Missing
  ✅ metadata.json

### Archive Summary:
  - Completion: 40%
  - PDCA Complete: No
  - Archived: 2026-02-09 17:05:00
  - Reason: Force archived (incomplete)

### Original Location:
  Source files removed from .gido/specs/chobo/incomplete-feature/

### Note: Spec was incomplete. Consider:
  - Completing PDCA before conversion
  - Using as reference for similar specs
```

### Archive with Reason

```bash
gido chobo archive old-feature --reason "Replaced by new implementation"
```

**Output:**
```markdown
✅ Archiving Chobo spec: old-feature

### Archive Details:
  📁 Target: .gido/specs/chobo/archive/old-feature/
  Reason: "Replaced by new implementation"

### Archived Files:
  ✅ All PDCA files
  ✅ metadata.json

### Archive Summary:
  - Archived: 2026-02-09 17:10:00
  - Reason: Replaced by new implementation
  - Status: Complete (100%)
```

### Archive Keeping Original

```bash
gido chobo archive user-login --keep-original
```

**Output:**
```markdown
✅ Copying Chobo spec to archive: user-login

### Archive Details:
  📁 Source: .gido/specs/chobo/user-login/ (keeping)
  📁 Target: .gido/specs/chobo/archive/user-login/

### Archive Summary:
  - Mode: Copy (keep original)
  - Original: Preserved in .gido/specs/chobo/user-login/
  - Archive: Created in .gido/specs/chobo/archive/user-login/

### Note: Original files kept in place.
Useful for:
  - Creating snapshot before major changes
  - Keeping reference while working on version 2
```

## Archive vs Convert

| Operation | When to Use | Result |
|-----------|-------------|--------|
| `archive` | Spec complete, no dev handoff needed | Moved to archive |
| `convert` | Ready for developer implementation | Converted to GIDO format |

You can do both:
```bash
# Archive Chobo for reference
gido chobo archive user-login --keep-original

# Convert to GIDO for developers
gido chobo convert user-login

# Remove original Chobo if desired
rm -rf .gido/specs/chobo/user-login/
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:chobo:list` | List all specs (including archived) |
| `/gido:chobo:status` | Check spec status before archiving |
| `/gido:chobo:convert` | Convert to GIDO instead of archiving |

## Tips

- **Complete First**: Ensure all PDCA files are done before archiving
- **Write Report**: Always complete report.md before archiving
- **Use --force**: For cancelled or deprecated specs
- **Keep Original**: Use `--keep-original` to create snapshot

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Not complete, use --force" | Add `--force` flag or complete spec |
| "Already archived" | Check archive directory or use different name |
| "Cannot find spec" | Check spec name with `gido chobo list` |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Archived successfully | Spec is in archive |
| 1 | Spec not found | Check spec name |
| 2 | Incomplete (no --force) | Add `--force` or complete spec |
| 3 | Archive error | Check permissions |

## Listing Archived Specs

```bash
# List archived specs
ls -la .gido/specs/chobo/archive/

# View archive metadata
cat .gido/specs/chobo/archive/user-login/metadata.json
```

## Unarchiving

To restore an archived spec:

```bash
# Copy back from archive
cp -r .gido/specs/chobo/archive/user-login/.gido/specs/chobo/user-login/

# Or rename if you want to remove from archive
mv .gido/specs/chobo/archive/user-login .gido/specs/chobo/user-login
```

## Archive Workflow

### Complete Workflow

```bash
# 1. Complete PDCA
gido chobo new feature
# (Work through all PDCA files)

# 2. Validate
gido chobo validate feature

# 3. Write report
# (Complete report.md with results and learnings)

# 4. Archive
gido chobo archive feature

# 5. Optionally convert to GIDO
gido chobo convert feature
```

### Cancelled Project Workflow

```bash
# 1. Project cancelled mid-way
# (Some PDCA files incomplete)

# 2. Force archive with reason
gido chobo archive cancelled-project --force --reason "Project cancelled"

# 3. Archived for reference, no conversion needed
```

## Before Archive Checklist

- [ ] All PDCA files created
- [ ] report.md completed with results
- [ ] Lessons learned documented
- [ ] Next steps defined
- [ ] Validation passed (or use `--force`)

## Archive Metadata

The `metadata.json` file contains:

```json
{
  "spec_name": "user-login",
  "archived_at": "2026-02-09T17:00:00Z",
  "archived_by": "pm-user",
  "original_location": ".gido/specs/chobo/user-login/",
  "completion_status": "complete",
  "progress": 100,
  "reason": "Completed",
  "pdca_complete": true,
  "phases": {
    "plan": true,
    "design": true,
    "check": true,
    "act": true,
    "report": true
  },
  "file_count": 5,
  "total_size_bytes": 12345
}
```

## Archive Statistics

```bash
# List all archived specs
ls .gido/specs/chobo/archive/

# Count archived specs
ls .gido/specs/chobo/archive/ | wc -l

# Find oldest archived spec
ls -lt .gido/specs/chobo/archive/ | tail -1

# Find largest archived spec
du -sh .gido/specs/chobo/archive/* | sort -h
```
