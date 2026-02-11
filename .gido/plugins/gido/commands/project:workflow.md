---
name: 기도:프로젝트:워크플로우
description: 병렬 에이전트 오케스트레이션으로 프로젝트 워크플로우를 관리할 때 사용
cli_command: gido project workflow <action> [args]
category: project
arguments:
  - name: action
    description: 워크플로우 동작 (start, plan, feature, bugfix, list)
    required: true
    type: string
  - name: --args
    description: 추가 워크플로우 인자
    required: false
    type: string
  - name: --parallel
    description: 병렬 에이전트 수
    required: false
    type: number
examples:
  - command: gido project workflow feature "payment system"
    description: 병렬 에이전트로 기능 구현
  - command: gido project workflow bugfix "login error"
    description: 체계적인 디버깅으로 버그 수정
  - command: gido project workflow list
    description: 활성 워크플로우 목록
related:
  - gido:flow
  - gido:project:plan
  - gido:debug
workflows:
  - name: "워크플로우 오케스트레이션"
    steps:
      - gido:project:workflow plan
      - gido:project:workflow feature
      - 결과 검토
      - 검증
---

# /gido:project:workflow - 워크플로우 관리

## 개요

병렬 에이전트 오케스트레이션으로 복잡한 개발 워크플로우를 관리합니다. 효율적인 기능 개발, 버그 수정, 계획을 위해 여러 에이전트를 조정합니다.

**핵심 원칙**: 병렬 실행. 독립적으로 작업하는 여러 에이전트 = 더 빠른 전달.

## 사용 시기

**다음 경우에 사용:**
- 복잡한 기능 구현
- 다면적인 버그 수정
- 병렬 작업 조정
- 체계적인 분석 실행
- 팀 워크플로우 관리

**다음 경우에 사용하지 마세요:**
- 단순 작업 (대신 직접 명령어 사용)
- 단일 파일 변경 (편집기 사용)
- 빠른 수정 (대신 `gido fix` 사용)

## CLI 명령어

```bash
gido project workflow <action> [args]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `action` | string | 예 | 동작: start, plan, feature, bugfix, list |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--args` | string | 추가 워크플로우 인자 | - |
| `--parallel` | number | 병렬 에이전트 수 | 3 |
| `--dry-run` | flag | 실행 없이 워크플로우 미리보기 | false |
| `--verbose` | flag | 상세한 워크플로우 출력 | false |

## 워크플로우 동작

### 1. 계획 (`plan`)

분석으로 구현 계획 생성:

```bash
gido project workflow plan "user authentication system"
```

**워크플로우:**
```
planner agent → 요구사항 분석 → 티어 기반 계획 생성 → 승인을 위해 제시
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
- OAuth 통합
- 2FA 지원
- 세션 새로고침

### Product 티어 (우선순위 3)
- 소셜 로그인
- SSO 통합
- 생체 인증

### 예상 작업량
- MVP: 2주
- Core: 1주
- Product: 1주

### 위험 요소
- 보안: 높음 (인증은 적절한 보안이 필요)
- 복잡도: 중간 (OAuth 통합)
```

### 2. 기능 (`feature`)

병렬 에이전트로 기능 구현:

```bash
gido project workflow feature "payment processing"
```

**워크플로우:**
```
planner → [tdd ║ security ║ tests] → review → verify
          ↑ 병렬 실행
```

**병렬 에이전트:**
- **tdd**: TDD 구현
- **security**: 보안 분석 및 요구사항
- **tests**: E2E 테스트 커버리지

**출력:**
```markdown
## 기능 워크플로우: payment processing

### 시작된 에이전트: 3명
1. tdd - TDD 구현
2. security - 보안 분석
3. tests - E2E 테스트

### 병렬 실행
```
┌─────────────────────────────────────────┐
│ planner                                   │
│   ↓ 계획 생성                            │
├─────────────────────────────────────────┤
│ [tdd ║ security ║ tests] ← 병렬        │
│   ↓   ↓    ↓       ↓                     │
│ 구현 │ 분석 │ e2e                        │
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
- ⚠️ 1개 보안 권장사항 구현됨

### 총 시간: 45분 (병렬) vs 2시간 (순차)
```

### 3. 버그 수정 (`bugfix`)

체계적인 버그 수정 워크플로우:

```bash
gido project workflow bugfix "login fails with special characters"
```

**워크플로우:**
```
debug → analyze → hypothesis → verify → fix → test
```

**단계:**
1. **재현** - 버그 재현
2. **분석** - 근본 원인 분석
3. **가설** - 가능한 원인 생성
4. **검증** - 각 가설 테스트
5. **수정** - 최소 수정 적용
6. **테스트** - 수정 작동 확인

### 4. 목록 (`list`)

활성 워크플로우 목록:

```bash
gido project workflow list
```

**출력:**
```markdown
## 활성 워크플로우

| ID | 타입 | 대상 | 상태 | 에이전트 |
|----|------|--------|--------|--------|
| wf-001 | feature | payment processing | 🔄 실행 중 | 3 |
| wf-002 | bugfix | login error | ✅ 완료 | 1 |
| wf-003 | plan | notifications | 📋 계획됨 | 0 |

### wf-001 상세
- 타입: 기능 구현
- 대상: payment processing
- 에이전트: tdd, security, tests
- 진행률: 60%
- 예상 시간: 20분
```

## 병렬 실행

### 병렬성 구성

```bash
gido project workflow feature "api" --parallel 5
```

5개의 병렬 에이전트를 시작합니다.

### 에이전트 타입

| 에이전트 | 목적 | 사용 시기 |
|-------|---------|-------------|
| planner | 계획 생성 | 새 기능 |
| tdd | TDD 구현 | 모든 기능 |
| security | 보안 분석 | 사용자 데이터, 결제 |
| tests | E2E 테스트 | 중요 플로우 |
| review | 코드 검토 | 머지 전 |
| debug | 체계적 디버깅 | 버그 수정 |

## 워크플로우 템플릿

### 기능 개발

```bash
gido project workflow feature "<name>" --parallel 3
```

기본 에이전트: tdd, tests, review

### 보안 검토

```bash
gido project workflow feature "<name>" --parallel security,tdd,tests
```

보안 중심 워크플로우.

### 버그 조사

```bash
gido project workflow bugfix "<description>"
```

순차적 디버깅 워크플로우.

### 빠른 계획

```bash
gido project workflow plan "<feature>"
```

실행 없이 빠른 계획.

## 사용 예시

### 결제 기능 구현

```bash
gido project workflow feature "payment gateway"
```

기본 에이전트로 병렬 구현.

### 로그인 버그 수정

```bash
gido project workflow bugfix "login timeout after 30s"
```

체계적인 디버깅 및 수정.

### 기능 계획

```bash
gido project workflow plan "multi-tenant support"
```

구현 계획 생성.

### 사용자 정의 병렬 에이전트

```bash
gido project workflow feature "api" --parallel 5 --agents tdd,security,performance,tests,review
```

사용자 정의 에이전트 구성.

## 워크플로우 출력

### 실시간 업데이트

```bash
gido project workflow feature "api" --verbose
```

다음을 표시:
- 에이전트 시작 상태
- 진행률 업데이트
- 중간 결과
- 최종 통합

### 결과 요약

```markdown
## 워크플로우 결과: api 기능

### 실행 요약
- 총 시간: 38분
- 사용된 에이전트: 3명 (tdd, security, tests)
- 병렬 효율성: 2.5배 더 빠름

### 에이전트 결과
| 에이전트 | 상태 | 출력 |
|-------|--------|--------|
| tdd | ✅ 완료 | 8개 함수 구현됨 |
| security | ✅ 완료 | 3개 보안 이슈 해결됨 |
| tests | ✅ 완료 | 15개 E2E 테스트 통과 |

### 통합된 결과
- 구현: ✅ 완료
- 보안: ✅ 검증됨
- 테스트: ✅ 모두 통과
- 권장사항: 2개 제안

### 산출물
- 코드: src/api/
- 테스트: tests/api_test.rs
- 보고서: workflow-report.md
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:flow` | 상세한 플로우 오케스트레이션 |
| `/gido:project:plan` | 구현 계획 생성 |
| `/gido:debug` | 체계적 디버깅 |

## 팁

- **계획부터 시작**: `plan` 동작으로 전략 생성
- **병렬 활용**: 속도를 위해 여러 에이전트 활용
- **에이전트 사용자 정의**: 특정 요구사항에 맞는 에이전트 선택
- **출력 검토**: 통합된 결과 확인
- **먼저 시운전**: `--dry-run`으로 워크플로우 미리보기

## 문제 해결

| 이슈 | 해결책 |
|-------|----------|
| "에이전트 시작 실패" | 에이전트 가용성 확인 |
| "워크플로우 시간 초과" | `--parallel` 수량 줄이기 |
| "결과 충돌" | 수동 해결 필요 |
| "시운전에서 오류 표시" | 실제 실행 전 수정 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|---------|--------|
| 0 | 워크플로우 완료 | 결과 검토 |
| 1 | 워크플로우 실패 | 오류 출력 확인 |
| 2 | 잘못된 동작 | 유효한 동작 사용 |
| 3 | 에이전트 오류 | 에이전트 구성 확인 |

## 병렬 효율성

```
순차:  120분
병렬:  45분 (3개 에이전트)
효율성: 2.7배 더 빠름
```

속도 향상은 다음에 따라 달라집니다:
- 작업 독립성
- 에이전트 가용성
- 리소스 제약
