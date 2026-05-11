---
name: gido:analyze:sync
description: 스펙과 코드 간 동기화 상태 확인
cli_command: gido analyze sync [spec]
category: analyze
arguments:
  - name: spec
    description: Spec name to check (checks all if omitted)
    required: false
    type: string
  - name: --verbose
    description: Detailed output with file listings
    required: false
    type: boolean
  - name: --fix
    description: Auto-fix sync issues where possible
    required: false
    type: boolean
  - name: --output
    description: Save sync status to file
    required: false
    type: string
examples:
  - command: gido analyze sync
    description: Check sync status for all specs
  - command: gido analyze sync user-auth --verbose
    description: Detailed sync status for user-auth
  - command: gido analyze sync user-auth --fix
    description: Auto-fix sync issues
related:
  - gido:analyze:gap
  - gido:analyze:mapping
  - gido:code:create
  - gido:harness:verify
workflows:
  - name: "Sync Check Workflow"
    steps:
      - gido:analyze:sync
      - (issues) → gido:code:create or gido:spec edit
      - gido:harness:verify
---

# 스펙과 코드 간 동기화 상태 확인

## Overview

Check synchronization status between specs and implementation code. Identifies where specs and code have diverged.

**Core principle**: Specs and code should stay in sync. Divergence creates technical debt.

## When to Use
- After feature implementation
- Before code review
- Sprint health checks

> 📎 [Analyze Sync (Reference)](references/analyze-sync-reference.md)

## 출력 형식

```
## Sync Status: <spec | 전체>

| 스펙 | 상태 | 동기화율 | 이슈 |
|------|------|---------|------|
| <spec> | IN_SYNC | 100% | - |
| <spec> | AHEAD | 85% | 코드에 스펙 없는 기능 N개 |
| <spec> | BEHIND | 70% | 스펙 요구사항 N개 미구현 |
| <spec> | DIVERGED | 60% | 양쪽 불일치 |

### BEHIND 스펙 (구현 필요)
- [spec] [G-SFR-XXX-001] <요구사항> — `/gido:code:create <spec> --task ...`

### AHEAD 스펙 (K-SPEC-001 위반 — 정리 필요)
- [spec] <파일:라인> 미등록 기능 — 스펙 추가 또는 코드 제거
```

## Tips

- **Check Regularly**: Run sync check weekly or after PRs
- **Fix AHEAD First**: Easier to update spec than remove code
- **Use --fix**: Auto-fix handles simple cases
- **Document Decisions**: For diverged items, document why
- **Track Trends**: Monitor sync health over time

> 📎 [Troubleshooting](references/troubleshooting.md)


## Best Practices
- After each PR merge
- Weekly team review
- Before releases


> 📎 [Exit Codes](references/exit-codes.md)
