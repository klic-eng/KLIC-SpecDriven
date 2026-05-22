---
name: gido:code:debug
description: 체계적 디버깅
cli_command: gido code debug [file] [options]
claude_only: true
category: debug
arguments:
  - name: file
    description: File to debug (optional, auto-detects)
    required: false
    type: string
  - name: --error
    description: Specific error message to debug
    required: false
    type: string
  - name: --trace
    description: Analyze stack trace
    required: false
    type: boolean
examples:
  - command: gido code debug
    description: Debug with auto-detection
  - command: gido code debug src/auth.rs
    description: Debug specific file
  - command: gido code debug --error "TypeError"
    description: Debug specific error
related:
  - gido:code:fix
  - gido:code:review
  - gido:harness:verify
workflows:
  - name: "Debug Workflow"
    steps:
      - gido:code:debug
      - Identify root cause
      - Apply minimal fix
      - gido:harness:verify
      - Test
---

# 체계적 디버깅

## Overview

5-step systematic debugging process for isolating and fixing bugs. Structured approach replaces trial-and-error with methodical problem-solving.

**Core principle**: Debug systematically. Reproduce → Analyze → Hypothesize → Verify → Fix.

## When to Use
- Investigating bugs
- Analyzing errors
- Understanding failures

> 📎 [Code Debug (Reference)](references/code-debug-reference.md)

## Steps

1. **Step 0 — Change Trace**: `git log --oneline -10` + `git diff HEAD~1` to identify what changed
2. **Reproduce**: Consistently reproduce the bug; capture stack trace and document steps
3. **Analyze**: Rank hypotheses by probability; examine relevant code paths
4. **Verify**: Test each hypothesis with minimal code changes; confirm root cause
5. **Fix**: Apply narrowest fix for root cause; add regression test; verify no side effects

## 출력 계약 (project:workflow bugfix 연동 시)

`project:workflow bugfix` 워크플로우에서 호출될 때 반드시 다음 형식으로 결과를 반환한다:

```
## Debug 결과

- root_cause: <파일경로>:<라인번호> — <원인 한 줄 설명>
- 수정 예상 라인 수: <N>줄 이내
- 수정 범위: <최소 변경 파일 목록>
- 회귀 테스트 명세: <테스트 파일명 + 케이스명 또는 "신규 작성 필요">
- 재현 명령어: <테스트 또는 실행 명령>
```

이 출력이 `harness:build`의 PARTIAL 모드 진입 조건과 수정 범위를 결정한다.

## Tips

- **Reproduce First**: Consistent reproduction is key
- **Take Notes**: Document each step and observation
- **One Change at a Time**: Isolate variables
- **Use Version Control**: Git bisect to find when bug introduced
- **Add Logging**: Strategic logging for investigation

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
