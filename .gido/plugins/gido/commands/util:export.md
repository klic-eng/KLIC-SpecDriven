---
name: gido:util:export
description: Use when exporting specs to various formats for documentation or sharing
cli_command: gido util export <format> <spec> [options]
category: util
arguments:
  - name: format
    description: Export format (html, json, csv, pdf, markdown)
    required: true
    type: string
  - name: spec
    description: Spec name to export (exports all if omitted)
    required: false
    type: string
  - name: --output
    description: Output file or directory path
    required: false
    type: string
  - name: --include
    description: Sections to include (requirements, design, tasks, acceptance, all)
    required: false
    type: string
  - name: --template
    description: Template name for styling
    required: false
    type: string
examples:
  - command: gido util export html user-auth
    description: Export user-auth spec as HTML
  - command: gido util export json --all --output specs.json
    description: Export all specs as JSON
  - command: gido util export pdf user-auth --template corporate
    description: Export PDF with corporate template
related:
  - gido:spec
  - gido:util:list
  - gido:project:status
workflows:
  - name: "Export Workflow"
    steps:
      - Complete spec
      - gido:util:export
      - Share documentation
      - Archive
---

# /gido:util:export - Spec Export

## Overview

Export specs to various formats for documentation, sharing, or archival purposes.

**Core principle**: Specs should be shareable. Export enables collaboration and documentation.

## When to Use

**Use when:**
- Creating documentation
- Sharing specs with stakeholders
- Archiving completed specs
- Generating reports
- Importing into other tools

**Don't use when:**
- Just viewing spec (use `/gido:spec` instead)
- Editing spec (use `/gido:spec` instead)

## CLI Command

```bash
gido util export <format> <spec> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `format` | string | Yes | Export format: html, json, csv, pdf, markdown |
| `spec` | string | No | Spec name (exports all if omitted) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--output` | string | Output file/directory path | Current directory |
| `--include` | string | Sections: requirements, design, tasks, acceptance, all | all |
| `--template` | string | Template name for styling | default |
| `--tier` | string | Export only specific tier | All tiers |
| `--pretty` | flag | Pretty-print JSON | false |
| `--standalone` | flag | Include all CSS/JS inline (HTML) | false |

## Export Formats

### 1. HTML Export

Generate styled HTML documentation:

```bash
gido util export html user-auth
```

**Output:** `user-auth.html`

**Features:**
- Responsive design
- Table of contents with anchors
- Syntax highlighted code blocks
- Tier badges and status indicators
- Print-friendly

**HTML Structure:**
```html
<!DOCTYPE html>
<html>
<head>
    <title>user-auth - GIDO Spec</title>
    <link rel="stylesheet" href="gido-spec.css">
</head>
<body>
    <nav class="toc">...</nav>
    <main>
        <h1>user-auth</h1>
        <section class="requirements">
            <!-- EARS requirements -->
        </section>
        <section class="design">
            <!-- Architecture design -->
        </section>
    </main>
</body>
</html>
```

### 2. JSON Export

Export as structured JSON:

```bash
gido util export json user-auth --pretty
```

**Output:**
```json
{
  "spec": {
    "id": "user-auth",
    "name": "User Authentication",
    "version": "1.0.0",
    "tier": "mvp",
    "status": "implemented",
    "created": "2026-01-15T10:00:00Z",
    "updated": "2026-02-09T14:30:00Z"
  },
  "requirements": [
    {
      "id": "G-SFR-AUTH-001",
      "tier": "mvp",
      "category": "SFR",
      "priority": "MUST",
      "ears": "WHEN user submits credentials THE SYSTEM SHALL authenticate (MUST)",
      "implemented": true,
      "test_coverage": 100
    }
  ],
  "design": {
    "architecture": "...",
    "components": [...]
  },
  "tasks": [...],
  "acceptance": [...]
}
```

### 3. CSV Export

Export requirements as CSV:

```bash
gido util export csv user-auth --output requirements.csv
```

**Output:**
```csv
ID,Tier,Category,Priority,Requirement,Status,Coverage
G-SFR-AUTH-001,MVP,SFR,MUST,"WHEN user submits credentials THE SYSTEM SHALL authenticate",Implemented,100%
G-SFR-AUTH-002,MVP,SFR,MUST,"WHEN password provided THE SYSTEM SHALL hash with Argon2id",Implemented,100%
```

**Use for:**
- Excel import
- Requirements tracking tools
- Data analysis

### 4. PDF Export

Generate PDF documentation:

```bash
gido util export pdf user-auth --template corporate
```

**Output:** `user-auth.pdf`

**Templates:**
| Template | Description |
|----------|-------------|
| `default` | Clean, minimal design |
| `corporate` | Corporate header/footer |
| `technical` | Code-focused, monospace fonts |
| `presentation` | Large fonts for slides |

### 5. Markdown Export

Export as Markdown:

```bash
gido util export markdown user-auth --output user-auth.md
```

**Output:** Standard Markdown with:
- Headers for structure
- Tables for requirements
- Code blocks for design
- Checklists for tasks

## Usage Examples

### Single Spec Export

```bash
gido util export html user-auth
```

Exports `user-auth` spec as HTML.

### Export All Specs

```bash
gido util export html --all --output docs/
```

Exports all specs as HTML to `docs/` directory.

### Requirements Only

```bash
gido util export json user-auth --include requirements
```

Exports only requirements section.

### Pretty JSON

```bash
gido util export json user-auth --pretty --output user-auth.json
```

Human-readable JSON with indentation.

### Bulk Export

```bash
# Export all MVP specs as HTML
for spec in $(gido util list specs --tier mvp --format json | jq -r '.[].name'); do
    gido util export html "$spec" --output docs/mvp/
done
```

### Custom Output

```bash
gido util export html user-auth --output /shared/docs/spec.html
```

Exports to specific location.

## Export Options

### Section Selection

```bash
gido util export html user-auth --include requirements,acceptance
```

Only exports requirements and acceptance criteria.

**Available sections:**
- `requirements` - EARS requirements
- `design` - Architecture and design
- `tasks` - Implementation tasks
- `acceptance` - Acceptance criteria
- `all` - All sections (default)

### Template Selection

```bash
gido util export pdf user-auth --template corporate
```

Uses corporate template for PDF.

### Tier Filtering

```bash
gido util export html --all --tier mvp
```

Exports only MVP tier requirements from all specs.

## Export Destinations

### Standard Export

```bash
gido util export html user-auth
```

Creates `user-auth.html` in current directory.

### Directory Export

```bash
gido util export html user-auth --output docs/specs/
```

Creates file in specified directory.

### Custom Filename

```bash
gido util export json user-auth --output backup/spec-$(date +%Y%m%d).json
```

Creates timestamped backup.

### Bulk Directory

```bash
gido util export html --all --output exported/
```

Creates one file per spec in directory.

## Export Workflow

```mermaid
graph LR
    A[Complete Spec] --> B["/gido:util:export"]
    B --> C{Format?}
    C -->|HTML| D[Documentation]
    C -->|JSON| E[API/Integration]
    C -->|PDF| F[Sharing/Archival]
    C -->|CSV| G[Analysis/Tracking]
    D --> H[Share with Team]
    E --> I[Import to Tools]
    F --> J[Archive]
    G --> K[Track in JIRA]
```

## Template System

### Custom Templates

Create custom templates in `.gido/templates/export/`:

```
.gido/templates/export/
├── html/
│   ├── default.html
│   ├── corporate.html
│   └── technical.html
├── pdf/
│   ├── default.tex
│   └── corporate.tex
└── markdown/
    └── default.md
```

### Template Variables

Available in templates:
- `{{spec.name}}` - Spec name
- `{{spec.version}}` - Version
- `{{spec.tier}}` - Tier
- `{{spec.status}}` - Status
- `{{requirements}}` - Requirements list
- `{{design}}` - Design section
- `{{tasks}}` - Tasks list
- `{{acceptance}}` - Acceptance criteria

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:spec` | View/edit spec |
| `/gido:util:list` | List all specs |
| `/gido:project:status` | Project status |

## Tips

- **HTML for Documentation**: Best for sharing with non-technical stakeholders
- **JSON for Integration**: Import into other tools or systems
- **PDF for Archival**: Permanent record with specific formatting
- **CSV for Tracking**: Import into JIRA, Trello, or project management tools
- **Markdown for Docs**: Include in existing documentation systems

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Template not found" | Check `.gido/templates/export/` for template files |
| "Output directory not found" | Create directory first or use valid path |
| "Spec not found" | Use `gido util list specs` to find correct spec name |
| "PDF generation failed" | Check LaTeX installation (for PDF export) |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Export successful | Review output |
| 1 | Spec not found | Check spec name |
| 2 | Invalid format | Use html, json, csv, pdf, or markdown |
| 3 | Template error | Check template syntax |
| 4 | Write failed | Check output path permissions |

## Export Use Cases

### Use Case 1: Stakeholder Review

```bash
# Export all specs for review meeting
gido util export html --all --output review-materials/
```

### Use Case 2: Requirements Tracking

```bash
# Export to CSV for JIRA import
gido util export csv --all --output requirements-tracking.csv
```

### Use Case 3: Documentation Site

```bash
# Export all specs as HTML for docs site
gido util export html --all --template docs --output docs/specs/
```

### Use Case 4: Backup

```bash
# Timestamped backup of all specs
gido util export json --all --output backups/specs-$(date +%Y%m%d).json
```

### Use Case 5: Client Delivery

```bash
# Professional PDF delivery
gido util export pdf project-x --template corporate --output deliveries/
```
