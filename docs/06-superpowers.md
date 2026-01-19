# 6. Superpowers 통합

## 8.1 TDD (test-driven-development)

```
RED → GREEN → REFACTOR

[RED] 실패하는 테스트 작성
      │
      ▼
[GREEN] 테스트 통과하는 최소 코드
      │
      ▼
[REFACTOR] 코드 정리 (테스트 유지)
```

**Iron Law:**
```
NO PRODUCTION CODE WITHOUT A FAILING TEST FIRST
```

## 8.2 systematic-debugging

```
[Phase 1] Root Cause Investigation
├── 에러 메시지 정독
├── 재현 확인
├── 최근 변경 확인
└── 증거 수집

[Phase 2] Pattern Analysis
├── 작동하는 유사 코드 찾기
├── 참조 구현과 비교
└── 차이점 식별

[Phase 3] Hypothesis and Testing
├── 단일 가설 수립
├── 최소 변경으로 테스트
└── 검증 후 진행

[Phase 4] Implementation
├── 실패하는 테스트 케이스 생성
├── 단일 수정
└── 검증
```

**Iron Law:**
```
NO FIXES WITHOUT ROOT CAUSE INVESTIGATION FIRST
```

### 3회 실패 규칙 (Three Strikes Rule)

```
Fix #1 실패 → Phase 1로 복귀, 새 정보로 재분석
Fix #2 실패 → Phase 1로 복귀, 더 깊이 조사
Fix #3 실패 → ⚠️ STOP! 아키텍처 재검토 필요
```

**3회 이상 실패 시 질문:**

| 질문 | 의미 |
|------|------|
| 이 패턴이 근본적으로 맞는가? | 잘못된 접근법일 수 있음 |
| 관성으로 유지하고 있지 않은가? | 매몰 비용 오류 경계 |
| 아키텍처 리팩토링이 필요한가? | 증상 수정 vs 구조 개선 |

**징후:**
- 각 수정이 다른 곳에서 새 문제를 드러냄
- "대규모 리팩토링이 필요하다"는 수정안
- 공유 상태/결합도 문제가 계속 나타남

→ **Fix #4 시도 전 반드시 사용자와 아키텍처 논의**

## 8.3 2단계 코드 리뷰

```
[Stage 1] Spec Compliance Review
├── 요구사항 충족 여부
├── 누락된 기능 확인
└── 불필요한 기능 제거

          ↓ (통과 시)

[Stage 2] Code Quality Review
├── 코드 품질
├── 테스트 품질
└── 성능/보안
```

## 8.4 subagent-driven-development

```
Controller (메인)
    │
    ├── Task 1 → [Implementer 서브에이전트]
    │               │
    │               ▼
    │           [Spec Reviewer 서브에이전트]
    │               │
    │               ▼
    │           [Code Quality Reviewer 서브에이전트]
    │               │
    │               ▼
    │           완료
    │
    ├── Task 2 → [새로운 서브에이전트]
    │           ...
    │
    └── Task N → ...
```

**장점:** 태스크마다 Fresh Context → 컨텍스트 오염 방지

---

[← Hooks & TRUST](./05-hooks-trust.md) | [목차](../SKILL-DESIGN.md) | [명령어 →](./07-commands.md)
