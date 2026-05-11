---
name: gido:project:workflow
description: 프로젝트 워크플로우 설정·관리
cli_command: gido project workflow <action> [args]
category: project
arguments:
  - name: action
    description: Workflow action (start, plan, feature, bugfix, list)
    required: true
    type: string
  - name: --args
    description: Additional workflow arguments
    required: false
    type: string
  - name: --parallel
    description: Number of parallel agents
    required: false
    type: number
options:
  - name: --args
    description: Additional workflow arguments
    type: string
  - name: --parallel
    description: Number of parallel agents (1-10)
    type: number
    default: 3
  - name: --dry-run
    description: Preview workflow without execution
    type: boolean
    default: false
  - name: --verbose
    description: Detailed workflow output
    type: boolean
    default: false
  - name: --agents
    description: Comma-separated agent list (tdd,security,tests,review)
    type: string
    default: tdd,security,tests
examples:
  - command: gido project workflow feature "payment system"
    description: Implement feature with parallel agents
  - command: gido project workflow bugfix "login error"
    description: Fix bug with systematic debugging
  - command: gido project workflow list
    description: List active workflows
related:
  - gido:harness:plan
  - gido:code:debug
workflows:
  - name: "Workflow Orchestration"
    steps:
      - gido:project:workflow plan
      - gido:project:workflow feature
      - Review results
      - Verify
---

# 프로젝트 워크플로우 설정·관리

## 실행 규칙

**각 action의 단계 사이에 멈추지 않는다. action 내 전체 흐름을 완주한 뒤 결과를 보고한다.**

`--dry-run` 플래그가 있을 때만 각 단계 전에 미리보기를 출력하고 실제 실행은 생략한다.

## Action별 실행 흐름

### `feature <name>` — 기능 구현
```
1. gido:harness:plan (아키텍처 결정)
2. gido:harness:build (TDD 구현, --parallel 수만큼 병렬)
3. gido:harness:verify (품질 게이트)
4. 완료 보고
```
각 단계 완료 즉시 다음 단계 시작. 멈추지 않는다.

### `bugfix <description>` — 버그 수정
```
1. gido:code:debug (원인 추적)
   → debug 결과: root_cause 파일:라인, 최소 수정 범위 확정
   → harness:build에 전달: "수정 대상: <파일:라인>, 범위: <최소 diff>"
2. gido:harness:build (수정 구현, PARTIAL 모드 — debug 결과 파일만 터치)
3. gido:harness:verify (회귀 검증)
4. 완료 보고
```

**debug → harness:build 인계 계약**:
- debug가 반드시 제공: root_cause 파일경로, 수정 예상 라인 수, 회귀 테스트 명세
- harness:build가 수신: 해당 파일만 수정 (범위 초과 금지, K-CHANGE-001)

### `plan <topic>` — 설계 결정만
```
1. gido:harness:plan (contra/radix/astra/lex/summa 분석)
2. 결과 보고 (실행 없이 종료)
```

### `list` — 활성 워크플로우 목록 조회 (즉시 출력 후 종료)

## 완료 보고 형식

```
## Workflow 완료: <action> "<name>"

- 수행 단계: plan → build → verify
- 변경 파일: <목록>
- 검증: PASS | FAIL
- 소요: <단계 수>
```

> 📎 [Project Workflow (Reference)](references/project-workflow-reference.md)
