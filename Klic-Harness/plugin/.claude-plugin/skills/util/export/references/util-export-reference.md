## Export Formats

### 1. HTML Export

Generate styled HTML documentation:

```bash
gido util export html user-auth
```

**출력:** `user-auth.html`

**특징:**
- 반응형 디자인
- 앵커가 포함된 목차
- 구문 강조 코드 블록
- 티어 뱃지 및 상태 표시기
- 인쇄 친화적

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

**용도:**
- Excel 가져오기
- 요구사항 추적 도구
- 데이터 분석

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

> 📎 [Exit Codes](references/exit-codes.md)
