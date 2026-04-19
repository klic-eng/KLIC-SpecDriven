---
name: gido:util:list
description: 스펙·매핑·템플릿 목록 조회
cli_command: gido util list <target> [options]
category: util
arguments:
  - name: target
    description: List target (specs, tools, domains, tiers, categories)
    required: true
    type: string
  - name: --status
    description: Filter by status (draft, review, approved, implemented)
    required: false
    type: string
  - name: --tier
    description: Filter by tier (mvp, core, product, rfp)
    required: false
    type: string
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
  - name: --sort
    description: Sort order (name, date, status, tier)
    required: false
    type: string
examples:
  - command: gido util list specs
    description: List all specs
  - command: gido util list specs --status implemented
    description: List implemented specs only
  - command: gido util list tools
    description: List available tools
related:
  - gido:util:search
  - gido:spec
  - gido:project:status
workflows:
  - name: "List Workflow"
    steps:
      - gido:util:list
      - Select item
      - View details or edit
---

# /gido:util:list - Resource Listing

## Overview

List specs, tools, domains, and other project resources with filtering and sorting options.

**Core principle**: Know what you have. Visibility enables planning.

## When to Use

**Use when:**
- Browsing all specs
- Finding specs by status
- Checking available tools
- Listing domains or categories
- Project inventory

**Don't use when:**
- Finding specific requirement (use `/gido:util:search` instead)
- Viewing spec details (use `/gido:spec` instead)
- Quick status check (use `/gido:project:status` instead)

## CLI Command

```bash
gido util list <target> [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `target` | string | Yes | What to list: specs, tools, domains, tiers, categories |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--status` | string | Filter by status | All |
| `--tier` | string | Filter by tier | All |
| `--format` | string | Output: text, json, markdown | text |
| `--sort` | string | Sort by: name, date, status, tier | name |
| `--reverse` | flag | Reverse sort order | false |
| `--verbose` | flag | Detailed information | false |

## List Targets

### 1. Specs (`specs`)

List all specifications:

```bash
gido util list specs
```

**출력:**
```markdown
## 스펙 (12개 전체)

| 이름 | 티어 | 상태 | 요구사항 | 진행률 |
|------|------|--------|--------------|----------|
| user-auth | MVP | ✅ 구현됨 | 8/8 | 100% |
| database | MVP | ✅ 구현됨 | 5/5 | 100% |
| api-core | MVP | 🔄 검토중 | 12/15 | 80% |
| payment | Core | 📝 초안 | 0/8 | 0% |
| admin-panel | Core | 📝 초안 | 0/10 | 0% |
| notifications | Product | 📋 계획됨 | 0/6 | 0% |
| analytics | Product | 📋 계획됨 | 0/4 | 0% |

### 요약
- **전체**: 12개 스펙
- **구현됨**: 2개 (17%)
- **진행중**: 1개 (8%)
- **대기중**: 9개 (75%)
```

### 2. Tools (`tools`)

List available GIDO tools:

```bash
gido util list tools
```

**Output:**
```markdown
## Available Tools

| Tool | Category | Description | Status |
|------|----------|-------------|--------|
| tree-sitter | Analyzer | Multi-language AST parsing | ✅ Installed |
| syn | Analyzer | Rust native parsing | ✅ Installed |
| goblin | Analyzer | Binary analysis | ✅ Installed |
| cargo | Build | Rust build tool | ✅ Available |
| pytest | Test | Python testing | ✅ Available |
| playwright | Test | E2E testing | ✅ Available |
| prettier | Format | Code formatting | ✅ Available |
```

### 3. Domains (`domains`)

List all project domains:

```bash
gido util list domains
```

**Output:**
```markdown
## Domains

| Domain | Specs | Requirements | Status |
|--------|-------|--------------|--------|
| authentication | 2 | 15 | ✅ Complete |
| database | 1 | 8 | ✅ Complete |
| api | 3 | 35 | 🔄 In Progress |
| payment | 1 | 12 | 📝 Draft |
| notification | 1 | 6 | 📋 Planned |
```

### 4. Tiers (`tiers`)

List requirements by tier:

```bash
gido util list tiers
```

**Output:**
```markdown
## Requirements by Tier

| Tier | Icon | Count | Implemented | Progress |
|------|------|-------|-------------|----------|
| MVP | ✅ | 28 | 28 | 100% |
| Core | 🔵 | 45 | 12 | 27% |
| Product | 🟡 | 22 | 0 | 0% |
| RFP | 🔴 | 8 | 0 | 0% |

### Total: 103 requirements
```

### 5. Categories (`categories`)

List by requirement categories:

```bash
gido util list categories
```

**Output:**
```markdown
## Requirements by Category

| Category | Description | Count | Implemented |
|----------|-------------|-------|-------------|
| G-SFR | Functional Requirements | 52 | 28 |
| G-ECR | System/Deployment | 8 | 3 |
| G-DAR | Data Requirements | 18 | 10 |
| G-SIR | Interface Requirements | 12 | 5 |
| G-PER | Performance Requirements | 10 | 2 |
| G-SER | Security Requirements | 15 | 8 |
| G-QUR | Quality Requirements | 6 | 1 |
| G-STR | Standards Requirements | 4 | 2 |
| G-COR | Constraints | 5 | 3 |
| G-TER | Test Requirements | 8 | 4 |
| G-PMR | Project Management | 3 | 1 |
| G-PSR | Support Requirements | 2 | 0 |
```

## Filtering

### Status Filter

```bash
gido util list specs --status implemented
```

| Status | Icon | Description |
|--------|------|-------------|
| `draft` | 📝 | Being written |
| `review` | 👀 | Under review |
| `approved` | ✅ | Approved for implementation |
| `implemented` | ✅ | Fully implemented |

### Tier Filter

```bash
gido util list specs --tier mvp
```

Lists only MVP specs.

### Combined Filters

```bash
gido util list specs --tier core --status review
```

Lists core specs currently in review.

## Sorting

```bash
# Sort by status
gido util list specs --sort status

# Sort by tier
gido util list specs --sort tier

# Reverse order
gido util list specs --sort date --reverse
```

## Output Formats

### JSON Format

```bash
gido util list specs --format json
```

**Output:**
```json
{
  "target": "specs",
  "total": 12,
  "items": [
    {
      "name": "user-auth",
      "tier": "mvp",
      "status": "implemented",
      "requirements": 8,
      "implemented": 8,
      "progress": 100
    }
  ]
}
```

### Markdown Format

```bash
gido util list specs --format markdown --output SPECS.md
```

Generates documentation table.

## Usage Examples

### Quick Overview

```bash
gido util list specs
```

See all specs at a glance.

### Find Next Tasks

```bash
gido util list specs --status draft --tier mvp
```

Shows MVP specs that need to be started.

### Progress Report

```bash
gido util list tiers --sort tier
```

Shows completion status by tier.

### Inventory

```bash
gido util list tools --verbose
```

Shows all available tools with details.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:util:search` | Search specific items |
| `/gido:spec` | View/edit spec |
| `/gido:project:status` | Project status summary |
| `/gido:progress` | Progress dashboard |

## Workflow Context

```mermaid
graph LR
    A["/gido:util:list"] --> B{Find Item}
    B --> C["View Details"]
    B --> D["Edit"]
    B --> E["Implement"]
    C --> F["/gido:spec"]
    D --> F
    E --> G["/gido:code:create"]
```

## Tips

- **Status First**: Use `--status` to focus on relevant items
- **Sort Smart**: Sort by status to see what needs attention
- **Save Lists**: Use `--format markdown --output` for documentation
- **Combine Filters**: `--tier mvp --status draft` for precision
- **Verbose Mode**: Use `--verbose` for more details

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Unknown target" | Use: specs, tools, domains, tiers, categories |
| "Invalid status" | Use: draft, review, approved, implemented |
| "Invalid tier" | Use: mvp, core, product, rfp |
| "Empty list" | No items match filters, try broader criteria |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | List generated | Review results |
| 1 | Invalid target | Check target name |
| 2 | Filter error | Check status/tier values |
| 3 | Read error | Check file permissions |

## List Templates

### Spec Inventory Template

```bash
gido util list specs --format markdown --output SPEC_INVENTORY.md
```

Creates spec inventory document.

### Progress Report Template

```bash
gido util list tiers --sort tier --format json > progress.json
```

JSON data for reporting dashboards.

### Work Queue Template

```bash
gido util list specs --status draft --tier mvp --sort name
```

Shows work to be started.
