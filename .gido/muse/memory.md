# MUSE 기억 요약

**생성일**: 2026-02-15 (업데이트됨: 2026-05-18)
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
| 직관(Instincts) | 41 | 93% | 활성 |
| 스킬(Skills) | 1 | 98% | 500+ 발생만 |
| 규칙(Rules) | 9 | 93% | - |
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

## 신규 직관 (2026-04-20)

| ID | 패턴 | 발생 수 | 신뢰도 | 도메인 |
|----|------|---------|--------|--------|
| instinct_038 | category_based_llm_routing | 3 파일 | 95% | llm |
| instinct_039 | sse_enum_tagged_events | 2 파일 | 90% | web/sse |
| instinct_040 | memvid_scope_index_dual_lock | 1 파일 | 85% | muse/storage |
| instinct_041 | lazy_react_page_suspense | 1 파일 | 90% | frontend |

### instinct_038: DelegationCategory 기반 LLM 라우팅
`TaskTier` deprecated → `DelegationCategory` (Ultrabrain/VisualEngineering/Artistry/Writing/Quick). 의미론적 위임 + LRU 캐시 64엔트리 + 토큰 추정(문자 수 기반). `router.rs` → `executor.rs` → `llm.rs` 일관 적용. **규칙 G-LLM-001 생성됨.**

### instinct_039: SSE 이벤트 열거형 직렬화
`#[serde(tag = "type", content = "data")]` 패턴으로 다형 SSE 이벤트 직렬화. `SseEvent::{Status, Chunk, File, Error, Done}`. PII 필터 K-LAW 통합 (ABSOLUTE → 즉시 차단, CRITICAL → 경고). **규칙 G-SSE-001 생성됨.**

### instinct_040: Memvid 이중 잠금 프로토콜
`MuseStore` = Memvid + `ScopeIndex`. 잠금 순서: `inner` 먼저, `scope_index` 두 번째 (데드락 방지). URI 접두사 O(1) 조회. 검색 모드: snippet vs complete payload.

### instinct_041: React lazy() + Suspense 코드 스플리팅
보호 라우트 `ProtectedLayout` HOC. 로그인 페이지만 즉시 로드. 나머지 `lazy()` + `<Suspense fallback={<PageLoading/>}>`. 신규 `Guide.tsx` (13탭 참조 문서) = 삭제된 `GidoAssistant.tsx` 대체.

### 아키텍처 전환 기록
`assistant.rs` + `GidoAssistant.tsx` **삭제** (2026-04-19). 세션 관리 기반 챗 인터페이스 → 가이드 참조 문서 + 직접 LLM 라우팅으로 전환.

---

## TRUST+ 10 항목 분석 패턴 (2026-04-18)

### 핵심 패턴

| ID | 패턴 | 발생 수 | 신뢰도 | 도메인 |
|----|------|---------|--------|--------|
| instinct_033 | 100pt_sub_criteria_accumulator | 10/10 함수 | 100% | spec_trust10 |
| instinct_034 | tiered_threshold_scoring | 9/10 함수 | 90% | spec_trust10 |
| instinct_035 | bilingual_keyword_detection | 9/10 함수 | 90% | spec_trust10 |
| instinct_036 | regex_inline_compilation | 50+ | 95% | spec_trust10 |
| instinct_037 | type_triangulation | 3 파일 | 100% | frontend |

### 발견된 기술 부채

1. **G-XXX regex 불일치**: Rust는 `G-[A-Z]{2,5}(-[A-Z]+)*-\d{3}`, 프론트엔드는 4가지 변형 사용 → 공유 상수 필요
2. **TRUST5→10 잔여**: `spec.ts`에 구버전 타입, `spec_trust10.rs`에 TRUST 5 주석 잔존
3. **수동 필드 매핑**: Analyzer→Handler→JSON→Frontend 4단계에서 각각 field-by-field 수동 매핑 → `impl Add` 또는 derive 기반 자동화 가능

### TRUST+ 10 항목별 점수 구조

| 항목 | 세부 항목 수 | 만점 | 키 패턴 |
|------|-------------|------|---------|
| Traceability | 6 | 100 | RTM 행 수, ID→설계/태스크 연결 |
| Tested | 8 | 100 | 인수조건, 체크리스트, Gherkin |
| Rapid | 4 | 100 | Sprint/Phase, 마일스톤, 리스크 |
| Readable | 7 | 100 | EARS, RFC2119, 티어, ID |
| User-centric | 4 | 100 | User Story, 역할, 시나리오 |
| Unified | 6 | 100 | 파일 존재, frontmatter, 준수율 |
| Standard | 4 | 100 | 기술스택, 컨벤션, 표준, 품질게이트 |
| Secured | 4 | 100 | G-SER-*, 카테고리 다양성, PII, 보안테스트 |
| Test-driven | 4 | 100 | TDD 워크플로우, 계층, 커버리지, 매핑 |
| Trackable | 6 | 100 | ID 체계, 상태추적, task-req 연결, 진행률 |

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

### FDE Template-Backed Output + Contract Propagation

**Date**: 2026-05-07 22:53
**Tags**: FDE, templates, contract-propagation, verification-symmetry, plugin-architecture
**Priority**: High

FDE separate 문서 표준화에서는 재사용 산출물을 `templates/`에 실제 markdown skeleton으로 두고, `agents/`는 그 템플릿을 채우는 규칙만 가지게 하는 구조가 안정적이다. 새 산출물 계약은 한 파일에만 두지 말고 brainstorm → generate → designer → verify까지 같은 의미로 전파해야 하며, verify는 generate가 강제한 구조를 같은 축으로 확인해야 한다. 즉 재사용 산출물은 `templates/`, 행동 규칙은 `agents/`, 워크플로 계약은 `commands/references/`에 두고, 검증은 존재 여부를 넘어 최소 heading 구조까지 대칭적으로 확인한다.

**Occurrences**: 1
**Confidence**: 93%
**Source**: Session analysis

---

---

## Harness 아키텍처 패턴 (2026-05-18)

**Git 커밋 범위**: 2026-04-20 이후 20개 커밋 분석
**변경 규모**: 245개 파일, +4940 / -773

### 신규 직관 (instinct_042~048)

| ID | 패턴 | 발생 수 | 신뢰도 | 도메인 |
|----|------|---------|--------|--------|
| instinct_042 | harness_continuous_execution | 6 에이전트 | 100% | harness |
| instinct_043 | phase_gate_task_unlock | 4 에이전트 | 98% | harness |
| instinct_044 | agent_task_dispatch_specialist | 7 에이전트 | 97% | harness |
| instinct_045 | phase_3_5_logic_review_loop | 1 파이프라인 | 93% | harness |
| instinct_046 | pocock_specify_plan_triple | 3 커맨드 | 95% | spec |
| instinct_047 | css_framework_decision_chain | 3 커맨드 | 90% | fde |
| instinct_048 | logic_consistency_bulk_audit | 반복 패턴 | 92% | harness |

---

### instinct_042: Harness 연속 실행 강제 (100%)
harness 에이전트는 사용자 확인 없이 다음 단계로 자동 진행해야 한다. coord/build/plan/verify 모두 출력 후 즉시 다음 에이전트를 Task()로 디스패치한다. "완료 후 사용자에게 보고하고 종료"는 금지 패턴. **규칙 K-HARNESS-001: 에이전트는 멈추지 않는다.**

**발생 배경**: `acd0df5` — coord/entry에 "연속 실행 강제 지시" 추가. `53242d7` — 6개 커맨드 파일 흐름 단절 수정.

---

### instinct_043: Phase Gate → tasks.md ✅ 해제 패턴 (98%)
verify PASS 시 tasks.md의 현재 Phase 항목을 ✅로 마킹해야 다음 Phase가 해제된다. coord/build/implement 모두 이전 Phase 미완료 시 차단. 구조: `Phase N 진행 중 → verify PASS → tasks.md ✅ → Phase N+1 해제`. **규칙 K-HARNESS-002: Phase Gate는 tasks.md 상태로 관리한다.**

**발생 배경**: `3d9d2e8`, `61a451e` — Phase Gate 강제 적용 / Phase Complete Gate.

---

### instinct_044: 전문 에이전트 Task() 디스패치 패턴 (97%)
harness 에이전트는 직접 구현/분석/검증을 수행하지 않는다. 전문 에이전트를 Task()로 호출한다.

```
harness-build → Task(corpus)    # TDD 구현
harness-plan  → Task(contra)    # 위험 분석
              → Task(radix‖astra‖lex)  # 병렬 설계
              → Task(summa)     # 설계 수렴
harness-verify → Task(veritas)  # 검증 판정
harness-review → Task(ratio)    # 패턴 분석
Phase 3.5      → Task(ratio)    # 논리 검토 (Iterative Review Mode)
```

**규칙 K-HARNESS-003: harness는 오케스트레이터, 직접 실행자가 아니다.**

**발생 배경**: `2841bcc` — harness 에이전트들이 전문 에이전트를 Task()로 디스패치하도록 수정.

---

### instinct_045: Phase 3.5 논리 검토 루프 (93%)
build → verify 사이에 Phase 3.5가 존재한다. `Task(ratio, mode=Iterative Review)` 호출. ratio는 변경 파일을 스펙과 대조하여 논리적 불일치를 탐지한다. 최대 5회 반복. 이슈 발견 시 즉시 수정(사용자 확인 없음). 종료 조건: `CLEAR TO IMPLEMENT` 또는 `STUCK`. 자동 테스트가 잡지 못하는 논리 오류(엣지 케이스, 상태 불변성)를 사전 검출하는 것이 목적.

**발생 배경**: `b043845`, `daf072b` — Phase 3.5 추가 및 ratio 디스패치 교체.

---

### instinct_046: Pocock Specify/Plan 3요소 (95%)
새 기능 명세에는 반드시 3가지 구조가 포함되어야 한다:
1. **완료 기준** (Done Criteria): 검증 가능한 완료 조건
2. **가정 공개** (Assumptions Declared): 설계 시 세운 가정 명시
3. **위험 요소** (Risk Factors): 구현 리스크 + 검증 포인트

harness:plan의 summa 출력에서 이 3가지를 추출하여 coord가 build/verify에 전달한다. **spec:new Q17(완료기준)·Q18(가정) 필수 질문으로 등재됨.**

**발생 배경**: `8bdb430` — Pocock Specify/Plan 구조 반영.

---

### instinct_047: CSS 프레임워크 결정 체인 (90%)
UI 개발 시 CSS 프레임워크 결정이 spec 작성 단계(Q9-CSS)에서 이루어져야 하며, 이 결정이 harness:ux 브레인스톰 → design.md까지 일관되게 전파되어야 한다. 브레인스톰 단계에서 UI 주제 감지 시 CSS 프레임워크 결정을 강제(mandatory). design.md에는 결정 근거와 대안 기록 형식 표준화 필수.

**발생 배경**: `8e37384`, `5d8067c`, `e6895a8` — CSS chain 구축 및 인터페이스 오류 수정.

---

### instinct_048: 논리 정합성 대량 감사 패턴 (92%)
하나의 기능 추가(예: Phase 3.5) 후에는 전체 harness/에이전트/스킬 파일에 대한 논리 정합성 감사가 필요하다. 한 번의 감사 세션에서 72건(d1d5af9), 20건(207a117), 9건(77a9bde)의 수정이 발생한 전례. 패턴: "기능 추가 → 전체 파이프라인 감사 → 정합성 수정". **규칙 K-HARNESS-004: 에이전트 파이프라인 변경 후 전체 논리 감사를 실행한다.**

---

## 학습 통계 (업데이트됨: 2026-05-18)

| 유형 | 개수 | 평균 신뢰도 | 상태 |
|------|------|-------------|------|
| 직관(Instincts) | 48 (+7) | 94% | 활성 |
| 스킬(Skills) | 1 | 98% | 500+ 발생만 |
| 규칙(Rules) | 13 (+4) | 94% | - |
| 훅(Hooks) | 1 | 82% | - |

---

## 명령 이력

```bash
# 임계값 업데이트 (2026-02-15)
# 변경: 3-5 직관 → 500+ 발생
# 변경: 60% 신뢰도 → 95% 신뢰도

# 정리 (2026-02-15)
# 새 임계값 미달 스킬 13개 삭제
# 1개 스킬 유지 (gido-paths)

# 분석 업데이트 (2026-05-18)
# instinct_042~048 추가 (harness 아키텍처 패턴)
# 규칙 K-HARNESS-001~004 생성
# 학습 통계 갱신
```
