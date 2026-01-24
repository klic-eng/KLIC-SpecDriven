---
name: quality-ddd
description: DDD 사이클 실행. ANALYZE → PRESERVE → IMPROVE 리팩토링 워크플로우.
disable-model-invocation: true
argument-hint: "[directory]"
---

# GIDO Quality DDD - DDD 사이클

ANALYZE → PRESERVE → IMPROVE 사이클 기반 리팩토링을 수행합니다.

## 사용법

```
/gido:quality-ddd src/legacy/    # 레거시 코드 DDD
/gido:quality-ddd --characterize # 특성 테스트 생성
```

## DDD 3단계 사이클

### Phase 1: ANALYZE (분석)

```
체크리스트:
□ 기존 코드 동작 파악
□ 테스트 커버리지 확인
□ 의존성 그래프 매핑
□ 잠재적 영향 범위 식별
```

### Phase 2: PRESERVE (보존)

```
체크리스트:
□ 기존 테스트 모두 통과 확인
□ 미커버 코드에 Characterization 테스트 추가
□ 복잡한 출력에 Behavior Snapshot 생성
□ 레퍼런스 동작 문서화
```

**Characterization 테스트 예시:**

```typescript
describe('Characterization: processOrder', () => {
  it('현재 동작 스냅샷', () => {
    const result = processOrder(sampleInput);
    expect(result).toMatchSnapshot();
  });
});
```

### Phase 3: IMPROVE (개선)

```
체크리스트:
□ 한 번에 하나의 작은 변경
□ 매 변경 후 모든 테스트 실행
□ 실패 시 즉시 롤백
□ 변경 커밋 (원자적 단위)
```

## 변경 크기 제한

| 크기 | 범위 | 예시 |
|------|------|------|
| small | 단일 함수 | 변수 이름 변경 |
| medium | 단일 파일 | 메서드 추출 |
| large | 여러 파일 | 모듈 분리 |

## 참조

- [quality/DDD.md](../quality/DDD.md)
