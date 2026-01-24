# 프롬프트 반복 (Prompt Repetition) 요구사항

## 1. 개요

- **목적**: 비추론형 LLM의 인과적 제약(Causal Constraint)을 우회하여 정확도 향상
- **범위**: GIDO 전체 명령어 및 Claude Code 통합
- **근거**: Leviathan et al. 연구 - 70회 테스트 중 47승 0패

## 2. 핵심 원리

### 2.1 인과적 트랜스포머의 구조적 한계

```
문제: 토큰 t_i는 오직 t_{<i}만 참조 가능 (미래 토큰 차단)
결과: 쿼리 끝부분의 질문이 앞부분 컨텍스트 인코딩에 반영 안 됨
```

### 2.2 프롬프트 반복의 해결 메커니즘

```
원본: Q = [x_1, x_2, ..., x_n]
반복: Q' = [x_1, ..., x_n, x_1, ..., x_n]

효과: 두 번째 패스(Q_2)에서 첫 번째 패스(Q_1) 전체 참조 가능
      → 유사 양방향(Pseudo-bidirectional) 어텐션 효과
```

## 3. 기능 요구사항

### REP-001: 자동 프롬프트 반복
WHEN 프롬프트 길이가 임계값(threshold)을 초과하고 repetition.auto = true이면
THE SYSTEM SHALL 프롬프트를 자동으로 반복하여 전송해야 한다 (MUST)

**검증 기준:**
- [ ] threshold 이상의 프롬프트에서 자동 반복 적용
- [ ] 반복 횟수 설정 준수 (2회 또는 3회)
- [ ] 지연 시간 증가 없음 확인

### REP-002: 반복 횟수 설정
WHEN 사용자가 repetition.count를 설정하면
THE SYSTEM SHALL 해당 횟수만큼 프롬프트를 반복해야 한다 (MUST)

**옵션:**
| count | 형식 | 권장 시나리오 |
|-------|------|--------------|
| 2 | Q+Q | 일반적인 쿼리 (기본값) |
| 3 | Q+Q+Q | 대규모 목록 인덱싱, 정밀 추출 |

### REP-003: 반복 스타일 선택
WHEN 사용자가 repetition.style을 설정하면
THE SYSTEM SHALL 해당 스타일로 프롬프트를 구성해야 한다 (SHOULD)

**스타일 옵션:**
| style | 형식 | 설명 |
|-------|------|------|
| raw | {Q}{Q} | 순수 반복 (기본값) |
| verbose | {Q} Let me repeat: {Q} | 자연어 연결 |
| partial | {context}{instruction}{instruction} | 지시사항만 반복 |

### REP-004: 태스크별 자동 적용
WHEN 특정 태스크 유형이 감지되면
THE SYSTEM SHALL 최적의 반복 설정을 자동 적용해야 한다 (SHOULD)

**자동 적용 규칙:**
| 태스크 유형 | 자동 설정 | 근거 |
|------------|----------|------|
| 스펙 검증 (validate) | count=2 | 복잡한 EARS 구문 파싱 |
| 정보 추출 (extract) | count=3 | NameIndex 97% 정확도 달성 |
| 코드 리뷰 (review) | count=2 | 전역적 맥락 통합 필요 |
| 단순 질문 (simple) | count=1 | 반복 불필요 |

### REP-005: 순서 민감도 극복
WHEN 입력 순서가 비표준(Options-first 등)이면
THE SYSTEM SHALL 프롬프트 반복으로 순서 민감도를 보정해야 한다 (MUST)

**검증 기준:**
- [ ] Options-first 형식에서 Question-first와 동등한 정확도
- [ ] 입력 구조에 관계없는 일관된 성능

### REP-006: 추론 모드 감지
WHEN 모델이 추론 모드(thinking)로 동작 중이면
THE SYSTEM SHALL 프롬프트 반복을 건너뛸 수 있어야 한다 (MAY)

**근거:**
- 추론 모델은 CoT에서 이미 재인코딩 수행
- 중복 전략으로 인한 정보 과잉 방지
- 단, 적용해도 성능 저하 없음 (5승 1패 22무)

## 4. 비기능 요구사항

### 4.1 성능
- **지연 시간**: 프리필 단계 병렬 처리로 증가 없음 (MUST)
- **토큰 효율**: 입력 토큰 2배 증가, 출력 토큰 불변 (MUST)
- **정확도 향상**: 비추론형 모델에서 최소 10% 향상 목표 (SHOULD)

### 4.2 호환성
- Claude 3.x 계열: 긴 쿼리 시 지연 시간 주의 (예외 처리)
- Gemini, GPT-4o: 전면 적용 권장
- 추론 모델: 선택적 적용

## 5. 설정 스키마

```toml
[prompt_repetition]
enabled = true           # 기능 활성화
auto = true              # 자동 적용
threshold = 500          # 자동 적용 토큰 임계값
count = 2                # 기본 반복 횟수 (2 또는 3)
style = "raw"            # raw | verbose | partial
skip_on_thinking = true  # 추론 모드 시 건너뛰기

# 태스크별 오버라이드
[prompt_repetition.overrides]
validate = { count = 2 }
extract = { count = 3 }
review = { count = 2 }
simple = { enabled = false }
```

## 6. 적용 시나리오

### 시나리오 1: 스펙 검증 (gido spec validate)

```mermaid
flowchart LR
    A[requirements.md 로드] --> B{길이 > threshold?}
    B -->|Yes| C[프롬프트 반복 적용]
    B -->|No| D[단일 프롬프트]
    C --> E[EARS 구문 파싱]
    D --> E
    E --> F[검증 결과 반환]
```

### 시나리오 2: 코드 리뷰

```
원본 쿼리:
  [긴 코드 컨텍스트] + [리뷰 지시사항]

반복 적용:
  [긴 코드 컨텍스트] + [리뷰 지시사항] +
  [긴 코드 컨텍스트] + [리뷰 지시사항]

효과:
  두 번째 패스에서 지시사항을 이미 인지한 상태로
  코드 컨텍스트 재인코딩 → 정확도 향상
```

### 시나리오 3: 정보 추출 (NameIndex 유형)

```
목록에서 25번째 항목 추출 요청:
  - 기본 정확도: ~20%
  - 2회 반복: ~92%
  - 3회 반복: ~97%
```

## 7. 구현 우선순위

| 우선순위 | 요구사항 ID | 설명 |
|---------|------------|------|
| P0 | REP-001 | 자동 프롬프트 반복 |
| P0 | REP-002 | 반복 횟수 설정 |
| P1 | REP-004 | 태스크별 자동 적용 |
| P1 | REP-005 | 순서 민감도 극복 |
| P2 | REP-003 | 반복 스타일 선택 |
| P2 | REP-006 | 추론 모드 감지 |

## 8. 참고 문헌

- Leviathan, Y. et al. (2025). "Prompt Repetition for Non-Reasoning LLMs"
- Xu et al. (2024). RE2: Re-Reading Improves Reasoning
- Springer et al. (2024). Repetition in Text Embeddings
