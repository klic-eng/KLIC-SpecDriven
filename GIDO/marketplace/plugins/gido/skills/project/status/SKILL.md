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
options:
  - name: --verbose
    description: Show detailed status with per-spec breakdown
    type: boolean
    default: false
  - name: --format
    description: Output format (text, json, markdown)
    type: string
    default: text
  - name: --tier
    description: Filter by tier (mvp, core, product, rfp)
    type: string
    default: all
  - name: --output
    description: Write report to file path
    type: string
    default: stdout
examples:
  - command: gido project status
    description: Show project status
  - command: gido project status --verbose
    description: Show detailed status
related:
  - gido:project:progress
  - gido:util:list
workflows:
  - name: "Status Check Workflow"
    steps:
      - gido:project:status
      - Review metrics
      - Plan next steps
---

> 📎 [Project Status (Reference)](references/project-status-reference.md)

## Overview

Display comprehensive project status including specs, implementation progress, quality metrics, and recent activity.

**Core principle**: One command project status. Know where you stand.

## When to Use
- 작업 세션 시작
- 커밋 전 리뷰
- 상태 미팅

## Steps
1. `.gido/specs/` 목록 조회 — 스펙별 상태 수집
2. 각 스펙의 tasks.md 진행률 계산
3. Sponte 실험 상태 확인 (있으면)
4. 출력:
```
## Project Status
| 스펙 | 티어 | 진행률 | 상태 |
|------|------|--------|------|
| user-auth | MVP | 80% | IN_PROGRESS |
| payment | Core | 0% | NOT_STARTED |
```

## Tips

- **Run Daily**: Quick check before starting work
- **Review Trends**: Track progress over time
- **Check Health**: Address Poor status immediately
- **Export Reports**: Use for documentation
- **Verbose for Details**: Get full breakdown when needed

> 📎 [Exit Codes](references/exit-codes.md)


