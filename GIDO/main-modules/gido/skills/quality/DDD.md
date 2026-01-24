# DDD (Domain-Driven Development) 사이클

> **ANALYZE → PRESERVE → IMPROVE**

## 개요

DDD는 기존 코드의 동작을 보존하면서 점진적으로 개선하는 개발 방법론입니다. 레거시 코드 리팩토링과 새 기능 추가 모두에 적용됩니다.

---

## 3단계 사이클

### Phase 1: ANALYZE (분석)

**목적:** 변경 전 현재 상태 완전히 이해

```
체크리스트:
□ 기존 코드 동작 파악
□ 테스트 커버리지 확인
□ 의존성 그래프 매핑
□ 잠재적 영향 범위 식별
```

**도구:**
- `/gido:reverse` - 레거시 역추출
- `gido impact <id>` - 영향 분석

### Phase 2: PRESERVE (보존)

**목적:** 기존 동작이 변경되지 않도록 보장

```
체크리스트:
□ 기존 테스트 모두 통과 확인
□ 미커버 코드에 Characterization 테스트 추가
□ 복잡한 출력에 Behavior Snapshot 생성
□ 레퍼런스 동작 문서화
```

**Characterization 테스트:**
```typescript
// 현재 동작을 그대로 캡처
describe('Characterization: processOrder', () => {
  it('현재 동작 스냅샷', () => {
    const result = processOrder(sampleInput);
    expect(result).toMatchSnapshot();  // 현재 동작 기록
  });
});
```

### Phase 3: IMPROVE (개선)

**목적:** 안전하게 점진적 개선

```
체크리스트:
□ 한 번에 하나의 작은 변경
□ 매 변경 후 모든 테스트 실행
□ 실패 시 즉시 롤백
□ 변경 커밋 (원자적 단위)
```

**변경 크기 제한:**

| 크기 | 설명 | 예시 |
|------|------|------|
| small | 단일 함수/메서드 | 변수 이름 변경, 추출 |
| medium | 단일 클래스/파일 | 메서드 이동, 인터페이스 추출 |
| large | 여러 파일 | 모듈 분리, 아키텍처 변경 |

---

## 설정 옵션

```yaml
# quality.yaml
ddd_settings:
  require_existing_tests: true      # 리팩토링 전 테스트 필수
  characterization_tests: true      # 미커버 코드에 특성 테스트
  behavior_snapshots: true          # 복잡한 출력에 스냅샷
  max_transformation_size: small    # 변경 단위 제한
```

---

## 워크플로우 예시

### 레거시 코드 리팩토링

```bash
# 1. ANALYZE
/gido:reverse src/legacy/
# → 기존 동작 문서화

# 2. PRESERVE
/gido:tdd --characterization src/legacy/
# → 특성 테스트 생성

# 3. IMPROVE
/gido:amen SPEC-REFACTOR-001
# → 점진적 리팩토링 실행
```

### 새 기능 추가

```bash
# 1. ANALYZE
/gido:spec analyze auth-feature
# → 영향 범위 분석

# 2. PRESERVE
# 기존 테스트 통과 확인 (CI)

# 3. IMPROVE
/gido:amen auth-feature --tdd
# → TDD로 새 기능 구현
```

---

## TRUST 5와 통합

| TRUST 원칙 | DDD 단계 | 적용 |
|------------|----------|------|
| **Tested** | PRESERVE | Characterization 테스트 |
| **Readable** | IMPROVE | 리팩토링 시 가독성 개선 |
| **Unified** | IMPROVE | 일관된 패턴 적용 |
| **Secured** | ANALYZE | 보안 취약점 식별 |
| **Trackable** | 전체 | 변경 이력 추적 |

---

## Anti-Patterns

### ❌ Big Bang 리팩토링

```
문제: 한 번에 모든 것을 변경
결과: 테스트 실패 시 원인 파악 불가

해결: max_transformation_size: small 사용
```

### ❌ 테스트 없이 리팩토링

```
문제: 기존 동작 보장 불가
결과: 숨겨진 버그 도입

해결: require_existing_tests: true 설정
```

### ❌ 스냅샷 맹신

```
문제: 변경이 의도적인지 버그인지 구분 불가
결과: 무의미한 스냅샷 업데이트

해결: 스냅샷 변경 시 반드시 리뷰
```

---

## 관련 명령어

| 명령어 | 설명 |
|--------|------|
| `/gido:reverse` | ANALYZE - 레거시 역추출 |
| `/gido:tdd` | PRESERVE/IMPROVE - TDD 사이클 |
| `/gido:amen` | IMPROVE - 스펙 기반 구현 |
| `/gido:trust` | 전체 - TRUST 5 검증 |

---

**Version:** 1.0.0
**Source:** MoAI-ADK DDD Cycle
