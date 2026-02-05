# GIDO Flow Skill

병렬 에이전트 오케스트레이션 실행 가이드입니다.

## Execution Pattern

```
/gido:flow <workflow> "<task>"

workflow: feature | bugfix | refactor | security | custom
```

## Workflow Definitions

### feature
```
planner → [tdd-implementer ║ security-reviewer] → code-reviewer
```

### bugfix
```
debug-agent → tdd-implementer → code-reviewer
```

### refactor
```
planner → [tdd-implementer ║ code-reviewer] → verify-agent
```

### security
```
security-reviewer → code-reviewer → verify-agent
```

## Execution Steps

### Step 1: Parse Workflow

```markdown
입력: /gido:flow feature "사용자 인증"

1. workflow = "feature"
2. task = "사용자 인증"
3. agents = ["planner", ["tdd-implementer", "security-reviewer"], "code-reviewer"]
```

### Step 2: Execute Sequential Phase

**planner 실행:**
```markdown
Task 도구 호출:
- subagent_type: "gido:spec-writer" 또는 "Explore"
- prompt: |
    작업: 사용자 인증 구현 계획 수립

    1. 관련 스펙 확인: .gido/specs/*/requirements.md
    2. 티어별 요구사항 분류 (MVP/Core/Product/RFP)
    3. 구현 태스크 분해
    4. 의존성 그래프 생성

    HANDOFF 문서 생성 필수
```

### Step 3: Execute Parallel Phase

**병렬 에이전트 실행:**
```markdown
단일 메시지에서 여러 Task 도구 동시 호출:

Task 1:
- subagent_type: "gido:tdd-implementer"
- prompt: |
    HANDOFF: planner → tdd-implementer
    [planner 출력 컨텍스트]

    TDD 사이클로 구현:
    - RED: 실패 테스트 작성
    - GREEN: 최소 구현
    - REFACTOR: 품질 개선

Task 2:
- subagent_type: "superpowers:code-reviewer" (보안 검토용)
- prompt: |
    HANDOFF: planner → security-reviewer
    [planner 출력 컨텍스트]

    보안 검토:
    - OWASP Top 10 체크
    - 시크릿 하드코딩 검사
    - 입력 검증 확인

→ 두 Task가 병렬로 실행됨
```

### Step 4: Merge Results

```markdown
## 병렬 결과 병합

### TDD Implementer 결과
- 파일: src/auth/login.ts, src/auth/login.test.ts
- 테스트: 5/5 통과
- 커버리지: 85%

### Security Reviewer 결과
- 취약점: 0개
- 권장사항: 2개

### 통합 HANDOFF
[다음 에이전트를 위한 병합된 컨텍스트]
```

### Step 5: Final Phase

**code-reviewer 실행:**
```markdown
Task 도구 호출:
- subagent_type: "superpowers:code-reviewer"
- prompt: |
    HANDOFF: [tdd, security] → code-reviewer
    [병합된 컨텍스트]

    최종 리뷰:
    - 코드 품질 검사
    - 스펙 준수 확인
    - 승인/거부 결정
```

## Agent Mapping

| Flow Agent | GIDO Agent | Fallback |
|------------|------------|----------|
| planner | gido:spec-writer | Explore |
| tdd-implementer | gido:tdd-implementer | general-purpose |
| security-reviewer | superpowers:code-reviewer | Explore |
| code-reviewer | superpowers:code-reviewer | general-purpose |
| debug-agent | superpowers:systematic-debugging | Explore |
| verify-agent | superpowers:verification-before-completion | Bash |

## Handoff Document Format

```markdown
## HANDOFF: {from-agent} → {to-agent}

### Context
- 스펙: .gido/specs/{feature}/requirements.md
- 목표 티어: MVP | Core | Product

### Previous Agent Summary
[이전 에이전트가 수행한 작업 요약]

### Findings
- [발견 사항 1]
- [발견 사항 2]

### Files Modified
- path/to/file1.ts (신규)
- path/to/file2.ts (수정)

### Open Questions
- [미해결 이슈]

### Next Steps
- [다음 에이전트가 할 일]
```

## Flow Report Format

```markdown
## FLOW REPORT

**Workflow:** feature
**Task:** 사용자 인증
**Status:** ✅ 완료 | ⏳ 진행중 | ❌ 실패

### Execution Timeline
1. planner (2.3s) ✅
2. tdd-implementer (15.7s) ║ security-reviewer (8.2s) ✅
3. code-reviewer (5.1s) ✅

### Agent Outputs

#### planner
- 5개 태스크 식별
- MVP 티어 집중

#### tdd-implementer ║ security-reviewer
- TDD: 3/3 테스트 통과
- Security: 0 취약점

#### code-reviewer
- 승인 권고
- 2개 개선 제안

### Files Changed
- src/auth/login.ts
- src/auth/login.test.ts
- src/middleware/jwt.ts

### Recommendation
🚀 SHIP | 🔧 NEEDS WORK | 🚫 BLOCKED
```

## Constitution Compliance

- **K-TDD-001**: tdd-implementer는 테스트 먼저 작성
- **K-SPEC-001**: planner는 requirements.md 기반 계획
- **K-SEC-001**: security-reviewer는 시크릿 검사

## Error Handling

```markdown
### Agent 실패 시

1. 에러 로그 수집
2. 실패 지점 식별
3. 사용자에게 보고:

   ❌ FLOW FAILED at tdd-implementer

   Error: 테스트 실패 - login.test.ts:45

   Options:
   1. /gido:debug - 디버깅 시작
   2. /gido:fix - 자동 수정 시도
   3. 수동 수정 후 /gido:flow --resume
```

## Usage Examples

```bash
# 기본 사용
/gido:flow feature "결제 시스템"

# 순차 실행 강제
/gido:flow feature "민감한 기능" --sequential

# 커스텀 에이전트
/gido:flow custom "리팩토링" --agents "planner,tdd,review"

# 특정 스펙 기반
/gido:flow feature "사용자 인증" --spec auth-system
```
