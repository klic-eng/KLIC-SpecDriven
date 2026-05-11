---
name: gido:analyze:diff
description: 스펙 변경사항 Git diff 비교
cli_command: gido analyze diff <spec>
category: analyze
arguments:
  - name: spec
    description: Spec name to compare
    required: true
    type: string
  - name: --commit
    description: Compare against specific commit (default: HEAD~1)
    required: false
    type: string
  - name: --format
    description: Output format (text, json, html)
    required: false
    type: string
  - name: --stat
    description: Summary statistics only
    required: false
    type: boolean
examples:
  - command: gido analyze diff user-auth
    description: Compare user-auth spec with previous commit
  - command: gido analyze diff user-auth --commit HEAD~3
    description: Compare against 3 commits ago
  - command: gido analyze diff user-auth --format html
    description: Generate HTML diff report
related:
  - gido:analyze:gap
  - gido:analyze:sync
  - gido:util:export
workflows:
  - name: "Spec Diff Workflow"
    steps:
      - Make spec changes
      - gido:analyze:diff
      - Review evolution
      - Commit or adjust
---

# 스펙 변경사항 Git diff 비교

## Overview

Compare spec changes across Git history. Tracks requirement additions, modifications, and deletions over time.

**Core principle**: History matters. Understand how specs evolved.

## When to Use
- Reviewing spec changes before commit
- Understanding spec evolution
- Tracking requirement history

> 📎 [Analyze Diff (Reference)](references/analyze-diff-reference.md)

## 출력 형식

```
## Spec Diff: <spec> (<commit range>)

### 요약
- 추가된 요구사항: N개
- 수정된 요구사항: N개
- 삭제된 요구사항: N개
- 영향 받는 구현 파일: N개

### 변경 상세
#### 추가 (+)
- [G-SFR-XXX-001] <새 요구사항>

#### 수정 (~)
- [G-SFR-YYY-001] <이전> → <이후>

#### 삭제 (-)
- [G-SFR-ZZZ-001] <삭제된 요구사항> ⚠️ 구현 코드 orphan 가능

### 권장 후속 조치
- 추가 요구사항 구현: `/gido:code:create <spec>`
- 삭제 요구사항 코드 정리: `/gido:code:fix`
```

## Tips

- **Review Before Commit**: Check diff before committing spec changes
- **Use HTML for Reviews**: Best for sharing with team
- **Track Evolution**: Compare with tags for release history
- **Statistics First**: Use `--stat` for quick overview
- **Understand Context**: Know why requirements changed

> 📎 [Troubleshooting](references/troubleshooting.md)



> 📎 [Exit Codes](references/exit-codes.md)
