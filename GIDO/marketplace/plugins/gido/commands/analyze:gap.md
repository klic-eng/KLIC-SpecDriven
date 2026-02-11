---
name: gido:analyze:gap
description: 스펙 요구사항과 실제 구현 간의 갭을 분석하고 일치율을 계산할 때 사용
cli_command: gido analyze gap [spec]
category: analyze
arguments:
  - name: spec
    description: 분석할 스펙 이름 (생략 시 전체 분석)
    required: false
    type: string
  - name: --output
    description: 분석 결과를 파일로 저장
    required: false
    type: string
  - name: --format
    description: 출력 형식 (markdown, json, html)
    required: false
    type: string
  - name: --detailed
    description: 상세 갭 분석 포함
    required: false
    type: boolean
examples:
  - command: gido analyze gap user-auth
    description: user-auth 스펙과 구현 갭 분석
  - command: gido analyze gap --format json --output gap.json
    description: JSON 형식으로 갭 분석 내보내기
  - command: gido analyze gap user-auth --detailed
    description: 누락된 요구사항 상세 분석
related:
  - gido:analyze:mapping
  - gido:analyze:sync
  - gido:code:create
  - gido:code:review
workflows:
  - name: "갭 분석 워크플로우"
    steps:
      - gido:spec
      - gido:code:create
      - gido:analyze:gap
      - (갭 발견) → gido:code:create 또는 gido:tdd
      - gido:verify
---

# /gido:analyze:gap - 스펙 vs 구현 갭 분석

## 개요

스펙 요구사항과 실제 구현 간의 갭을 분석합니다. 일치율을 계산하고 누락된, 추가된, 또는 부분적으로 구현된 기능을 식별합니다.

**핵심 원칙**: 명시된 것은 구현되어야 합니다. 구현된 것은 명시되어야 합니다.

## 사용 시점

**다음 경우에 사용:**
- 기능 구현 완료 후
- 코드 리뷰 전
- 스펙 준수 검증
- 스프린트 완료 확인
- 레거시 코드 문서화

**다음 경우에는 사용하지 마세요:**
- 테스트 커버리지만 확인 (직접 테스트 러너 사용)
- 스펙이 아직 없음 (먼저 `/gido:spec` 사용)
- 빠른 품질 확인 (대신 `/gido:check:quality` 사용)

## CLI 명령어

```bash
gido analyze gap [spec] [options]
```

## 인자

| 인자 | 타입 | 필수 | 설명 |
|-----|------|------|------|
| `spec` | string | 아니오 | 분석할 스펙 이름 (생략 시 전체 분석) |

## 옵션

| 옵션 | 타입 | 설명 | 기본값 |
|------|------|------|--------|
| `--output` | string | 분석 결과를 파일로 저장 | stdout |
| `--format` | string | 출력 형식: markdown, json, html | markdown |
| `--detailed` | 플래그 | 상세 갭 분석 포함 | false |

## 일치율 기준

| 일치율 | 상태 | 색상 | 조치 |
|--------|------|------|------|
| **90%+** | ✅ 일치 | 녹색 | 완료 |
| **70-89%** | ⚠️ 부분 일치 | 황색 | 개선 권장 |
| **< 70%** | 🔴 불일치 | 적색 | 자동 개선 권장 |

## 갭 카테고리

### 1. 누락된 요구사항

requirements.md에 명시되었지만 구현되지 않음:

```markdown
### 누락: 2개 요구사항

| ID | 요구사항 | 티어 | 상태 |
|----|---------|------|------|
| G-SFR-AUTH-003 | 토큰 갱신 메커니즘 | Core | 미구현 |
| G-SER-API-002 | 로그인 속도 제한 | Core | 미구현 |

**조치**: `/gido:code:create` 또는 `/gido:tdd`로 구현
```

### 2. 추가 기능

구현되었지만 requirements.md에 없음:

```markdown
### 추가: 1개 기능

| 기능 | 위치 | 문제 |
|------|------|------|
| 캐싱 레이어 | src/cache.rs | 스펙에 없음 (G-SPEC-001 위반) |

**조치**: 제거하거나 requirements.md에 추가
```

### 3. 부분적으로 구현됨

요구사항이 부분적으로 충족됨:

```markdown
### 부분: 1개 요구사항

| ID | 요구사항 | 진행률 | 누락 |
|----|---------|--------|------|
| G-SFR-AUTH-002 | 비밀번호 해싱 | 70% | 솔트 없음, 약한 라운드 |

**조치**: 구현 완료
```

## 사용 예시

### 단일 스펙 분석

```bash
gido analyze gap user-auth
```

**출력:**
```markdown
## 갭 분석: user-auth

### 요약
| 메트릭 | 값 |
|--------|-----|
| 스펙 요구사항 | 8 |
| 구현된 요구사항 | 6 |
| 추가 기능 | 1 |
| 일치율 | 75% |
| 상태 | ⚠️ 부분 일치 |

### 갭 분석

#### 누락된 요구사항 (2개)
| ID | 요구사항 | 티어 |
|----|---------|------|
| G-SFR-AUTH-003 | 토큰 갱신 메커니즘 | Core |
| G-SER-API-002 | 로그인 속도 제한 | Core |

#### 추가 기능 (1개)
| 기능 | 위치 |
|------|------|
| 캐싱 레이어 | src/cache.rs |

#### 부분 구현 (0개)
부분 구현 없음.

### 권장사항
1. 누락된 요구사항 구현 (G-SFR-AUTH-003, G-SER-API-002)
2. 캐싱 레이어 제거 또는 스펙에 추가
3. 누락된 기능에 대해 `gido code create user-auth --tier core` 실행
```

### 전체 스펙 분석

```bash
gido analyze gap
```

`.gido/specs/`의 모든 스펙에 대한 갭을 분석합니다.

### 상세 분석

```bash
gido analyze gap user-auth --detailed
```

요구사항별 코드 매핑을 줄별로 포함합니다.

### JSON으로 내보내기

```bash
gido analyze gap user-auth --format json --output gap.json
```

**출력:**
```json
{
  "spec": "user-auth",
  "match_rate": 75,
  "status": "partial",
  "requirements": {
    "total": 8,
    "implemented": 6,
    "missing": 2,
    "partial": 0
  },
  "extra_features": 1,
  "gaps": [
    {
      "id": "G-SFR-AUTH-003",
      "requirement": "토큰 갱신 메커니즘",
      "status": "missing",
      "tier": "core"
    }
  ]
}
```

## 갭 분석 프로세스

### 1. 스펙 로드

```bash
# .gido/specs/{spec}/requirements.md 읽기
```

### 2. 요구사항 파싱

다음 정보로 요구사항 추출:
- 요구사항 ID (G-XXX-YYY-ZZZ)
- 티어 (MVP/Core/Product/RFP)
- 우선순위 (MUST/SHOULD/MAY)

### 3. 코드 스캔

구현에서 다음을 검색:
- 요구사항과 일치하는 함수 이름
- 요구사항을 다루는 테스트 케이스
- 요구사항용 API 엔드포인트
- 요구사항용 데이터 모델

### 4. 일치율 계산

```
일치율 = (구현됨 / 전체) × 100

페널티:
- 누락된 요구사항: -10%
- 추가 기능: -5%
- 부분 구현: -5%
```

### 5. 보고서 생성

실행 가능한 권장사항과 함께 갭 분석을 출력합니다.

## 관련 명령어

| 명령어 | 용도 |
|--------|------|
| `/gido:analyze:mapping` | 스펙-코드 매핑 보기 |
| `/gido:analyze:sync` | 동기화 상태 확인 |
| `/gido:code:create` | 누락된 코드 생성 |
| `/gido:code:review` | 검증 전 리뷰 |

## 워크플로우 맥락

```mermaid
graph LR
    A["/gido:spec"] --> B["/gido:code:create"]
    B --> C["/gido:analyze:gap"]
    C -->|90%+| D["/gido:verify"]
    C -->|<90%| E["갭 수정"]
    E --> B
```

## 팁

- **조기 분석**: 개발 중 갭 확인
- **일치율 90%+**: 검증 전 목표
- **추가 기능**: K-SPEC-001 위반, 제거 또는 문서화
- **누락된 요구사항**: `/gido:code:create`로 구현
- **진행률 추적**: 시간에 따른 일치율 비교

## 문제 해결

| 문제 | 해결책 |
|------|--------|
| "스펙을 찾을 수 없음" | `.gido/specs/{name}/requirements.md` 존재 확인 |
| "코드를 찾을 수 없음" | `src/`에 구현 존재 확인 |
| "낮은 일치율" | 누락된 요구사항 구현 |
| "추가 기능 발견" | 제거하거나 스펙에 추가 |

## 종료 코드

| 코드 | 의미 | 조치 |
|------|------|------|
| 0 | 분석 완료 | 결과 검토 |
| 1 | 스펙을 찾을 수 없음 | 먼저 스펙 생성 |
| 2 | 요구사항을 찾을 수 없음 | 스펙에 요구사항 추가 |
| 3 | 코드를 찾을 수 없음 | 먼저 기능 구현 |

## 갭 해결 전략

### 전략 1: 누락 구현

```bash
# 누락된 요구사항 자동 생성
gido code create user-auth --tier core
```

### 전략 2: 스펙 업데이트

```bash
# 스펙에 추가 기능 추가
gido spec edit user-auth
# 캐싱 레이어용 G-SFR-CACHE-001 추가
```

### 전략 3: 추가 제거

```bash
# 스펙에 없는 기능 제거
# 추가 코드 수동 삭제
```

## 일치율 추적

개선 측정을 위한 시간 경과에 따른 일치율 추적:

```markdown
## 일치율 기록

| 날짜 | user-auth | payment-api | admin-panel | 전체 |
|------|-----------|-------------|-------------|------|
| 2026-02-09 | 75% | 60% | 85% | 73% |
| 2026-02-08 | 70% | 55% | 80% | 68% |
| 2026-02-07 | 65% | 50% | 75% | 63% |

**추세**: 주간 +5% 개선 📈
```

## 헌법 준수

갭 분석 중 다음을 확인:

| 규칙 | 확인 |
|------|------|
| **K-SPEC-001** | 스펙에 있는 기능만 구현 |
| **K-SPEC-003** | 범위를 목표 티어로 제한 |
| **K-TDD-002** | 구현된 기능에 테스트 존재 |
