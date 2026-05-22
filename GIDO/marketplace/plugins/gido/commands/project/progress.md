---
name: gido:project:progress
description: 진행률 (기도북)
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
  - command: gido project status
    description: Show overall project progress
  - command: gido project status media-gallery --detailed
    description: Show detailed progress for media-gallery
  - command: gido project status --format json
    description: Export progress as JSON
related:
  - gido:project:status
  - gido:util:list
  - gido:spec
workflows:
  - name: "Progress Workflow"
    steps:
      - gido:project:progress
      - Identify incomplete items
      - Plan next steps
      - Continue implementation
---

# 진행률 (기도북)

## Overview

View project and feature progress. Track spec implementation status, task completion, and test coverage.

**Core principle**: Visibility drives progress. See what's done and what's next.

**기도북 (Prayer Book)** = Spec dashboard

## When to Use
- 프로젝트 상태 확인
- 기능 진행률 검토
- 다음 단계 계획

## Steps

1. tasks.md 로드 — 완료(✅)/미완료 태스크 집계
2. 진행률 계산: `완료 수 / 전체 수 × 100%`
3. 출력:
   ```
   ## 진행률: <spec>
   - 완료: N / 전체: N (N%)
   - 미완료 태스크: <목록>
   - 예상 완료: <다음 미완료 태스크>
   ```

## Tips

- **Review Regularly**: Check progress weekly or bi-weekly
- **Use Detailed Mode**: Get full task breakdown for features
- **Track Blockers**: Identify and resolve dependencies
- **Export Reports**: Use `--format json` for dashboards
- **Sort by Progress**: See what's closest to completion

> 📎 [Troubleshooting](references/troubleshooting.md)

> 📎 [Project Progress (Reference)](references/project-progress-reference.md)



> 📎 [Exit Codes](references/exit-codes.md)
