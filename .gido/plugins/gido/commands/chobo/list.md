---
name: gido:chobo:list
description: Use when listing all Chobo specs with filtering options
cli_command: gido chobo list [options]
category: chobo
arguments: []
options:
  - name: --status
    description: Filter by status (draft|review|approved|done)
    required: false
    type: string
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
  - name: --sort
    description: Sort by (name|date|progress)
    required: false
    type: string
examples:
  - command: gido chobo list
    description: List all Chobo specs
  - command: gido chobo list --status review
    description: List specs in review status
  - command: gido chobo list --sort progress
    description: List specs sorted by progress
related:
  - gido:chobo:status
  - gido:chobo:new
  - gido:chobo:validate
workflows:
  - name: "Chobo Discovery Workflow"
    steps:
      - gido:chobo:list
      - Select spec to work on
      - gido:chobo:status
      - Continue work
---

# /gido:chobo:list - List Chobo Specs

## Overview

Lists all Chobo specs with their status, progress, and metadata. Filter and sort options help you find the spec you need.

**Core principle**: Find specs quickly. See all specs at a glance with filtering and sorting.

## When to Use

**Use when:**
- Finding a spec to work on
- Checking overall project status
- Preparing status reports
- Filtering specs by state

**Don't use when:**
- Checking specific spec details (use `/gido:chobo:status` instead)
- Creating new spec (use `/gido:chobo:new` instead)

## CLI Command

```bash
gido chobo list [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--status` | string | Filter: draft, review, approved, done | All |
| `--format` | string | Output: text, json, markdown | text |
| `--sort` | string | Sort by: name, date, progress | name |

## Usage Examples

### List All Specs

```bash
gido chobo list
```

**Output:**
```markdown
## Chobo Specs (3)

| Name | Status | Progress | Created | Last Modified |
|------|--------|----------|---------|---------------|
| user-login | 🟢 approved | 80% | 2026-02-01 | 2026-02-09 |
| payment-flow | 🟡 review | 60% | 2026-02-05 | 2026-02-08 |
| dashboard | ⚪ draft | 20% | 2026-02-07 | 2026-02-07 |

### Summary
- Total Specs: 3
- Average Progress: 53%
- Complete: 0
- In Progress: 3
```

### Filter by Status

```bash
gido chobo list --status review
```

**Output:**
```markdown
## Chobo Specs in Review (1)

| Name | Status | Progress | Created | Last Modified |
|------|--------|----------|---------|---------------|
| payment-flow | 🟡 review | 60% | 2026-02-05 | 2026-02-08 |

### Summary
- Total in Review: 1
- Average Progress: 60%
```

### Sort by Progress

```bash
gido chobo list --sort progress
```

**Output:**
```markdown
## Chobo Specs (Sorted by Progress)

| Name | Status | Progress | Created | Last Modified |
|------|--------|----------|---------|---------------|
| dashboard | ⚪ draft | 20% | 2026-02-07 | 2026-02-07 |
| payment-flow | 🟡 review | 60% | 2026-02-05 | 2026-02-08 |
| user-login | 🟢 approved | 80% | 2026-02-01 | 2026-02-09 |
```

### JSON Format

```bash
gido chobo list --format json
```

**Output:**
```json
{
  "total": 3,
  "average_progress": 53,
  "specs": [
    {
      "name": "user-login",
      "status": "approved",
      "progress": 80,
      "created_at": "2026-02-01T10:00:00Z",
      "last_modified": "2026-02-09T14:30:00Z",
      "phases_complete": 4
    },
    {
      "name": "payment-flow",
      "status": "review",
      "progress": 60,
      "created_at": "2026-02-05T11:00:00Z",
      "last_modified": "2026-02-08T16:20:00Z",
      "phases_complete": 3
    },
    {
      "name": "dashboard",
      "status": "draft",
      "progress": 20,
      "created_at": "2026-02-07T09:00:00Z",
      "last_modified": "2026-02-07T15:45:00Z",
      "phases_complete": 1
    }
  ]
}
```

### Markdown Format

```bash
gido chobo list --format markdown
```

**Output:**
```markdown
# Chobo Specs Report

Generated: 2026-02-09 16:30:00

## Overview

- **Total Specs:** 3
- **Average Progress:** 53%
- **Complete Specs:** 0
- **In Progress:** 3

## Spec List

### user-login
- **Status:** 🟢 approved
- **Progress:** 80%
- **Created:** 2026-02-01
- **Last Modified:** 2026-02-09

### payment-flow
- **Status:** 🟡 review
- **Progress:** 60%
- **Created:** 2026-02-05
- **Last Modified:** 2026-02-08

### dashboard
- **Status:** ⚪ draft
- **Progress:** 20%
- **Created:** 2026-02-07
- **Last Modified:** 2026-02-07
```

## Status Categories

| Status | Icon | Description | Typical Progress |
|--------|------|-------------|------------------|
| draft | ⚪ | Initial phase, planning | 0-40% |
| review | 🟡 | Under review, ready for feedback | 40-80% |
| approved | 🟢 | Approved for implementation | 80-99% |
| done | ✅ | Complete and archived | 100% |

## Progress Calculation

Progress is based on PDCA phase completion:

```
Progress = (Phases Complete / 5) × 100

Phase Values:
- requirements.md (Plan): 20%
- design.md (Design): 20%
- tasks.md (Check): 20%
- acceptance.md (Act): 20%
- report.md (Report): 20%
```

## Sorting Options

### Sort by Name (default)

```bash
gido chobo list --sort name
```

Alphabetical order A-Z.

### Sort by Date

```bash
gido chobo list --sort date
```

Most recently modified first.

### Sort by Progress

```bash
gido chobo list --sort progress
```

Highest progress first (descending).

## Filtering Examples

### Filter Multiple Status

```bash
# List specs that are draft OR review
gido chobo list --status draft
gido chobo list --status review
```

### Combined Filters

```bash
# Sort review specs by progress
gido chobo list --status review --sort progress
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:chobo:status` | Check specific spec status |
| `/gido:chobo:new` | Create new spec |
| `/gido:chobo:validate` | Validate spec completeness |

## Tips

- **Use Filters**: Focus on specs needing attention
- **Sort by Progress**: See what's closest to completion
- **Export for Reports**: Use `--format markdown` for documentation
- **JSON for Scripts**: Use `--format json` for automation

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No specs found" | Create first spec with `gido chobo new` |
| "Invalid status" | Use: draft, review, approved, done |
| "Sort not working" | Check sort option: name, date, progress |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Specs listed | Review output |
| 1 | No specs found | Create new spec |
| 2 | Invalid filter/sort | Use valid options |

## Integration Examples

### Status Dashboard

```bash
# Generate weekly status report
cat <<EOF > weekly-status.md
# Weekly Status Report

## Chobo Specs

$(gido chobo list --format markdown)

## Detailed Status

$(for spec in $(gido chobo list --format json | jq -r '.[].name'); do
  echo "### $spec"
  gido chobo status $spec
  echo ""
done)
EOF
```

### CI/CD Integration

```bash
# Check if all specs are approved before deployment
NOT_APPROVED=$(gido chobo list --format json | jq '[.[] | select(.status != "approved" and .status != "done")] | length')
if [ "$NOT_APPROVED" -gt 0 ]; then
  echo "Error: $NOT_APPROVED specs not approved"
  exit 1
fi
```

### Find Specs Needing Attention

```bash
# List specs with progress < 50%
gido chobo list --format json | jq -r '.[] | select(.progress < 50) | .name'
```

## Quick Stats

```bash
# Get quick stats
gido chobo list --format json | jq '{
  total: .total,
  complete: [.specs[] | select(.progress == 100)] | length,
  in_progress: [.specs[] | select(.progress > 0 and .progress < 100)] | length,
  not_started: [.specs[] | select(.progress == 0)] | length,
  avg_progress: .average_progress
}'
```

**Output:**
```json
{
  "total": 3,
  "complete": 0,
  "in_progress": 3,
  "not_started": 0,
  "avg_progress": 53
}
```
