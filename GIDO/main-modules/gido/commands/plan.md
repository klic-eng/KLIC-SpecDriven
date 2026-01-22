---
name: gido:plan
description: 스펙 기반 구현 계획 수립
arguments:
  - name: feature
    description: 기능명 (예: tag-manager, comment-system)
    required: false
  - name: --phase
    description: 특정 페이즈만 계획
    required: false
---

# /gido:plan - 구현 계획 수립

스펙(기도)을 기반으로 구현 계획을 수립합니다.

## 개요

스펙 문서를 분석하여 TDD 기반 구현 계획을 생성합니다.

## 실행 단계

### 1. 스펙 로드

```bash
.specs/{feature}/requirements.md 로드
```

### 2. 요구사항 분석

- MUST/SHALL 요구사항 우선 식별
- 의존성 관계 파악
- 구현 순서 결정

### 3. 태스크 분해

각 요구사항을 구현 가능한 태스크로 분해:

```markdown
## 태스크 목록

### Phase 1: 기반 구조
- [ ] 1.1 데이터 모델 정의 (MUST)
- [ ] 1.2 API 엔드포인트 스캐폴딩 (MUST)

### Phase 2: 핵심 기능
- [ ] 2.1 로그인 API 구현 (MUST)
- [ ] 2.2 JWT 토큰 생성 (MUST)
- [ ] 2.3 세션 관리 (SHOULD)

### Phase 3: 부가 기능
- [ ] 3.1 로그아웃 (SHOULD)
- [ ] 3.2 토큰 갱신 (MAY)
```

### 4. TDD 사이클 계획

각 태스크에 대해:
1. **RED**: 실패하는 테스트 작성
2. **GREEN**: 테스트 통과하는 최소 코드
3. **REFACTOR**: 코드 품질 개선

### 5. 계획 저장

```
.specs/{feature}/tasks.md 생성/업데이트
```

## 출력 형식

```markdown
## 구현 계획: {feature}

### 개요
- 총 태스크: 8개
- MUST: 5개 | SHOULD: 2개 | MAY: 1개
- 예상 복잡도: 중간

### 의존성 그래프
1.1 → 1.2 → 2.1 → 2.2
              ↓
             2.3 → 3.1

### Phase 1: 기반 구조 (우선순위: 최고)
| ID | 태스크 | 우선순위 | 의존성 |
|----|--------|----------|--------|
| 1.1 | 데이터 모델 정의 | MUST | - |
| 1.2 | API 스캐폴딩 | MUST | 1.1 |

### TDD 전략
- 단위 테스트: Jest/Vitest
- 통합 테스트: Supertest
- 커버리지 목표: 80%
```

## 사용 예시

```bash
# 기본 계획 수립
/gido:plan tag-manager

# 특정 페이즈만 계획
/gido:plan tag-manager --phase 2

# 상세 계획 (의존성 그래프 포함)
/gido:plan comment-system --detailed
```

## 워크플로우 위임

`.gido/plugins.toml` 확인 후 활성 워크플로우로 자동 위임:

```
┌─────────────────┐
│  /gido:plan     │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ plugins.toml    │
│ 설정 확인       │
└────────┬────────┘
         │
    ┌────┴────┬─────────┬──────────┐
    ▼         ▼         ▼          ▼
┌───────┐ ┌───────┐ ┌───────┐ ┌────────┐
│  GSD  │ │  SP   │ │ MoAI  │ │  GIDO  │
│ /gsd: │ │ /sp:  │ │/moai: │ │ (기본) │
│ plan  │ │ plan  │ │ plan  │ │  TDD   │
└───────┘ └───────┘ └───────┘ └────────┘
```

### 위임 로직

**실행 전 확인사항:**

1. `.gido/plugins.toml` 읽기
2. `[workflows]` 섹션에서 활성 워크플로우 확인
3. `[delegation].plan` 오버라이드 확인
4. `meta.primary_workflow`로 우선순위 결정

**위임 매핑:**

| plugins.toml 설정 | 위임 명령어 | 위치 |
|-------------------|------------|------|
| `gsd = true` | `/gsd:plan` | `.gido-dev/sub-modules/workflow/get-shit-done/` |
| `superpowers = true` | `/sp:plan` | `.gido-dev/sub-modules/workflow/superpowers/` |
| `moai = true` | `/moai:plan` | `.gido-dev/sub-modules/workflow/moai-adk/` |
| 모두 false | GIDO 내장 | 이 문서의 "실행 단계" 섹션 |

### 수동 위임 (오버라이드)

특정 워크플로우 직접 호출:
```bash
/gsd:plan feature-name     # GSD 직접 호출
/sp:plan feature-name      # Superpowers 직접 호출
/moai:plan feature-name    # MoAI 직접 호출
```

## 다음 단계

계획 수립 후:
1. `/gido:amen` - TDD 구현 시작
2. `/gido:implement` - 순차적 구현
