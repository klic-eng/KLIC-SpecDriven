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
  - gido:flow
  - gido:project:plan
  - gido:debug
workflows:
  - name: "Workflow Orchestration"
    steps:
      - gido:project:workflow plan
      - gido:project:workflow feature
      - Review results
      - Verify
---

# /gido:project:workflow - Workflow Management

## EARS + RFC 2119 요구사항

🟢 **[G-SFR-WFLOW-001]** MVP
WHEN 사용자가 `gido project workflow <action>` 커맨드를 실행하면,
시스템은 지정된 action(plan, feature, bugfix, list)에 해당하는 워크플로우를 **MUST** 실행한다.

🟢 **[G-SFR-WFLOW-002]** MVP
WHEN `--parallel` 옵션이 지정되면,
시스템은 해당 수만큼의 병렬 에이전트를 **MUST** 생성하고 독립적으로 실행해야 한다.
IF 병렬 에이전트 중 하나가 실패하면,
나머지 에이전트는 중단되지 않고 **SHOULD** 계속 실행된다.

🟢 **[G-SFR-WFLOW-003]** MVP
WHEN `feature` 액션이 실행되면,
시스템은 planner → [병렬 에이전트] → review → verify 순서를 **MUST** 준수한다.
verify 단계에서 테스트 실패가 발생하면, 시스템은 실패 원인을 **MUST** 보고한다.

🔵 **[G-SFR-WFLOW-004]** Core
WHEN `bugfix` 액션이 실행되면,
시스템은 reproduce → analyze → hypothesize → verify → fix → test 6단계를 **SHALL** 순차적으로 수행한다.

🔵 **[G-SFR-WFLOW-005]** Core
IF 유효하지 않은 action이 전달되면,
시스템은 유효한 action 목록을 포함한 에러 메시지를 **MUST** 출력하고 exit code 2를 반환한다.

🟡 **[G-SFR-WFLOW-006]** Product
WHEN `--dry-run` 옵션이 지정되면,
시스템은 실제 에이전트를 실행하지 않고 워크플로우 계획만 **SHOULD** 출력한다.
실제 파일 변경은 **절대** 발생해서는 안 된다(MUST NOT).

## Overview

Manage complex development workflows with parallel agent orchestration. Coordinate multiple agents for efficient feature development, bug fixing, and planning.

**Core principle**: Parallel execution. Multiple agents working independently = faster delivery.

## When to Use

**사용 시점:**
- 복잡한 기능 구현
- 다각적인 버그 수정
- 병렬 작업 조율
- 체계적인 분석 실행
- 팀 워크플로우 관리

**사용하지 않을 때:**
- 단순 작업 (직접 명령어 사용)
- 단일 파일 변경 (에디터 사용)
- 빠른 수정 (`gido fix` 사용)

## CLI Command

```bash
gido project workflow <action> [args]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `action` | string | Yes | Action: start, plan, feature, bugfix, list |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--args` | string | Additional workflow arguments | - |
| `--parallel` | number | Number of parallel agents | 3 |
| `--dry-run` | flag | Preview workflow without execution | false |
| `--verbose` | flag | Detailed workflow output | false |

## Workflow Actions

### 1. Plan (`plan`)

Create implementation plan with analysis:

```bash
gido project workflow plan "user authentication system"
```

**Workflow:**
```
planner agent → Analyze requirements → Create tier-based plan → Present for approval
```

**출력:**
```markdown
## 구현 계획: user authentication system

### MVP 티어 (우선순위 1)
- 사용자 등록
- 이메일/비밀번호 로그인
- JWT 토큰 생성
- 세션 관리

### Core 티어 (우선순위 2)
- 비밀번호 재설정
- OAuth 연동
- 2FA 지원
- 세션 갱신

### Product 티어 (우선순위 3)
- 소셜 로그인
- SSO 연동
- 생체 인증

### 예상 작업량
- MVP: 2주
- Core: 1주
- Product: 1주

### 리스크
- 보안: 높음 (인증은 적절한 보안 필요)
- 복잡도: 중간 (OAuth 연동)
```

### 2. Feature (`feature`)

Implement feature with parallel agents:

```bash
gido project workflow feature "payment processing"
```

**Workflow:**
```
planner → [tdd ║ security ║ tests] → review → verify
          ↑ parallel execution
```

**Parallel Agents:**
- **tdd**: Test-driven implementation
- **security**: Security analysis and requirements
- **tests**: E2E test coverage

**출력:**
```markdown
## 기능 워크플로우: payment processing

### 실행된 에이전트: 3개
1. tdd - TDD 구현
2. security - 보안 분석
3. tests - E2E 테스트

### 병렬 실행
```
┌─────────────────────────────────────────┐
│ planner                                   │
│   ↓ 계획 생성                             │
├─────────────────────────────────────────┤
│ [tdd ║ security ║ tests] ← 병렬 실행    │
│   ↓   ↓    ↓       ↓                     │
│ 구현   │ 분석   │ e2e                    │
├─────────────────────────────────────────┤
│ review → 결과 통합                       │
│   ↓                                       │
│ verify → 최종 검증                        │
└─────────────────────────────────────────┘
```

### 결과
- ✅ 구현 완료
- ✅ 보안 검증 완료
- ✅ E2E 테스트 통과
- ⚠️ 보안 권장사항 1건 적용됨

### 총 소요시간: 45분 (병렬) vs 2시간 (순차)
```

### 3. Bugfix (`bugfix`)

Systematic bug fixing workflow:

```bash
gido project workflow bugfix "login fails with special characters"
```

**Workflow:**
```
debug → analyze → hypothesis → verify → fix → test
```

**Stages:**
1. **Reproduce** - Recreate the bug
2. **Analyze** - Root cause analysis
3. **Hypothesize** - Generate possible causes
4. **Verify** - Test each hypothesis
5. **Fix** - Apply minimal fix
6. **Test** - Verify fix works

### 4. List (`list`)

List active workflows:

```bash
gido project workflow list
```

**출력:**
```markdown
## 활성 워크플로우

| ID | 유형 | 대상 | 상태 | 에이전트 |
|----|------|--------|--------|--------|
| wf-001 | feature | payment processing | 🔄 실행중 | 3 |
| wf-002 | bugfix | login error | ✅ 완료 | 1 |
| wf-003 | plan | notifications | 📋 계획됨 | 0 |

### wf-001 상세
- 유형: 기능 구현
- 대상: payment processing
- 에이전트: tdd, security, tests
- 진행률: 60%
- 예상 시간: 20분
```

## Parallel Execution

### Configure Parallelism

```bash
gido project workflow feature "api" --parallel 5
```

Launches 5 parallel agents.

### Agent Types

| Agent | Purpose | When to Use |
|-------|---------|-------------|
| planner | Create plans | New features |
| tdd | TDD implementation | All features |
| security | Security analysis | User data, payments |
| tests | E2E tests | Critical flows |
| review | Code review | Before merge |
| debug | Systematic debugging | Bug fixing |

## Workflow Templates

### Feature Development

```bash
gido project workflow feature "<name>" --parallel 3
```

Default agents: tdd, tests, review

### Security Review

```bash
gido project workflow feature "<name>" --parallel security,tdd,tests
```

Security-focused workflow.

### Bug Investigation

```bash
gido project workflow bugfix "<description>"
```

Sequential debugging workflow.

### Quick Plan

```bash
gido project workflow plan "<feature>"
```

Fast planning without execution.

## Usage Examples

### Implement Payment Feature

```bash
gido project workflow feature "payment gateway"
```

Parallel implementation with default agents.

### Fix Login Bug

```bash
gido project workflow bugfix "login timeout after 30s"
```

Systematic debugging and fix.

### Plan Feature

```bash
gido project workflow plan "multi-tenant support"
```

Creates implementation plan.

### Custom Parallel Agents

```bash
gido project workflow feature "api" --parallel 5 --agents tdd,security,performance,tests,review
```

Custom agent configuration.

## Workflow Output

### Real-time Updates

```bash
gido project workflow feature "api" --verbose
```

Shows:
- Agent launch status
- Progress updates
- Intermediate results
- Final consolidation

### 결과 요약

```markdown
## 워크플로우 결과: api feature

### 실행 요약
- 총 소요시간: 38분
- 사용 에이전트: 3개 (tdd, security, tests)
- 병렬 효율: 2.5배 더 빠름

### 에이전트별 결과
| 에이전트 | 상태 | 출력 |
|-------|--------|--------|
| tdd | ✅ 완료 | 8개 함수 구현됨 |
| security | ✅ 완료 | 3개 보안 이슈 처리됨 |
| tests | ✅ 완료 | 15개 E2E 테스트 통과 |

### 통합 결과
- 구현: ✅ 완료
- 보안: ✅ 검증됨
- 테스트: ✅ 모두 통과
- 권장사항: 2건 제안

### 산출물
- 코드: src/api/
- 테스트: tests/api_test.rs
- 보고서: workflow-report.md
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:flow` | Detailed flow orchestration |
| `/gido:project:plan` | Create implementation plan |
| `/gido:debug` | Systematic debugging |

## Tips

- **Start with Plan**: Use `plan` action to create strategy
- **Use Parallel**: Leverage multiple agents for speed
- **Customize Agents**: Choose agents for specific needs
- **Review Output**: Check consolidated results
- **Dry Run First**: Use `--dry-run` to preview workflow

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Agent launch failed" | Check agent availability |
| "Workflow timeout" | Reduce `--parallel` count |
| "Conflict in results" | Manual resolution needed |
| "Dry-run shows errors" | Fix before actual execution |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Workflow complete | Review results |
| 1 | Workflow failed | Check error output |
| 2 | Invalid action | Use valid action |
| 3 | Agent error | Check agent configuration |

### Step 1: 입력 검증 및 액션 분기

action 인자를 검증하고 워크플로우 유형을 결정한다.
- `--dry-run` 플래그가 지정되면 실행 없이 계획만 출력 **MUST**
- `--parallel` 값이 1 미만이면 에러를 **MUST** 반환

[Gate: 유효하지 않은 action 시 에러 메시지 + exit code 2]

### Step 2: 에이전트 생성 및 병렬 실행

action에 따라 적절한 에이전트 세트를 생성하고 실행한다.
- `feature` 액션: planner 완료 후 `--parallel` 수만큼 병렬 에이전트 실행
- `bugfix` 액션: 6단계 순차 실행 (reproduce → analyze → hypothesize → verify → fix → test)
- `--agents` 플래그로 커스텀 에이전트 세트를 지정할 수 있다

[Gate: planner 에이전트 실패 시 후속 단계 진행 불가, 즉시 중단]

### Step 3: 결과 통합 및 검증

모든 에이전트 결과를 수집하고 통합 보고서를 생성한다.
- 테스트 실패 시 실패 원인을 **MUST** 보고
- 부분 성공 시 성공/실패 에이전트를 구분하여 **SHALL** 표시

[Gate: verify 단계 미통과 시 워크플로우 완료 처리 금지]

## 실행 흐름도

```
사용자 입력: gido project workflow <action> [args]
    ↓
action 유효성 검사
    ├─ 유효하지 않은 action → 에러 메시지 출력 (exit code 2) → 종료
    ↓
--dry-run 옵션 확인
    ├─ YES → 워크플로우 계획만 출력 (파일 변경 절대 금지) → 종료
    ↓
action별 분기
    ├─ plan    → planner 에이전트 실행 → 티어별 계획 생성 → 사용자 승인 대기
    ├─ feature → planner → [tdd ║ security ║ tests] 병렬 → review → verify
    ├─ bugfix  → reproduce → analyze → hypothesize → verify → fix → test
    └─ list    → 활성 워크플로우 목록 조회 → 출력
    ↓
에이전트 실행 중 오류 발생?
    ├─ YES → 실패 에이전트 식별 → 에러 로그 수집 → 부분 결과 보고
    ↓ NO
결과 통합 및 검증
    ├─ 테스트 실패 → 실패 원인 보고 (exit code 1) → 종료
    ↓
최종 결과 출력 → 종료 (exit code 0)
```

## 금지 사항

- **절대 금지**: `--dry-run` 모드에서 실제 파일을 수정하거나 에이전트를 실행하는 행위
- **절대 금지**: plan 단계의 사용자 승인 없이 feature 구현을 진행하는 행위
- **금지**: 병렬 에이전트 간 공유 상태(shared state)를 통한 직접 통신 — 반드시 orchestrator를 경유해야 함
- **NEVER**: 에러 발생 시 에러를 숨기고 성공으로 보고하는 행위
- **NEVER**: verify 단계를 건너뛰고 워크플로우를 완료 처리하는 행위

## 에러 처리

### 에이전트 실패 시

| 상황 | 동작 | exit code |
|------|------|-----------|
| 단일 에이전트 실패 (병렬) | 나머지 에이전트는 계속 실행, 실패 에이전트 결과는 `FAILED`로 표시 | 3 |
| 전체 에이전트 실패 | 워크플로우 즉시 중단, 에러 로그 출력 | 1 |
| planner 에이전트 실패 | 후속 단계 진행 불가, 즉시 중단 | 1 |
| 네트워크/타임아웃 | 30초 후 재시도 1회, 재실패 시 중단 | 1 |

### 엣지 케이스

| 상황 | 동작 |
|------|------|
| `--parallel 0` 또는 음수 | 에러: "parallel 값은 1 이상이어야 합니다" (exit code 2) |
| `--parallel` 값이 에이전트 수 초과 | 사용 가능한 에이전트 수로 자동 조정, 경고 출력 |
| 동일 워크플로우 중복 실행 | 경고 출력 후 기존 워크플로우 ID 표시, 새 실행 여부 확인 |
| args에 빈 문자열 전달 | 에러: "워크플로우 대상을 지정해야 합니다" (exit code 2) |
| 활성 워크플로우 없이 `list` 실행 | "활성 워크플로우가 없습니다" 메시지 출력 (exit code 0) |
| bugfix에서 재현 불가 | analyze 단계로 진행하되 "재현 실패" 경고 포함 |
| 에이전트 세트가 비어있는 `--agents ""` | 에러: "최소 1개 에이전트 **MUST** 지정" (exit code 2) |
| 워크플로우 변경 요청 (진행 중 액션 변경) | 현재 워크플로우 중단 후 대안 액션으로 전환 가능, 사용자 확인 **MUST** 요청 |
| `--dry-run`과 `--verbose` 동시 사용 | 상세한 계획 출력 포함, 실행은 **MUST NOT** 수행 |

## 최종 출력

워크플로우 완료 시 다음 형식으로 결과를 출력한다:

```markdown
## 워크플로우 완료: <action> - <대상>

### 실행 요약
- 워크플로우 ID: wf-XXX
- 총 소요시간: XX분
- 사용 에이전트: N개 (이름 나열)
- 병렬 효율: X.X배

### 에이전트별 결과
| 에이전트 | 상태 | 소요시간 | 출력 요약 |
|----------|------|----------|-----------|
| ...      | ✅/❌ | Xm Xs   | ...       |

### 산출물
- 생성/수정된 파일 목록
- 테스트 결과 (통과/실패/건너뜀)
- 보안 이슈 (발견 시)
- 권장사항 (있을 경우)

### 다음 단계
- 후속 조치 제안 (있을 경우)
```

## 에이전트 연동 (Agent Invocation)

`gido project workflow`는 내부적으로 다음 에이전트를 호출한다:

| 액션 | 호출 대상 | 목적 |
|------|-----------|------|
| plan | `planner` 에이전트 호출 | 티어별 구현 계획 생성 |
| feature | `tdd`, `security`, `tests` Agent 도구 | 병렬 구현·보안·테스트 |
| bugfix | `debug` 에이전트 호출 | 체계적 디버깅 6단계 수행 |
| 통합 | `review` Agent 도구 | 결과 통합 및 코드 리뷰 |

### Agent 도구 상세

- **에이전트 호출 방식**: `feature` 액션에서는 planner 에이전트 호출 완료 후 `--parallel` 수만큼 Agent 도구를 병렬 생성한다.
- **에이전트 호출 실패 처리**: 단일 Agent 도구 실패 시 나머지는 계속 실행되며, 실패 에이전트의 결과는 "FAILED"로 표시 **MUST** 한다.

## Parallel Efficiency

```
Sequential:  120 minutes
Parallel:    45 minutes (3 agents)
Efficiency:  2.7x faster
```

Speed gains depend on:
- Task independence
- Agent availability
- Resource constraints
