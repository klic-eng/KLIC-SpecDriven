---
name: gido:plan
description: 티어 기반 구현 계획 수립 (MVP → Core → Product → RFP)
arguments:
  - name: feature
    description: 기능명 (예: post-editor)
    required: false
  - name: --tier
    description: 특정 티어만 계획 (mvp, core, product, rfp)
    required: false
---

# /gido:plan - 티어 기반 구현 계획

스펙의 티어(MVP/Core/Product/RFP)에 맞춰 구현 계획을 수립합니다.

## 티어 시스템

| 아이콘 | 티어 | 의미 | 구현 우선순위 |
|--------|------|------|--------------|
| ✅ | MVP | 최소 기능, 필수 구현 | 1순위 (즉시) |
| 🔵 | Core | 핵심 기능, 1차 출시 | 2순위 (MVP 완료 후) |
| 🟡 | Product | 제품 기능, 차후 추가 | 3순위 (Core 완료 후) |
| 🔴 | RFP | 제안서 수준, 미래 계획 | 4순위 (검토 후 결정) |

## 실행 단계

### 1. 스펙 로드 및 티어 분류

```bash
.gido/specs/{feature}/requirements.md 로드
```

```markdown
### 티어별 요구사항 분류

✅ MVP (필수 구현)
- G-SFR-001: 사용자 로그인 (MUST)
- G-SFR-002: 콘텐츠 저장 (MUST)

🔵 Core (1차 출시)
- G-SFR-003: 마크다운 파싱 (SHOULD)
- G-SFR-004: 자동 저장 (SHOULD)

🟡 Product (차후 추가)
- G-SFR-005: 버전 히스토리 (SHOULD)

🔴 RFP (미래 계획)
- G-SFR-006: 협업 편집 (MAY)
```

### 2. 티어별 태스크 분해

```markdown
## Phase 1: MVP (✅)

### 1.1 데이터 모델 정의 (MUST)
- 사용자 스키마
- 콘텐츠 스키마

### 1.2 API 스캐폴딩 (MUST)
- 인증 엔드포인트
- 콘텐츠 CRUD

### 1.3 로그인 구현 (MUST)
- JWT 토큰 발급
- 세션 관리

---

## Phase 2: Core (🔵)

### 2.1 마크다운 파싱 (SHOULD)
- marked 라이브러리 연동
- XSS 방지

### 2.2 자동 저장 (SHOULD)
- 디바운스 처리
- 로컬 스토리지 연동
```

### 3. TDD 사이클 계획

각 태스크에 대해:
1. RED: 실패하는 테스트 작성
2. GREEN: 테스트 통과하는 최소 코드
3. REFACTOR: 코드 품질 개선

## 출력 형식

```markdown
## 구현 계획: post-editor

### 티어별 현황
| 티어 | 요구사항 | 태스크 | 예상 복잡도 |
|------|----------|--------|------------|
| ✅ MVP | 3개 | 5개 | 중간 |
| 🔵 Core | 2개 | 4개 | 낮음 |
| 🟡 Product | 1개 | 2개 | 높음 |
| 🔴 RFP | 1개 | - | 미정 |

### 구현 순서
```
Phase 1 (MVP)     Phase 2 (Core)    Phase 3 (Product)
1.1 → 1.2 → 1.3 → 2.1 → 2.2 → ... → 3.1 → 3.2
```

### Phase 1: MVP (✅) - 우선 구현
| ID | 태스크 | 우선순위 | 의존성 |
|----|--------|----------|--------|
| 1.1 | 데이터 모델 정의 | MUST | - |
| 1.2 | API 스캐폴딩 | MUST | 1.1 |
| 1.3 | 로그인 구현 | MUST | 1.2 |

### Phase 2: Core (🔵) - MVP 완료 후
| ID | 태스크 | 우선순위 | 의존성 |
|----|--------|----------|--------|
| 2.1 | 마크다운 파싱 | SHOULD | 1.3 |
| 2.2 | 자동 저장 | SHOULD | 1.3 |

### 리스크
- 외부 API 의존성
- 성능 병목 가능성
```

## 사용 예시

```bash
# 전체 계획 (MVP → Core → Product → RFP)
/gido:plan post-editor

# MVP만 계획
/gido:plan post-editor --tier mvp

# Core까지만 계획
/gido:plan post-editor --tier core
```

## 다음 단계

1. `/gido:spec` - 스펙 작성 (미작성 시)
2. `/gido:amen` - MVP TDD 구현 시작
