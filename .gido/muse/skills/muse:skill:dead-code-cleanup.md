---
name: gido:muse:skill:dead-code-cleanup
description: Rust dead_code 워닝 안전 제거 패턴
category: muse
source: auto
domain: refactoring
confidence: 0.88
occurrences: 6
created_at: "2026-02-15"
updated_at: "2026-02-15"
related:
  - gido:code:fix
  - gido:check:quality
---

# /gido:muse:skill:dead-code-cleanup - Dead Code 정리 패턴

## 개요
Rust 프로젝트에서 dead_code 워닝을 안전하게 해결하는 표준 패턴입니다.

## 사용 시점

**사용 경우:**
- `cargo build` 후 dead_code 워닝 해결
- 코드 리팩토링 시 미사용 코드 정리
- lib/bin 분리 프로젝트의 false positive 워닝 처리

**사용하지 않는 경우:**
- 새 기능 구현 (→ TDD 스킬 사용)
- 아키텍처 변경 (→ planner 에이전트 사용)

## 패턴

### 1. Lib/Bin False Positive 판별

Rust에서 lib crate의 `pub` 아이템이 bin crate에서만 사용되면 lib 빌드 시 dead_code 워닝이 발생합니다.

**판별 방법:**
1. 워닝 대상 함수/타입이 `pub`인지 확인
2. `src/commands/` (bin crate) 에서 사용 여부 grep
3. 사용 중이면 false positive → `#![allow(dead_code)]` 또는 모듈 레벨 `#[allow(dead_code)]`

```rust
// 모듈 최상단에 추가 (bin crate에서 사용되는 pub 아이템이 있는 경우)
// bin crate (commands/) uses these pub items via crate::module_name
#![allow(dead_code)]
```

### 2. 진짜 Dead Code 제거

**안전한 제거 순서:**
1. 미사용 `fn` 제거 (가장 안전)
2. 미사용 `struct` 제거
3. 미사용 `impl` 메서드 제거 (다른 메서드가 호출하는지 확인)
4. 미사용 `enum` variant 제거 (Serialize/Deserialize 영향 확인)

**주의사항:**
- `impl` 블록에서 일부 메서드만 제거 시, 남은 메서드가 제거 대상을 호출하는지 확인
- `Serialize`/`Deserialize` derive가 있는 타입의 필드/variant는 JSON 호환성 확인

### 3. Debug 포맷 대체 패턴

`as_str()` 메서드가 Display 목적으로만 사용될 때, `#[derive(Debug)]`의 `{:?}` 포맷으로 대체 가능:

```rust
// Before: as_str() 메서드 필요
println!("Type: {}", item.category.as_str());

// After: Debug derive 활용
println!("Type: {:?}", item.category);
```

## 체크리스트

- [ ] `cargo build 2>&1 | grep "warning: "` 으로 워닝 목록 수집
- [ ] 각 워닝에 대해 lib/bin false positive 여부 판별
- [ ] false positive → `#![allow(dead_code)]` 추가
- [ ] 진짜 dead code → 안전하게 제거
- [ ] `cargo build` 으로 워닝 0개 확인
- [ ] `cargo test` 으로 기존 테스트 통과 확인

## 신뢰도
88% (pii_filter.rs 정리 6건 기준)
