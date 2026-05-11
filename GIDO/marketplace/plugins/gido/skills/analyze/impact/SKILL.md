---
name: gido:analyze:impact
description: 스펙 변경 시 코드 영향 범위 분석
cli_command: gido analyze impact <target>
category: analyze
arguments:
  - name: target
    description: Target to analyze (spec:<name> or file:<path>)
    required: true
    type: string
  - name: --simulate
    description: Simulation mode without actual changes
    required: false
    type: boolean
  - name: --reverse
    description: Reverse analysis (what affects this target)
    required: false
    type: boolean
  - name: --depth
    description: Analysis depth level (1-5)
    required: false
    type: number
  - name: --format
    description: Output format (text, json, mermaid, graphviz)
    required: false
    type: string
examples:
  - command: gido analyze impact spec:user-auth
    description: Analyze impact of user-auth spec changes
  - command: gido analyze impact file:src/auth.rs --reverse
    description: Reverse analysis - what affects auth.rs
  - command: gido analyze impact file:src/auth.rs --format mermaid
    description: Generate mermaid dependency graph
related:
  - gido:analyze:mapping
  - gido:analyze:gap
  - gido:analyze:diff
workflows:
  - name: "Impact Analysis Workflow"
    steps:
      - Plan changes
      - gido:analyze:impact (forward)
      - gido:analyze:impact (reverse)
      - Review affected components
      - Implement with confidence
---

# 스펙 변경 시 코드 영향 범위 분석

## Overview

Analyze the impact scope of spec or code changes. Identifies directly and indirectly affected components, tests, and dependencies.

**Core principle**: Know before changing. Impact analysis prevents breaking changes.

## When to Use
- Planning spec changes
- Modifying core components
- Before refactoring

> 📎 [Analyze Impact (Reference)](references/analyze-impact-reference.md)

## Steps

1. 대상 스펙/파일의 의존 관계 파악 — `gido:analyze:mapping` 결과 참조
   - 매핑 데이터 없음 시: `gido:analyze:mapping` 선실행 권고 후 STOP
2. Forward dependency 추적 — 이 스펙에 의존하는 상위 스펙/모듈 목록
3. Reverse dependency 추적 — 이 스펙이 의존하는 하위 스펙/모듈 목록
4. 영향 범위 분류: 직접(Direct) / 간접(Indirect) / 테스트(Test)
5. 출력 (read-only — 파일 생성 없음):
   - 영향 받는 컴포넌트 목록
   - 권장 검증 테스트: 영향 분류 Test에 해당하는 파일들의 테스트 명령어 제안

## Tips

- **Analyze Both Directions**: Forward and reverse for complete picture
- **Check Depth**: Higher depth = more comprehensive but slower
- **Review Tests**: Always check test impact
- **Estimate Effort**: Use impact count for time estimation
- **Document Dependencies**: Update docs after changes

> 📎 [Troubleshooting](references/troubleshooting.md)




> 📎 [Exit Codes](references/exit-codes.md)
