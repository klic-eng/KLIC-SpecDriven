---
name: gido:spec:sync
description: 출하 후 스펙/문서 동기화 — 코드 변경을 스펙에 반영하고 문서 업데이트
cli_command: gido spec sync [options]
claude_only: true
category: spec
arguments:
  - name: --spec
    description: Target spec to sync (default: all changed)
    required: false
    type: string
  - name: --docs
    description: Also sync project docs (README, ARCHITECTURE, etc.)
    required: false
    type: boolean
  - name: --changelog-polish
    description: Polish CHANGELOG voice
    required: false
    type: boolean
  - name: --todos
    description: Sync TODOS.md
    required: false
    type: boolean
  - name: --auto
    description: Auto-apply safe changes, ask only for risky ones
    required: false
    type: boolean
examples:
  - command: gido spec sync
    description: Sync all changed specs
  - command: gido spec sync --docs --changelog-polish --todos --auto
    description: Full post-ship sync
related:
  - gido:code:ship
  - gido:analyze:gap
  - gido:analyze:sync
---

# 출하 후 스펙/문서 동기화 — 코드 변경을 스펙에 반영하고 문서 업데이트

출하 후 스펙 + 문서 동기화. gstack `/document-release` + GIDO 스펙 중심.

**MANUAL TRIGGER ONLY**: `/gido:spec:sync` 직접 입력 시만 실행.
**자동 실행**: `gido:code:ship` Step 8.5에서 자동 호출.

## Quick Start

```bash
gido spec sync                                    # 기본 동기화
gido spec sync --docs --auto                      # 문서 포함 자동
gido spec sync --spec user-auth --dry-run         # 특정 스펙 미리보기
gido spec sync --docs --changelog-polish --todos  # 풀 동기화
```

## Pipeline

```
Step 0: Pre-flight (base branch, diff)
Step 1: 스펙-코드 동기화 (GIDO)
Step 2: 매핑 업데이트
Step 3: 문서 감사 (--docs)
Step 4: 자동/수동 업데이트 (--auto)
Step 5: CHANGELOG 어조 다듬기 (--changelog-polish)
Step 6: TODOS 동기화 (--todos)
Step 7: 교차 문서 일관성 검사
Step 8: Health summary 출력
```

## Key Rule

**CHANGELOG 절대 덮어쓰기 금지** — 어조 수정만 허용.
