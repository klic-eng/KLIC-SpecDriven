---
name: gido:analyze:sync
description: 스펙과 구현 코드 간의 동기화 상태를 확인할 때 사용
cli_command: gido analyze sync [spec]
category: analyze
arguments:
  - name: spec
    description: 확인할 스펙 이름 (생략 시 전체 확인)
    required: false
    type: string
  - name: --verbose
    description: 파일 목록과 함께 상세 출력
    required: false
    type: boolean
  - name: --fix
    description: 가능한 경우 동기화 문제 자동 수정
    required: false
    type: boolean
  - name: --output
    description: 동기화 상태를 파일로 저장
    required: false
    type: string
examples:
  - command: gido analyze sync
    description: 모든 스펙의 동기화 상태 확인
  - command: gido analyze sync user-auth --verbose
    description: user-auth의 상세 동기화 상태
  - command: gido analyze sync user-auth --fix
    description: 동기화 문제 자동 수정
related:
  - gido:analyze:gap
  - gido:analyze:mapping
  - gido:code:create
  - gido:verify
workflows:
  - name: "동기화 확인 워크플로우"
    steps:
      - gido:analyze:sync
      - (문제) → gido:code:create 또는 gido:spec edit
      - gido:verify
---

# /gido:analyze:sync - 스펙-코드 동기화 상태

## 개요

스펙과 구현 코드 간의 동기화 상태를 확인합니다. 스펙과 코드가 어디서 diverge되었는지 식별합니다.

**핵심 원칙**: 스펙과 코드는 동기화되어야 합니다. diverge는 기술 부채를 만듭니다.

## 사용 시점

**다음 경우에 사용:**
- 기능 구현 완료 후
- 코드 리뷰 전
- 스프린트 건강 상태 확인
- PR 병합 후
- 문서 업데이트

**다음 경우에는 사용하지 마세요:**
- 테스트 통과만 확인 (직접 테스트 러너 사용)
- 빠른 품질 확인 (대신 `/gido:check:quality` 사용)

## CLI 명령어

```bash
gido analyze sync [spec] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|-----|------|------|------|
| `spec` | string | 아니오 | 확인할 스펙 이름 (생략 시 전체 확인) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--verbose` | 플래그 | 파일 목록과 함께 상세 출력 | false |
| `--fix` | 플래그 | 가능한 경우 동기화 문제 자동 수정 | false |
| `--output` | string | 동기화 상태를 파일로 저장 | stdout |

## 동기화 상태

| 상태 | 아이콘 | 의미 | 조치 |
|------|------|------|------|
| **synced** | ✅ | 스펙과 코드 일치 | 필요 없음 |
| **ahead** | 🔵 | 코드가 스펙보다 앞섬 | 스펙 업데이트 |
| **behind** | 🟡 | 스펙이 코드보다 앞섬 | 기능 구현 |
| **diverged** | 🔴 | 스펙과 코드가 다름 | 수동 해결 |

## 동기화 카테고리

### 1. Synced (✅)

스펙 요구사항이 구현된 코드와 일치합니다.

### 2. Ahead (코드가 앞섬)

코드가 스펙에 없는 기능을 구현합니다:

```markdown
### user-auth: AHEAD

코드에 스펙에 없는 2개 기능이 있음:
- 토큰 갱신 로테이션 (src/auth/refresh.rs)
- OAuth 통합 (src/auth/oauth.rs)

**조치**: 스펙 업데이트 또는 추가 코드 제거
```

### 3. Behind (스펙이 앞섬)

스펙에 구현되지 않은 요구사항이 있습니다:

```markdown
### user-auth: BEHIND

스펙에 구현되지 않은 2개 요구사항이 있음:
- G-SFR-AUTH-003: 토큰 갱신 메커니즘 (Core)
- G-SER-API-002: 속도 제한 (Core)

**조치**: `/gido:code:create`로 구현
```

### 4. Diverged (🔴)

스펙과 코드에 충돌하는 구현이 있습니다:

```markdown
### user-auth: DIVERGED

충돌 감지:
- 스펙: G-SFR-AUTH-002는 "bcrypt with 12 rounds"라고 함
- 코드: 대신 "Argon2id"를 사용함

**조치**: 수동 해결 필요
```

## 사용 예시

### 모든 스펙 확인

```bash
gido analyze sync
```

**출력:**
```markdown
## 동기화 상태 보고서

### 요약
| 상태 | 수량 | 스펙 |
|--------|------|------|
| ✅ Synced | 5 | user-auth, database, api, ... |
| 🔵 Ahead | 2 | payment, admin-panel |
| 🟡 Behind | 1 | cart-service |
| 🔴 Diverged | 0 | - |

### 상세

#### 🔵 payment: AHEAD
코드가 스펙에 없는 기능을 구현함:
- 환불 워크플로우 (src/payment/refund.rs)
- 웹훅 핸들러 (src/payment/webhook.rs)

**조치**: 이러한 기능을 추가하려면 `gido spec edit payment` 실행

#### 🔵 admin-panel: AHEAD
코드가 스펙에 없는 기능을 구현함:
- 사용자 관리 UI (web/src/admin/users.tsx)

**조치**: 이 기능을 추가하려면 `gido spec edit admin-panel` 실행

#### 🟡 cart-service: BEHIND
스펙에 구현되지 않은 요구사항이 있음:
- G-SFR-CART-003: 영구 카트 (Core)
- G-SFR-CART-004: 게스트 체크아웃 (Core)

**조치**: 누락된 기능에 대해 `gido code create cart-service --tier core` 실행
```

### 단일 스펙 상세

```bash
gido analyze sync user-auth --verbose
```

줄별 비교를 포함합니다.

### 자동 수정

```bash
gido analyze sync user-auth --fix
```

다음과 같은 안전한 문제를 자동 수정:
- 앞선 기능으로 스펙 업데이트 (대화형)
- 뒤처진 기능용 TODO 목록 생성
- 수동 해결을 위해 diverge 문제 플래그 지정

### 동기화 보고서 내보내기

```bash
gido analyze sync --output sync-report.md
```

## 동기화 해결

### AHEAD (코드가 앞섬) 해결

**옵션 1: 스펙 업데이트**

```bash
# 스펙에 누락된 기능 추가
gido spec edit user-auth
# 토큰 갱신용 G-SFR-AUTH-006 추가
```

**옵션 2: 추가 코드 제거**

```bash
# 스펙에 없는 기능 제거 (K-SPEC-001 위반)
# 추가 코드 수동 삭제
```

### BEHIND (스펙이 앞섬) 해결

**옵션 1: 누락 구현**

```bash
# 누락된 기능 자동 생성
gido code create user-auth --tier core
```

**옵션 2: 스펙 업데이트**

```bash
# 스펙에서 요구사항 제거
gido spec edit user-auth
# 구현하지 않을 요구사항 제거
```

### DIVERGED 해결

수동 해결이 필요합니다:
1. 충돌하는 요구사항 검토
2. 어느 것이 올바른지 결정
3. 스펙 또는 코드 업데이트
4. 동기화 확인 재실행

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:analyze:gap` | 스펙 vs 구현 갭 확인 |
| `/gido:analyze:mapping` | 스펙-코드 매핑 보기 |
| `/gido:code:create` | 누락된 기능 구현 |
| `/gido:spec` | 스펙 편집 |
| `/gido:verify` | 동기화 후 검증 |

## 워크플로우 맥락

```mermaid
graph LR
    A["/gido:analyze:sync"] --> B{상태?}
    B -->|synced| C["✅ 모두 정상"]
    B -->|ahead| D["스펙 업데이트"]
    B -->|behind| E["기능 구현"]
    B -->|diverged| F["수동 해결"]
    D --> A
    E --> A
    F --> A
```

## 팁

- **정기 확인**: 주간 또는 PR 후 동기화 확인 실행
- **AHEAD 먼저 수정**: 코드 제거보다 스펙 업데이트가 더 쉬움
- **--fix 사용**: 자동 수정은 간단한 경우 처리
- **결정 문서화**: diverge 항목의 경우 문서화 이유
- **추세 추적**: 시간 경과에 따른 동기화 건강 모니터링

## 문제 해결

| 문제 | 해결책 |
|------|--------|
| "항상 ahead" | 개발자가 스펙 업데이트 없이 기능 추가 |
| "항상 behind" | 스펙 변경 없이 구현 |
| "영구적으로 diverged" | 스펙과 코드가 멀어짐, 주요 동기화 필요 |
| "자동 수정 불가" | diverge 항목은 수동 해결 필요 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|------|------|
| 0 | 모두 synced | 조치 필요 없음 |
| 1 | 동기화 문제 발견 | 검토 및 수정 |
| 2 | 스펙을 찾을 수 없음 | 스펙 이름 확인 |
| 3 | 자동 수정 실패 | 수동 수정 필요 |

## 동기화 건강 메트릭

시간 경과에 따른 동기화 건강 추적:

```markdown
## 동기화 건강 추세

| 주 | Synced | Ahead | Behind | Diverged | 점수 |
|----|---------|-------|--------|----------|------|
| W1 | 60% | 20% | 15% | 5% | 60/100 |
| W2 | 75% | 15% | 10% | 0% | 75/100 |
| W3 | 90% | 5% | 5% | 0% | 90/100 |

**추세**: 개선 중 📈

**목표**: 95%+ synced
```

## 헌법 준수

동기화 확인 중 다음을 확인:

| 규칙 | 확인 |
|------|------|
| **K-SPEC-001** | 스펙에 있는 기능만 구현 |
| **K-SPEC-003** | 범위를 목표 티어로 제한 |
| **K-TDD-001** | 구현된 모든 기능에 테스트 존재 |

## 모범 사례

### 1. 스펙 주도 개발

항상 스펙으로 시작:
```bash
# 올바른 워크플로우
gido spec new feature
gido code create feature
gido analyze sync feature  # Synced여야 함
```

### 2. 스펙 먼저 업데이트

기능 추가 시:
```bash
# 올바름: 스펙 먼저 업데이트
gido spec edit user-auth
# 새 요구사항 추가
gido code create user-auth
gido analyze sync user-auth  # Synced
```

### 3. 정기 동기화 확인

동기화 확인 예약:
- 각 PR 병합 후
- 주간 팀 검토
- 릴리스 전

## 동기화 체크리스트

작업 완료로 간주하기 전:
- [ ] 모든 스펙 synced
- [ ] 추가 기능 없음 (K-SPEC-001)
- [ ] 누락된 요구사항 없음
- [ ] diverge 항목 없음
- [ ] 구현된 기능에 테스트 존재
