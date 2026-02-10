---
name: gido:progress
description: Use when viewing project progress, spec implementation status (기도북)
cli_command: gido project status [feature] [options]
category: project
arguments:
  - name: feature
    description: Specific feature for detailed progress
    required: false
    type: string
  - name: --detailed
    description: Show detailed progress with task breakdown
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido progress
    description: Show overall project progress
  - command: gido progress media-gallery --detailed
    description: Show detailed progress for media-gallery
  - command: gido progress --format json
    description: Export progress as JSON
related:
  - gido:project:status
  - gido:util:list
  - gido:spec
workflows:
  - name: "Progress Workflow"
    steps:
      - gido:progress
      - Identify incomplete items
      - Plan next steps
      - Continue implementation
---

# /gido:progress - Project Progress (기도북)

## Overview

View project and feature progress. Track spec implementation status, task completion, and test coverage.

**Core principle**: Visibility drives progress. See what's done and what's next.

**기도북 (Prayer Book)** = Spec dashboard

## When to Use

**Use when:**
- Checking project status
- Reviewing feature progress
- Planning next steps
- Sprint reviews
- Status meetings

**Don't use when:**
- Listing all specs (use `gido util list specs` instead)
- Checking quality (use `gido quality` instead)

## CLI Command

```bash
gido project status [feature] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `feature` | string | No | Specific feature for detailed progress |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--detailed` | flag | Show detailed task breakdown | false |
| `--format` | string | Output: text, json, markdown | text |
| `--tier` | string | Filter by tier (mvp, core, product, rfp) | All |
| `--sort` | string | Sort by: name, status, progress | status |

## Progress Display

### Overall Progress

```bash
gido progress
```

**Output:**
```markdown
## GIDO 기도북 (Prayer Book) - Project Progress

### Feature Overview

| Feature | Tier | Status | Progress | Tasks | Coverage |
|---------|------|--------|----------|-------|----------|
| user-auth | MVP | ✅ Complete | 100% | 5/5 | 87% |
| database | MVP | ✅ Complete | 100% | 3/3 | 92% |
| api-core | MVP | 🔄 In Progress | 80% | 12/15 | 72% |
| media-gallery | MVP | 🔄 In Progress | 67% | 4/6 | 65% |
| payment | Core | 📝 Draft | 0% | 0/8 | - |
| admin-panel | Core | 📝 Draft | 0% | 0/10 | - |
| notifications | Product | ⏳ Planned | 0% | 0/6 | - |
| analytics | Product | ⏳ Planned | 0% | 0/4 | - |

### Summary
- **Total Features**: 8
- **Complete**: 2 (25%)
- **In Progress**: 2 (25%)
- **Pending**: 4 (50%)
- **Overall Progress**: 43%

### Tier Progress
| Tier | Features | Complete | In Progress | Pending |
|------|----------|----------|-------------|--------|
| MVP | 4 | 2 (50%) | 2 (50%) | 0 |
| Core | 2 | 0 | 0 | 2 (100%) |
| Product | 2 | 0 | 0 | 2 (100%) |

### Quality Metrics
- **Average Coverage**: 79%
- **Spec Compliance**: 100%
- **Constitution Violations**: 0
- **TRUST+ 5 Score**: 82/100

### Next Steps
1. Complete api-core (3 tasks remaining)
2. Complete media-gallery (2 tasks remaining)
3. Start payment implementation
```

### Detailed Feature Progress

```bash
gido progress media-gallery --detailed
```

**Output:**
```markdown
## media-gallery - Detailed Progress

### Status: 🔄 In Progress (67%)

### Requirements Status
| ID | Tier | Requirement | Status | Implementation |
|----|------|-------------|--------|----------------|
| G-SFR-MEDIA-001 | MVP | Image upload | ✅ | src/upload.rs:42 |
| G-SFR-MEDIA-002 | MVP | Image resize | ✅ | src/resize.rs:15 |
| G-SFR-MEDIA-003 | MVP | Metadata extraction | 🔄 | src/metadata.rs:8 |
| G-SFR-MEDIA-004 | MVP | Thumbnail generation | ⏳ | - |
| G-DAR-MEDIA-001 | MVP | Storage schema | ✅ | migrations/001.sql |
| G-SER-MEDIA-001 | MVP | File size limits | 🔄 | src/validate.rs:22 |

### Task Breakdown
| Task | Status | RED | GREEN | REFACTOR | Coverage |
|------|--------|-----|-------|----------|----------|
| 1. Upload endpoint | ✅ | ✅ | ✅ | ✅ | 85% |
| 2. Resize service | ✅ | ✅ | ✅ | ✅ | 92% |
| 3. Metadata parser | 🔄 | ✅ | 🔄 | - | 45% |
| 4. Thumbnail generator | ⏳ | ❌ | - | - | 0% |
| 5. Storage backend | ✅ | ✅ | ✅ | ✅ | 88% |
| 6. Validation middleware | 🔄 | ✅ | ✅ | - | 72% |

### TDD Progress
- **RED**: 6/6 tests written ✅
- **GREEN**: 4/6 tests passing (67%)
- **REFACTOR**: 3/6 refactored (50%)

### Blockers
- ⚠️ Task 3: Waiting for image format specification
- ⚠️ Task 4: Blocked by Task 3

### Estimated Completion
- **Tasks Remaining**: 2
- **Estimated Effort**: 4 hours
- **Target Date**: 2026-02-11
```

## Status Indicators

| Status | Icon | Description |
|--------|------|-------------|
| Complete | ✅ | All requirements implemented |
| In Progress | 🔄 | Implementation in progress |
| Draft | 📝 | Spec written, not started |
| Planned | ⏳ | Scheduled, not started |
| Blocked | 🚫 | Blocked by dependencies |

## Progress Calculation

```
Feature Progress = (Implemented Requirements / Total Requirements) × 100
Task Progress = (Completed Tasks / Total Tasks) × 100
Overall Progress = (Sum of Feature Progress / Total Features)
```

## Usage Examples

### Quick Overview

```bash
gido progress
```

Shows all features at a glance.

### MVP Progress Only

```bash
gido progress --tier mvp
```

Shows MVP tier progress.

### Sorted by Status

```bash
gido progress --sort progress
```

Shows features in completion order.

### Export Progress

```bash
gido progress --format json --output progress.json
```

Exports for reporting dashboards.

### Markdown Report

```bash
gido progress --format markdown --output PROGRESS.md
```

Generates documentation.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:project:status` | Project status summary |
| `/gido:util:list` | List specs and resources |
| `/gido:spec` | View/edit spec |

## Tips

- **Review Regularly**: Check progress weekly or bi-weekly
- **Use Detailed Mode**: Get full task breakdown for features
- **Track Blockers**: Identify and resolve dependencies
- **Export Reports**: Use `--format json` for dashboards
- **Sort by Progress**: See what's closest to completion

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No progress data" | Run `gido project init` first |
| "Tasks not showing" | Check tasks.md in spec directory |
| "Coverage not found" | Run tests first |
| "Outdated progress" | Run `gido analyze sync` to update |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Progress displayed | Review output |
| 1 | Feature not found | Check feature name |
| 2 | No progress data | Initialize project first |

## Progress Tracking

### Automatic Updates

Progress updates automatically when:
- Tests pass (GREEN status)
- Requirements implemented
- Specs validated

### Manual Updates

Update task status in `tasks.md`:
```markdown
## Tasks
- [x] Task 1 - Complete
- [ ] Task 2 - In progress
- [ ] Task 3 - Pending
```

### Progress Sources

Progress data comes from:
1. **Spec files** - Requirements and status
2. **tasks.md** - Task completion
3. **Test results** - Coverage data
4. **Mapping data** - Implementation status

## Dashboard Integration

Web dashboard shows real-time progress:
```bash
gido web start
# Visit http://localhost:5555
```

Dashboard includes:
- Progress charts
- Burndown graphs
- Trend analysis
- Blocker alerts
