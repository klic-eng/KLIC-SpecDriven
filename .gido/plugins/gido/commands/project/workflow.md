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
