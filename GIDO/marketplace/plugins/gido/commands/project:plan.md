---
name: gido:project:plan
description: 검증된 스펙에서 티어 기반 구현 계획을 생성할 때 사용, 요구사항을 단계로 구성
cli_command: gido project plan [feature]
category: project
arguments:
  - name: feature
    description: 계획할 기능 또는 스펙 이름
    required: false
    type: string
  - name: --tier
    description: 대상 티어만 (mvp, core, product, rfp)
    required: false
    type: string
  - name: --output
    description: 출력 형식 (tasks, markdown, json)
    required: false
    type: string
examples:
  - command: gido project plan user-auth
    description: user-auth 전체 구현 계획 생성
  - command: gido project plan payment --tier mvp
    description: MVP 티어만 계획
  - command: gido project plan --output json
    description: 계획을 JSON으로 내보내기
related:
  - gido:project:init
  - gido:spec
  - gido:check:spec
  - gido:code:create
  - gido:tdd
workflows:
  - name: "계획 워크플로우"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:project:plan
      - gido:tdd
      - gido:code:create
---

# /gido:project:plan - 티어 기반 구현 계획

## 개요

검증된 스펙에서 티어 기반 구현 계획을 생성합니다. 요구사항을 단계적 개발 접근 방식 (MVP → Core → Product → RFP)으로 구성합니다.

**핵심 원칙**: 코드 전에 계획. 계획 없이 구현을 시작하지 마세요.

## 사용 시기

**다음 경우에 사용:**
- 스펙 검증 통과 후
- 구현 시작 전
- 기능 작업 범위 설정 시
- 스프린트 백로그 생성 시
- 개발 노력 추정 시

**다음 경우에 사용하지 않음:**
- 아직 스펙 검증 안 됨 (먼저 `/gido:check:spec` 사용)
- 단순 브레인스토밍 (대신 `/gido:brainstorm` 사용)
- 스펙이 존재하지 않음 (먼저 `/gido:project:init` 사용)

## CLI 명령어

```bash
gido project plan [feature] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|----------|------|----------|-------------|
| `feature` | string | 아니오 | 계획할 기능 이름 (생략 시 현재 스펙 사용) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|--------|------|-------------|---------|
| `--tier` | string | 대상 티어만 (mvp, core, product, rfp) | 전체 |
| `--output` | string | 출력 형식 (tasks, markdown, json) | markdown |

## 티어 시스템

| 아이콘 | 티어 | 의미 | 우선순위 | 구현 |
|------|------|---------|----------|----------------|
| ✅ | MVP | 최소 실행 가능, 반드시 구현 | 1순위 | 즉시 |
| 🔵 | Core | 핵심 기능, 첫 번째 릴리스 | 2순위 | MVP 후 |
| 🟡 | Product | 제품 향상, 미래 | 3순위 | Core 후 |
| 🔴 | RFP | 제안 수준, 향후 고려 | 4순위 | 검토 및 연기 |

## 계획 프로세스

### 1. 스펙 로드 및 티어 분류

```bash
# .gido/specs/{feature}/requirements.md 로드
```

```markdown
### 티어별 요구사항 분류

✅ MVP (반드시 구현)
- G-SFR-AUTH-001: JWT로 사용자 로그인 (MUST)
- G-SFR-AUTH-002: 비밀번호 해싱 (MUST)
- G-SFR-API-001: 로그인 엔드포인트 (MUST)

🔵 Core (첫 번째 릴리스)
- G-SFR-AUTH-003: 토큰 갱신 (SHOULD)
- G-SFR-API-002: 로그아웃 엔드포인트 (SHOULD)

🟡 Product (향상)
- G-SFR-AUTH-004: OAuth 통합 (SHOULD)
- G-SFR-AUTH-005: 2FA 지원 (MAY)

🔴 RFP (제안 수준)
- G-SFR-AUTH-006: 생체 인증 (MAY)
```

### 2. 단계별 작업 분해

```markdown
## 단계 1: MVP (✅)

### 1.1 데이터 모델 (G-SFR-AUTH-001)
- 사용자 스키마 정의
- 비밀번호 해싱 (bcrypt)
- JWT 토큰 구조

### 1.2 인증 서비스 (G-SFR-AUTH-002)
- 로그인 검증
- 비밀번호 확인
- 토큰 생성

### 1.3 API 엔드포인트 (G-SFR-API-001)
- POST /api/auth/login
- 요청/응답 검증
- 오류 처리

---

## 단계 2: Core (🔵)

### 2.1 토큰 갱신 (G-SFR-AUTH-003)
- 갱신 토큰 로테이션
- 토큰 폐기
- 세션 관리

### 2.2 로그아웃 API (G-SFR-API-002)
- 토큰 무효화
- 정리 작업
```

### 3. 의존성 분석

```
1.1 데이터 모델
    ↓
1.2 인증 서비스
    ↓
1.3 로그인 API ──────┐
    ↓                │
2.1 토큰 갱신       │
    ↓                │
2.2 로그아웃 API ◄─┘
```

### 4. TDD 사이클 계획

각 작업은 TDD를 따릅니다:
1. **RED**: 실패하는 테스트 작성
2. **GREEN**: 최소 구현
3. **REFACTOR**: 품질 향상

## 사용 예시

### 전체 기능 계획

```bash
gido project plan user-auth
```

**출력:**
```markdown
## 구현 계획: user-auth

### 티어 개요
| 티어 | 요구사항 | 작업 | 예상 복잡도 |
|------|--------------|-------|-----------------|
| ✅ MVP | 3 | 5 | 중간 |
| 🔵 Core | 2 | 4 | 낮음 |
| 🟡 Product | 2 | 3 | 높음 |
| 🔴 RFP | 1 | - | TBD |

### 구현 순서
```
단계 1 (MVP)         단계 2 (Core)       단계 3 (Product)
1.1 → 1.2 → 1.3 →  2.1 → 2.2 → ... →   3.1 → 3.2
```

### 단계 1: MVP (✅) - 즉시 구현
| ID | 작업 | 우선순위 | 의존성 |
|----|------|----------|--------------|
| 1.1 | 데이터 모델 | MUST | - |
| 1.2 | 인증 서비스 | MUST | 1.1 |
| 1.3 | 로그인 API | MUST | 1.2 |
| 1.4 | 테스트 | MUST | 1.3 |
| 1.5 | 문서화 | MUST | 1.3 |

### 단계 2: Core (🔵) - MVP 후
| ID | 작업 | 우선순위 | 의존성 |
|----|------|----------|--------------|
| 2.1 | 토큰 갱신 | SHOULD | 1.3 |
| 2.2 | 로그아웃 API | SHOULD | 2.1 |
| 2.3 | 세션 관리 | SHOULD | 2.1 |
| 2.4 | 테스트 | SHOULD | 2.2 |

### 단계 3: Product (🟡) - 향상
| ID | 작업 | 우선순위 | 의존성 |
|----|------|----------|--------------|
| 3.1 | OAuth 통합 | SHOULD | 2.2 |
| 3.2 | 2FA 지원 | MAY | 3.1 |

### 위험 및 완화
| 위험 | 영향 | 완화 |
|------|--------|------------|
| JWT 시크릿 노출 | 치명적 | 환경 변수, 로테이션 |
| 토큰 저장 | 중간 | HttpOnly 쿠키 |
| 성능 | 낮음 | 캐싱 레이어 |
```

### MVP 전용 계획

```bash
gido project plan user-auth --tier mvp
```

MVP 요구사항만 계획하며, Core/Product/RFP는 무시합니다.

### 작업으로 내보내기

```bash
gido project plan user-auth --output tasks
```

**출력:**
```markdown
- [ ] 1.1 데이터 모델 (G-SFR-AUTH-001)
- [ ] 1.2 인증 서비스 (G-SFR-AUTH-002)
- [ ] 1.3 로그인 API (G-SFR-API-001)
- [ ] 1.4 테스트
- [ ] 1.5 문서화
```

### JSON으로 내보내기

```bash
gido project plan user-auth --output json
```

**출력:**
```json
{
  "feature": "user-auth",
  "phases": [
    {
      "tier": "mvp",
      "icon": "✅",
      "requirements": 3,
      "tasks": [
        { "id": "1.1", "name": "데이터 모델", "priority": "MUST" },
        { "id": "1.2", "name": "인증 서비스", "priority": "MUST", "deps": ["1.1"] },
        { "id": "1.3", "name": "로그인 API", "priority": "MUST", "deps": ["1.2"] }
      ]
    }
  ]
}
```

## 헌법 준수

| 규칙 | 심각도 | 설명 |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | requirements.md에 있는 기능만 계획 |
| **K-SPEC-003** | HIGH | 대상 티어로 범위 제한 |
| **K-TDD-001** | CRITICAL | 각 작업에 TDD 사이클 포함 |
| **K-SEC-001** | CRITICAL | 계획 시 보안 고려 |

## 작업 템플릿

계획된 각 작업 포함:

```markdown
## 작업 X.Y: [작업 이름] (G-XXX-YYY-ZZZ)

### 요구사항
WHEN [조건]
THE SYSTEM SHALL [동작] (MUST/SHOULD/MAY)

### 수용 기준
- [ ] 테스트 작성됨 (RED)
- [ ] 구현이 테스트 통과 (GREEN)
- [ ] 코드 리팩토링됨 (REFACTOR)
- [ ] 커버리지 ≥ 80%

### 의존성
- 선행 작업: [목록]
- 필수 모듈: [목록]

### 예상 노력
- 복잡도: 낮음/중간/높음
- 시간 추정: [시간]

### 전달물
- [ ] 프로덕션 코드
- [ ] 테스트 코드
- [ ] 문서화
```

## 관련 명령어

| 명령어 | 목적 |
|---------|---------|
| `/gido:project:init` | 새 스펙 생성 |
| `/gido:spec` | 요구사항 작성 |
| `/gido:check:spec` | 스펙 형식 검증 |
| `/gido:tdd` | TDD 사이클 실행 |
| `/gido:code:create` | 계획에서 코드 생성 |

## 워크플로우 컨텍스트

```mermaid
graph LR
    A["/gido:project:init"] --> B["/gido:spec"]
    B --> C["/gido:check:spec"]
    C -->|PASS| D["/gido:project:plan"]
    C -->|FAIL| B
    D --> E["/gido:tdd"]
    E --> F["/gido:code:create"]
```

## 계획 모범 사례

### 1. MVP로 시작

항상 MVP를 먼저 구현합니다. Core/Product 기능을 점진적으로 추가합니다.

**좋음:**
```bash
# MVP 먼저, 검증, 그 다음 확장
gido project plan feature --tier mvp
gido tdd feature  # MVP 구현
gido project plan feature --tier core  # Core 추가
```

**나쁨:**
```bash
# 한꺼번에 모두 = 압도
gido project plan feature  # 모든 티어 계획
```

### 2. 의존성 존중

의존성 순서를 존중하며 작업을 계획합니다. 데이터 모델 전에 API를 예약하지 마세요.

### 3. 현실적으로 추정

다음 고려:
- 복잡도 (낮음/중간/높음)
- 의존성 (차단 요소)
- 테스트 노력 (TDD는 시간 추가)
- 문서화

### 4. 테스트 계획

각 작업 포함:
- 단위 테스트
- 통합 테스트
- 커버리지 측정

### 5. 결정 문서화

계획 포함:
- 아키텍처 결정
- 기술 선택
- 위험 완화

## 팁

- **먼저 검증**: 계획 전 항상 `/gido:check:spec` 실행
- **작게 시작**: MVP 먼저, 기능을 반복적으로 추가
- **의존성 고려**: 의존성 그래프 순서로 작업 정렬
- **테스트 포함**: 모든 작업에 TDD 사이클
- **결정 문서화**: 아키텍처 선택 기록
- **위험 검토**: 차단 요소 조기 식별

## 문제 해결

| 문제 | 해결책 |
|-------|----------|
| "스펙을 찾을 수 없음" | `.gido/specs/{name}/requirements.md` 존재 확인 |
| "MVP 요구사항 없음" | 하나 이상의 ✅ 티어 요구사항 추가 |
| "순환 의존성" | 순환을 끊으려면 작업 재정렬 |
| "수용 기준 누락" | 각 작업에 기준 추가 |
| "복잡도를 추정할 수 없음" | 기본값 "중간" 사용, 나중에 조정 |

## 종료 코드

| 코드 | 의미 | 동작 |
|------|---------|--------|
| 0 | 계획 생성됨 | 구현 준비 |
| 1 | 스펙을 찾을 수 없음 | 먼저 스펙 생성 |
| 2 | 검증 실패 | `/gido:check:spec` 실행 |
| 3 | 요구사항 없음 | 스펙에 요구사항 추가 |
| 4 | 잘못된 티어 | mvp, core, product, rfp 사용 |

## 계획 체크리스트

구현 시작 전:

- [ ] 스펙 검증됨 (`/gido:check:spec` 통과)
- [ ] MVP 요구사항 식별됨 (최소 1개 ✅)
- [ ] 티어별 작업 분해됨
- [ ] 의존성 매핑됨
- [ ] 추정치 추가됨
- [ ] TDD 사이클 계획됨
- [ ] 위험 식별됨
- [ ] 헌법 준수 확인됨

## 계획 후 다음 단계

1. **MVP 시작**: `gido tdd feature` (TDD 사이클)
2. **코드 생성**: `gido code create feature`
3. **진행률 추적**: 계획에서 작업 체크
4. **검증**: 완료 시 `gido verify feature`
