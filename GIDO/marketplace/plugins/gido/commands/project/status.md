---
name: gido:project:status
description: 프로젝트 스펙·구현·품질 현황 요약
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

**사용 시점:**
- 작업 세션 시작
- 커밋 전 리뷰
- 상태 미팅
- 프로젝트 건전성 확인
- 스프린트 계획

**사용하지 않을 때:**
- 상세 진행률 추적 (`gido progress` 사용)
- 품질 평가 (`gido quality` 사용)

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

**출력:**
```markdown
## GIDO 프로젝트 상태

### 프로젝트: my-project
버전: 0.1.0
최종 업데이트: 2026-02-09 14:30:00

### 스펙 개요
| 티어 | 스펙 | 요구사항 | 구현됨 | 진행률 |
|------|-------|--------------|-------------|----------|
| MVP | 3 | 28 | 28 | 100% ✅ |
| Core | 2 | 45 | 12 | 27% 🔄 |
| Product | 2 | 22 | 0 | 0% ⏳ |
| **전체** | **7** | **95** | **40** | **42%** |

### 구현 현황
- **완료**: 2개 스펙 (user-auth, database)
- **진행중**: 1개 스펙 (api-core)
- **대기중**: 4개 스펙 (payment, admin-panel, notifications, analytics)

### 품질 메트릭
- **테스트 커버리지**: 79%
- **스펙 준수율**: 100%
- **TRUST+ 5 점수**: 82/100
- **헌법 위반**: 0건

### 최근 활동
- ✅ user-auth: 완료 (2026-02-08)
- 🔄 api-core: 작업 3.2 진행중 (2026-02-09)
- 📝 payment: 스펙 생성 (2026-02-07)

### 건전성: 🟢 양호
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
