---
name: gido:analyze:impact
description: 스펙 또는 코드 변경의 영향 범위를 분석하고 영향받는 구성요소를 식별할 때 사용
cli_command: gido analyze impact <target>
category: analyze
arguments:
  - name: target
    description: 분석 대상 (spec:<name> 또는 file:<path>)
    required: true
    type: string
  - name: --simulate
    description: 실제 변경 없는 시뮬레이션 모드
    required: false
    type: boolean
  - name: --reverse
    description: 역분석 (이 대상에 영향을 주는 것)
    required: false
    type: boolean
  - name: --depth
    description: 분석 깊이 레벨 (1-5)
    required: false
    type: number
  - name: --format
    description: 출력 형식 (text, json, mermaid, graphviz)
    required: false
    type: string
examples:
  - command: gido analyze impact spec:user-auth
    description: user-auth 스펙 변경의 영향 분석
  - command: gido analyze impact file:src/auth.rs --reverse
    description: 역분석 - auth.rs에 영향을 주는 것
  - command: gido analyze impact file:src/auth.rs --format mermaid
    description: mermaid 의존성 그래프 생성
related:
  - gido:analyze:mapping
  - gido:analyze:gap
  - gido:analyze:diff
workflows:
  - name: "영향 분석 워크플로우"
    steps:
      - 변경 계획
      - gido:analyze:impact (정방향)
      - gido:analyze:impact (역방향)
      - 영향받는 구성요소 검토
      - 자신감 있게 구현
---

# /gido:analyze:impact - 변경 영향 분석

## 개요

스펙 또는 코드 변경의 영향 범위를 분석합니다. 직접 및 간접적으로 영향받는 구성요소, 테스트, 의존성을 식별합니다.

**핵심 원칙**: 변경하기 전에 알아야 합니다. 영향 분석은 호환성 깨기 변경을 방지합니다.

## 사용 시점

**다음 경우에 사용:**
- 스펙 변경 계획
- 핵심 구성요소 수정
- 리팩토링 전
- 변경 작업량 추정
- 위험 평가

**다음 경우에는 사용하지 마세요:**
- 코드 구조만 보려는 경우 (대신 에디터 사용)
- 범위가 명확한 간단한 버그 수정
- 사소한 변경

## CLI 명령어

```bash
gido analyze impact <target> [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|-----|------|------|------|
| `target` | string | 예 | 대상: `spec:<name>` 또는 `file:<path>` |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--simulate` | 플래그 | 시뮬레이션 모드 (실제 변경 없음) | false |
| `--reverse` | 플래그 | 역분석 (이것에 영향을 주는 것) | false |
| `--depth` | number | 분석 깊이 레벨 (1-5) | 3 |
| `--format` | string | 출력: text, json, mermaid, graphviz | text |

## 영향 범위

### 직접 영향

대상을 직접 참조하는 구성요소:
- 이 함수를 호출하는 함수
- 이 모듈을 가져오는 모듈
- 이 코드를 테스트하는 테스트
- 이 서비스를 사용하는 API 엔드포인트

### 간접 영향

전적으로 영향받는 구성요소:
- 호출자의 호출자
- 하위 의존성
- 종속 기능

### 테스트 영향

변경으로 영향받는 테스트:
- 대상의 단위 테스트
- 대상을 사용하는 통합 테스트
- 대상 기능을 다루는 E2E 테스트

## 사용 예시

### 정방향 분석 (이것이 영향주는 것)

```bash
gido analyze impact spec:user-auth
```

**출력:**
```markdown
## 영향 분석: user-auth

### 직접 영향 (5개 구성요소)

| 구성요소 | 타입 | 위험 | 조치 |
|----------|------|------|------|
| src/api/auth.rs | API 엔드포인트 | 높음 | 토큰 처리 검토 |
| src/middleware/auth.rs | 미들웨어 | 높음 | 인증 체크 업데이트 |
| tests/auth_test.rs | 테스트 | 중간 | 테스트 케이스 업데이트 |
| src/services/user.rs | 서비스 | 중간 | 인증 플로우 확인 |
| web/src/pages/Login.tsx | 프론트엔드 | 낮음 | API 호출 확인 |

### 간접 영향 (3개 구성요소)

| 구성요소 | 경로 | 위험 |
|----------|------|------|
| 결제 플로우 | → api/auth → services/payment | 중간 |
| 관리자 패널 | → middleware/auth → admin/routes | 낮음 |
| 사용자 프로필 | → services/user → api/profile | 낮음 |

### 테스트 영향 (4개 테스트)

| 테스트 | 파일 | 상태 |
|--------|------|------|
| test_login | tests/auth_test.rs:15 | 업데이트 필요 |
| test_token_refresh | tests/auth_test.rs:42 | 업데이트 필요 |
| test_logout | tests/auth_test.rs:67 | 정상 |
| test_auth_middleware | tests/middleware_test.rs:23 | 검토 필요 |

### 예상 작업량
- 높은 위험 변경: 2개
- 중간 위험 변경: 3개
- 업데이트할 테스트: 2개
- **총 작업량**: 약 4시간

### 권장사항
1. 새 토큰 형식을 위해 middleware/auth.rs 업데이트
2. 토큰 갱신 엣지 케이스 테스트 추가
3. 결제 플로우 통합 확인
```

### 역방향 분석 (이것에 영향주는 것)

```bash
gido analyze impact file:src/auth.rs --reverse
```

src/auth.rs가 변경되면 무엇이 깨지는지 보여줍니다.

### 의존성 그래프 (Mermaid)

```bash
gido analyze impact file:src/auth.rs --format mermaid
```

**출력:**
```mermaid
graph TD
    A[src/auth.rs] --> B[src/api/auth.rs]
    A --> C[src/middleware/auth.rs]
    A --> D[src/services/user.rs]
    B --> E[web/src/pages/Login.tsx]
    C --> F[src/routes/admin.rs]
    D --> G[src/services/payment.rs]
```

### 심층 분석

```bash
gido analyze impact spec:user-auth --depth 5
```

5단계 의존성을 분석합니다.

### 시뮬레이션 모드

```bash
gido analyze impact spec:user-auth --simulate
```

변경 없이 영향을 보여줍니다.

## 영향 레벨

| 레벨 | 설명 | 예시 |
|------|------|------|
| **치명적** | 많은 구성요소의 호환성 깨기 변경 | 인증 서비스 API 변경 |
| **높음** | 여러 구성요소에 영향 | 데이터베이스 스키마 변경 |
| **중간** | 일부 구성요소에 영향 | 유틸리티 함수 변경 |
| **낮음** | 최소 영향 | 주석 업데이트, 오타 수정 |

## 위험 평가

### 변경 위험 매트릭스

| 영향 | 가능성 | 위험 | 조치 |
|------|---------|------|------|
| 높음 | 높음 | 치명적 | 차단, 광범위한 테스트 |
| 높음 | 중간 | 높음 | 신중한 검토, 전체 테스트 스위트 |
| 높음 | 낮음 | 중간 | 검토, 대상 테스트 |
| 중간 | 높음 | 중간 | 검토, 대상 테스트 |
| 중간 | 중간 | 낮음 | 검토 |
| 낮음 | 모두 | 낮음 | 표준 프로세스 |

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:analyze:mapping` | 스펙-코드 매핑 보기 |
| `/gido:analyze:gap` | 스펙 vs 구현 확인 |
| `/gido:analyze:diff` | Git 기반 diff 분석 |

## 워크플로우 맥락

```mermaid
graph LR
    A[변경 계획] --> B["/gido:analyze:impact"]
    B --> C{영향 검토}
    C -->|치명적| D[재고려]
    C -->|높음| E[테스트 계획]
    C -->|중간/낮음| F[구현]
    E --> F
    F --> G[테스트 실행]
```

## 팁

- **양방향 분석**: 완전한 그림을 위해 정방향과 역방향 모두 분석
- **깊이 확인**: 높은 깊이 = 더 포괄적이지만 느림
- **테스트 검토**: 항상 테스트 영향 확인
- **작업량 추정**: 영향 수를 시간 추정에 활용
- **의존성 문서화**: 변경 후 문서 업데이트

## 문제 해결

| 문제 | 해결책 |
|------|--------|
| "대상을 찾을 수 없음" | 스펙 이름 또는 파일 경로 확인 |
| "의존성을 찾을 수 없음" | 대상에 의존성이 없을 수 있음 |
| "분석이 너무 느림" | `--depth` 레벨 낮추기 |
| "순환 의존성" | 검토 및 리팩토링 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|------|------|
| 0 | 분석 완료 | 결과 검토 |
| 1 | 대상을 찾을 수 없음 | 대상 형식 확인 |
| 2 | 잘못된 깊이 | 1-5 사용 |
| 3 | 파싱 오류 | 대상 스펙/코드 수정 |

## 영향 분석 체크리스트

변경 전:
- [ ] 정방향 분석 완료
- [ ] 역방향 분석 완료
- [ ] 테스트 영향 평가
- [ ] 작업량 추정
- [ ] 고위험 구성요소 식별
- [ ] 영향받는 영역용 테스트 계획

## 사용 사례

### 사용 사례 1: 스펙 변경 영향

```bash
# 인증에 MFA 추가 계획
gido analyze impact spec:user-auth

# 결과: 8개 구성요소 영향받음 표시
# 결정: 1일 테스트 계획 수립
```

### 사용 사례 2: 리팩토링 영향

```bash
# 인증 서비스 리팩토링
gido analyze impact file:src/auth.rs --reverse

# 결과: auth.rs에 12개 구성요소 종속
# 결정: 기능 브랜치 생성, 광범위한 테스트
```

### 사용 사례 3: 위험 평가

```bash
# 데이터베이스 스키마 변경 전
gido analyze impact spec:database --depth 5

# 결과: 깊이 5에서 25+ 구성요소 영향받음
# 결정: 마이그레이션 윈도우 예약, 롤백 계획 생성
```
