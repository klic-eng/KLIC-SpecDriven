# MUSE 기억 요약

**생성일**: 2026-02-15 (업데이트됨)
**프로젝트**: GIDO
**분석 파일**: Rust 276개 + React/TypeScript 74개

---

## 진화 임계값 (엄격)

| 기준 | 값 | 설명 |
|------|-----|------|
| **최소 발생 횟수** | 500+ | 패턴이 500회 이상 반복되어야 진화 가능 |
| **최소 신뢰도** | 95%+ | 신뢰도 95% 이상만 진화 가능 |

---

## 학습 통계

| 유형 | 개수 | 평균 신뢰도 | 상태 |
|------|------|-------------|------|
| 직관(Instincts) | 32 | 93% | 활성 |
| 스킬(Skills) | 1 | 98% | 500+ 발생만 |
| 규칙(Rules) | 7 | 94% | - |
| 훅(Hooks) | 1 | 82% | - |

---

## 활성 스킬 (500+ 발생, 95%+ 신뢰도)

### 1. GIDO 경로 패턴 (98%)
**파일**: `.gido/muse/skills/muse:skill:gido-paths.md`
- **발생 횟수**: 627
- **패턴**: `use crate::gido_paths::*`
- **트리거**: lib 모듈 import
- **동작**: 중앙화된 .gido 경로 접근

---

## 분석된 도메인

| 도메인 | 패턴 수 | 진화 준비 |
|--------|---------|-----------|
| 모듈 구성 | 627 | ✅ (gido-paths) |
| 에러 처리 | 215 | ❌ (< 500) |
| API 개발 | 132 | ❌ (< 500) |
| 규정 준수 | 28 | ❌ (< 500) |
| CLI 구조 | 14 | ❌ (< 500) |
| 프론트엔드/React | 74 | ❌ (< 500) |

---

## 직관 요약 (총 32개)

### 높은 발생 빈도 (100+)

| ID | 패턴 | 발생 횟수 | 신뢰도 |
|----|------|-----------|--------|
| instinct_003 | crate_reexport | 627 | 98% ✅ |
| instinct_001 | error_result_type | 197 | 95% |
| instinct_002 | async_api_handler | 132 | 92% |

### 중간 발생 빈도 (10-99)

| ID | 패턴 | 발생 횟수 | 신뢰도 |
|----|------|-----------|--------|
| instinct_016 | react_props_interface | 74 | 98% |
| instinct_017 | tailwind_dark_mode | 74 | 97% |
| instinct_004 | derive_macro | 48 | 97% |
| instinct_008 | derive_macro | 48 | 87% |
| instinct_020 | gido_paths_usage | 45 | 99% |
| instinct_009 | compliance_module | 28 | 95% |
| instinct_014 | module_reexport | 22 | 92% |
| instinct_015 | react_query_hook | 21 | 97% |
| instinct_019 | loading_error_state | 18 | 96% |
| instinct_012 | custom_error_enum | 18 | 94% |
| instinct_010 | enum_as_str_method | 35 | 96% |
| instinct_018 | record_variant_mapping | 15 | 95% |
| instinct_013 | clap_subcommand_enum | 14 | 98% |

### 낮은 발생 빈도 (< 10)

나머지 직관은 10회 미만 발생하여 목록에 포함하지 않음.
전체 내용은 `.gido/muse/instincts.jsonl` 참조.

---

## 삭제된 스킬 (2026-02-15)

사유: 진화 임계값 미달 (500+ 발생, 95%+ 신뢰도)

| 스킬 | 신뢰도 | 발생 횟수 | 사유 |
|------|--------|-----------|------|
| api-handler | 92% | 132 | < 95%, < 500 |
| axum-handler | 92% | - | < 95% |
| code-analyzer | 88% | 11 | < 95%, < 500 |
| dead-code-cleanup | 88% | 6 | < 95%, < 500 |
| hooks-config | 90% | 5 | < 95%, < 500 |
| llm-provider | 90% | - | < 95% |
| trait-analyzer | 88% | 11 | < 95%, < 500 |
| agent-persona | 95% | 9 | < 500 |
| cli-command | 98% | 14 | < 500 |
| compliance-checker | 95% | 28 | < 500 |
| react-query-hook | 97% | 21 | < 500 |
| rust-error-handling | 95% | 197 | < 500 |
| template-processing | 95% | 10 | < 500 |

---

## 다음 진화 후보

새로운 스킬로 진화하려면:
1. 코드베이스에서 500회 이상 발생
2. 95% 이상의 신뢰도

**현재 진행률**:
- `error_result_type`: 197/500 (39%)
- `async_api_handler`: 132/500 (26%)

**권장사항**: 프로젝트가 성장함에 따라 임계값 도달을 위해 코드 분석을 계속 진행.

---

## 명령 이력

```bash
# 임계값 업데이트 (2026-02-15)
# 변경: 3-5 직관 → 500+ 발생
# 변경: 60% 신뢰도 → 95% 신뢰도

# 정리 (2026-02-15)
# 새 임계값 미달 스킬 13개 삭제
# 1개 스킬 유지 (gido-paths)
```
