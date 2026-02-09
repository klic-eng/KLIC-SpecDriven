---
name: gido:project:status
description: Use when checking project status, specs, and implementation metrics
cli_command: gido project status [options]
category: project
arguments:
  - name: --verbose
    description: Detailed status information
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido project status
    description: Show project status
  - command: gido project status --verbose
    description: Show detailed status
related:
  - gido:progress
  - gido:util:list
workflows:
  - name: "Status Check Workflow"
    steps:
      - gido:project:status
      - Review metrics
      - Plan next steps
---

# /gido:project:status - Project Status

## Overview

Display comprehensive project status including specs, implementation progress, quality metrics, and recent activity.

**Core principle**: One command project status. Know where you stand.

## When to Use

**Use when:**
- Starting work session
- Pre-commit review
- Status meetings
- Project health check
- Sprint planning

**Don't use when:**
- Detailed progress tracking (use `gido progress` instead)
- Quality assessment (use `gido quality` instead)

## CLI Command

```bash
gido project status [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--verbose` | flag | Detailed status information | false |
| `--format` | string | Output: text, json, markdown | text |
| `--tier` | string | Filter by tier | All |

## Status Display

### Basic Status

```bash
gido project status
```

**Output:**
```markdown
## GIDO Project Status

### Project: my-project
Version: 0.1.0
Last Updated: 2026-02-09 14:30:00

### Specs Overview
| Tier | Specs | Requirements | Implemented | Progress |
|------|-------|--------------|-------------|----------|
| MVP | 3 | 28 | 28 | 100% ✅ |
| Core | 2 | 45 | 12 | 27% 🔄 |
| Product | 2 | 22 | 0 | 0% ⏳ |
| **Total** | **7** | **95** | **40** | **42%** |

### Implementation Status
- **Complete**: 2 specs (user-auth, database)
- **In Progress**: 1 spec (api-core)
- **Pending**: 4 specs (payment, admin-panel, notifications, analytics)

### Quality Metrics
- **Test Coverage**: 79%
- **Spec Compliance**: 100%
- **TRUST+ 5 Score**: 82/100
- **Constitution Violations**: 0

### Recent Activity
- ✅ user-auth: Completed (2026-02-08)
- 🔄 api-core: Task 3.2 in progress (2026-02-09)
- 📝 payment: Spec created (2026-02-07)

### Health: 🟢 Good
```

### Verbose Status

```bash
gido project status --verbose
```

Includes detailed breakdowns of:
- All specs with status
- Requirements by category
- Test coverage by spec
- Recent commits
- Blockers and issues

## Status Categories

### Spec Status

| Status | Icon | Description |
|--------|------|-------------|
| Draft | 📝 | Spec written, not approved |
| Review | 👀 | Under review |
| Approved | ✅ | Approved for implementation |
| Implemented | ✅ | Fully implemented and tested |

### Tier Status

| Tier | Icon | Status | Action |
|------|------|--------|--------|
| MVP | ✅ | 100% Complete | Start Core |
| Core | 🔵 | 27% Complete | Continue Core |
| Product | 🟡 | 0% Complete | Finish Core first |
| RFP | 🔴 | Not started | Later |

## Health Indicators

| Health | Criteria |
|--------|----------|
| 🟢 Good | MVP complete, quality > 70, no blockers |
| 🟡 Fair | MVP in progress, quality > 50, minor blockers |
| 🔴 Poor | MVP incomplete, quality < 50, critical blockers |

## Usage Examples

### Quick Status Check

```bash
gido project status
```

Quick health check.

### MVP Status

```bash
gido project status --tier mvp
```

Shows MVP tier only.

### JSON Export

```bash
gido project status --format json
```

For integration with other tools.

### Markdown Report

```bash
gido project status --format markdown --output STATUS.md
```

Generates status document.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:progress` | Detailed progress tracking |
| `/gido:util:list` | List specs and resources |
| `/gido:quality` | Quality assessment |

## Tips

- **Run Daily**: Quick check before starting work
- **Review Trends**: Track progress over time
- **Check Health**: Address 🔴 status immediately
- **Export Reports**: Use for documentation
- **Verbose for Details**: Get full breakdown when needed

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No project found" | Run `gido init` first |
| "Outdated status" | Run `gido analyze sync` |
| "Missing metrics" | Run tests and quality checks |

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Status displayed |
| 1 | Project not initialized |
| 2 | Data read error |
