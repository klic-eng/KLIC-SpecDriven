---
name: gido:flow
description: 병렬 에이전트 오케스트레이션
arguments:
  - name: workflow
    description: 워크플로우 타입 (feature, bugfix, refactor, security, custom)
    required: true
  - name: task
    description: 작업 설명
    required: true
  - name: --parallel
    description: 병렬 실행 모드 (기본값)
    required: false
  - name: --sequential
    description: 순차 실행 모드
    required: false
  - name: --agents
    description: 커스텀 에이전트 목록 (쉼표 구분)
    required: false
---

# /gido:flow - 병렬 에이전트 오케스트레이션

다중 에이전트를 병렬 또는 순차로 실행하여 복잡한 작업을 처리합니다.

## 워크플로우 타입

| 타입 | 에이전트 체인 | 설명 |
|------|--------------|------|
| `feature` | planner → [tdd, security] → review | 기능 구현 |
| `bugfix` | debug → tdd → review | 버그 수정 |
| `refactor` | planner → [tdd, review] → verify | 리팩토링 |
| `security` | security → review → verify | 보안 검토 |
| `custom` | 사용자 지정 | 커스텀 워크플로우 |

> `[a, b]`는 병렬 실행, `→`는 순차 실행

## 에이전트 역할

| 에이전트 | 역할 | 도구 |
|----------|------|------|
| `planner` | 구현 계획 수립, 티어별 태스크 분해 | Read, Grep, Glob |
| `tdd` | RED-GREEN-REFACTOR 사이클 | Read, Write, Edit, Bash |
| `review` | 코드 리뷰, 품질 검사 | Read, Grep, Glob |
| `security` | 보안 취약점 분석 | Read, Grep, Bash |
| `debug` | 버그 분석, 근본 원인 탐색 | Read, Grep, Bash |
| `verify` | 최종 검증, 린트/테스트 | Bash |

## 실행 흐름

### Feature 워크플로우

```
/gido:flow feature "사용자 인증 추가"

     ┌─────────────┐
     │   Planner   │ ─── 구현 계획 수립
     └──────┬──────┘
            │
    ┌───────┴───────┐
    ▼               ▼        병렬 실행
┌───────┐     ┌──────────┐
│  TDD  │     │ Security │
└───┬───┘     └────┬─────┘
    │              │
    └───────┬──────┘
            ▼
     ┌─────────────┐
     │   Review    │ ─── 최종 리뷰
     └─────────────┘
```

### Bugfix 워크플로우

```
/gido:flow bugfix "로그인 실패 오류"

Debug → TDD → Review
  │       │      │
  └─ 원인 분석   │
          └─ 테스트 + 수정
                 └─ 코드 리뷰
```

## Handoff 문서

에이전트 간 컨텍스트 전달:

```markdown
## HANDOFF: planner → tdd

### Context
- 스펙: .gido/specs/auth/requirements.md
- 목표 티어: MVP

### Findings
- 3개 요구사항 (G-SFR-AUTH-001~003)
- 2개 의존성 (jwt, bcrypt)

### Tasks
1. 로그인 API (MUST)
2. 토큰 검증 (MUST)
3. 로그아웃 (SHOULD)

### Open Questions
- 세션 스토리지: Redis vs Memory?
```

## 병렬 실행 규칙

**MUST** 병렬 실행:
- 독립적인 분석 작업 (security + review)
- 서로 다른 파일 대상 작업
- 읽기 전용 검사

**MUST NOT** 병렬 실행:
- 같은 파일 수정 작업
- 의존성 있는 작업 (plan → implement)
- 상태 공유 필요 작업

## 출력 형식

```markdown
## FLOW REPORT: feature
**Task:** 사용자 인증 추가
**Agents:** planner → [tdd, security] → review
**Status:** ✅ 완료

### Agent Outputs

#### 1. Planner (2.3s)
- 5개 태스크 식별
- MVP 티어 집중
- 의존성 그래프 생성

#### 2. TDD (15.7s) ║ Security (8.2s)  ← 병렬
- TDD: 3/3 테스트 통과
- Security: 0 취약점 발견

#### 3. Review (5.1s)
- 2개 개선 제안
- 승인 권고

### Files Changed
- src/auth/login.ts (신규)
- src/auth/login.test.ts (신규)
- src/middleware/jwt.ts (수정)

### Test Results
✅ 12 passed, 0 failed

### Recommendation
🚀 **SHIP** - 프로덕션 배포 가능
```

## 사용 예시

```bash
# 기능 개발 (기본: 병렬)
/gido:flow feature "결제 시스템 추가"

# 버그 수정
/gido:flow bugfix "장바구니 계산 오류"

# 리팩토링
/gido:flow refactor "API 레이어 분리"

# 보안 검토
/gido:flow security "인증 모듈 감사"

# 커스텀 에이전트 조합
/gido:flow custom "TDD 후 보안 검토" --agents "tdd,security,review"

# 순차 실행 강제
/gido:flow feature "민감 기능" --sequential
```

## 에이전트 병렬 호출 패턴

```markdown
### 병렬 Phase 실행

동시에 Task 도구 호출:

1. Task(subagent_type="gido:tdd-implementer", prompt="...")
2. Task(subagent_type="superpowers:code-reviewer", prompt="...")

→ 두 에이전트가 동시 실행
→ 결과 병합 후 다음 Phase 진행
```

## Constitution 준수

- **K-TDD-001**: TDD 에이전트는 테스트 먼저 작성
- **K-SPEC-001**: Planner는 requirements.md 기반 계획
- **K-SEC-001**: Security 에이전트는 시크릿 하드코딩 검사

## 다음 단계

1. `/gido:spec` - 스펙 작성 (미작성 시)
2. `/gido:plan` - 상세 계획 (flow 전)
3. `/gido:verify` - 최종 검증 (flow 후)
