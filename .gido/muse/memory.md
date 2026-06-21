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

---

## Phase 0 회고 — gido-ux-refactor (2026-05-23)

**범위**: T0-1~T0-7 (브랜치 + shadcn + 5계층 토큰 + 거버넌스 CI)
**Iteration**: 각 build 사이클 1회씩 (T0-3~6, T0-2, T0-7) — 모두 첫 시도 verify PASS
**테스트 증가**: 신규 60건 (tokens 31, button 5, card 4, governance 20)

### 발견 패턴 (Phase 1+에서 재발 가능성 높은 순)

1. **Vite Path Alias Triple-Sync (확률 매우 높음)**
   `@/*` 별칭은 3곳 동시 설정 필요: `vite.config.ts`, `vitest.config.ts`, `tsconfig.app.json`.
   - 증상: 빌드는 통과하지만 vitest는 `Failed to resolve import "@/lib/utils"` 발생
   - 원인: vitest defineConfig는 vite.config의 resolve를 자동 상속하지 않음
   - 학습: 향후 새 path alias 추가 시 3곳 체크리스트 강제. K-INV-001 단일 정규소스 원칙의 도구 한계 케이스.

2. **5계층 토큰 — Component 레이어 색 누수 (확률 높음)**
   Component 레이어가 Primitive 색(`--color-black`)을 직접 참조하면 다크/라이트 테마 전환 시 깨짐.
   - 발견: T0-6 mini-verify 단계의 1건 실패 (29/30)
   - 해결: System 레이어에 `--bg-overlay` 신설 → Component가 그것을 참조
   - 학습: Component/Variant 레이어에서 색 토큰은 **항상 System/Reference 경유**. 사이즈/라디우스/z-index는 Primitive 직접 OK. tokens.test.ts의 정규식이 이 규칙을 강제하므로 향후 회귀 자동 방지됨.

3. **shadcn react-refresh 룰 충돌 (Phase 4에서 재발 확실)**
   shadcn 표준 패턴(`export { Button, buttonVariants }`)이 `react-refresh/only-export-components` 룰을 위반.
   - 현 상태: button.tsx에서 1건. Phase 4 (Tabs/Table/Dialog 등 8개 추가) 시 8배 증가 예상.
   - 권장: `eslint.config.js`에 `src/components/ui/**` 한해 룰 완화 또는 `cva` 별도 파일 분리 컨벤션. Phase 4 진입 전 결정 필요.

4. **GitHub Actions 최소 권한 (확률 중간)**
   기본 작성 시 `pull-requests: write`로 시작 → 실제 필요는 `read`인 경우 다수.
   - 학습: workflow 작성 후 "이 워크플로우가 실제로 PR에 쓰기 작업을 하는가?" 확인 단계 추가.

5. **사전 존재 회귀 판별 패턴 (검증 도구로 활용)**
   `git stash && bun run test && git stash pop` — 실패 테스트가 본 작업 도입인지 base 브랜치 잔재인지 판별.
   - 학습: verify 게이트가 적대적 모드로 동작할 때 이 기법으로 "사전 존재 vs 신규 회귀" 분류. 본 사이클에서 MarkdownRenderer.test.tsx 1건이 사전 존재로 분류됨.

6. **shadcn 수동 스캐폴드 > CLI (에이전트 환경 한정)**
   `bunx shadcn@latest init`은 인터랙티브 프롬프트 발생 → 비대화형 에이전트 환경에서 멈춤.
   - 학습: 에이전트가 shadcn 컴포넌트 추가 시 공식 소스를 수동 복사. components.json + utils.ts + 의존성만 설치하면 동일 결과.

### 반복 이슈
없음 (Phase 0은 첫 Phase).

### Trace Gap (Requirement Coverage MISSING/FAIL)
- G-STR-COMP-003 (표준 컴포넌트 10개) — 의도된 phasing으로 DEFERRED. Phase 4 (T4-1)에서 해소 예정. trace gap 아님.

### Phase 8 머지 직전 잔여 (Should Fix 3건)
1. `button.tsx:63` — react-refresh 룰 (위 패턴 #3 참조)
2. `.github/workflows/token-governance.yml:18` — permissions 강등
3. `MarkdownRenderer.test.tsx` — 사전 존재 실패 (본 리팩토링 무관)

---

## Phase 1 회고 — gido-ux-refactor (2026-05-23)

**범위**: T1-1~T1-5 (라우트 매핑 + 리다이렉트 + 5뷰 라우터 + 사이드바 + App.tsx 위임)
**Iteration**: 1/3 (첫 시도 PASS)
**테스트 증가**: 신규 43건 (redirects 22, AppRouter 11, Sidebar 10) — 누적 131건

### 발견 패턴

1. **NavLink aria-current는 정적 prop만 지원 (확률 높음)**
   react-router-dom v7의 `NavLink`는 `aria-current`를 render function으로 전달 불가. 정적 문자열/boolean만 허용.
   - 증상: TS2322 타입 에러
   - 해결: `NavLink`의 기본 `isActive → aria-current="page"` 자동 동작에 의존. className/style만 render function 사용.
   - 학습: 향후 NavLink + aria-current 커스텀이 필요하면 wrapper 컴포넌트로 격리.

2. **Layout children / Outlet 이중 모드 (확률 중간)**
   v2에서는 `<Layout><AppRouter /></Layout>` (children) 패턴, v1에서는 `<Route element={<Layout />}><Outlet /></Route>` 패턴.
   - 해결: `{children ?? <Outlet />}` — children 우선, 없으면 Outlet.
   - 학습: 레이아웃 전환기에 유용. Phase 6에서 children 전용으로 단순화 가능.

3. **V1_TO_V2 정적/동적 분리 순서 민감 (Phase 1 한정)**
   정적 경로(`/specs/steering`)가 동적 경로(`/specs/:id/:phase`)보다 먼저 와야 올바르게 매칭됨.
   - 증상: `/specs/steering`이 `:id/:phase`에 먼저 매칭
   - 해결: redirects.ts에서 특정 경로를 일반 경로 앞에 배치
   - 학습: React Router v7은 선언 순서대로 매칭. 명시적 경로 > 동적 세그먼트 순서 강제.

4. **react-refresh/only-export-components 지속 (Phase 0에서 이어짐)**
   Layout.tsx에서 `useSidebar` 훅 + `Layout` 컴포넌트 동시 export. Phase 0 패턴 #3과 동일.
   - 상태: Phase 4에서 해소 예정 (useSidebar → hooks/useSidebar.ts 분리)
   - 비고: 버튼은 `button.variants.ts` 분리로 해결됨. 레이아웃은 훅 분리로 해결.

### 반복 이슈
- `Layout.tsx:12` — react-refresh/only-export-components: Phase 0에서 최초 식별, Phase 1에서 지속 (2 Phase 연속). Phase 4 분리 전까지 추적.

### Trace Gap (Requirement Coverage MISSING/FAIL)
없음. Phase 1 verify PASS — 모든 요구사항 AC 충족.

### Phase 0→1 학습 전이 확인
- Phase 0 패턴 #1 (Vite Alias Triple-Sync): Phase 1에서 신규 alias 없어 미발생. Phase 2+에서 라이브러리 추가 시 재주의.
- Phase 0 패턴 #3 (react-refresh): Phase 1에서 Layout.tsx로 확산. Phase 4 일괄 해소 필요.

---

## Phase 2 회고 — gido-ux-refactor (2026-05-23)

**범위**: T2-1~T2-4 (9단계 데이터 모델 + WorkflowStrip 컴포넌트)
**Iteration**: 1/3 (첫 시도 PASS)
**테스트 증가**: 신규 16건 (useWorkflow 8, WorkflowStrip 8) — 누적 147건

### 발견 패턴

1. **role 중복 시 link role 소실 (확률 높음)**
   `<Link role="listitem">`은 implicit `link` role을 덮어씀 → `getByRole("link")`가 작동하지 않음.
   - 증상: 테스트에서 `getAllByRole("link")` 반환 0건
   - 해결: 외부 `<div role="listitem">` + 내부 `<Link>` 분리. link role 유지.
   - 학습: ARIA role은 exclusive. 하나의 요소에 implicit role + explicit role 충돌 시 explicit가 승리. 향후 링크+리스트아이템 조합은 항상 wrapper 분리.

2. **data-testid 분기와 getAllByTestId regex (확률 중간)**
   active 상태 카드에 `stage-card-active`, 비활성에 `stage-card`를 부여하면 `getAllByTestId("stage-card")`는 active 카드를 누락.
   - 해결: `getAllByTestId(/^stage-card/)` 정규식 사용으로 두 testid 모두 매칭.
   - 학습: 상태별 testid 분기 시 조회 패턴도 regex로 통합 필요.

3. **정적 ICON_MAP → lucide 연결 (Phase 3+에서 재사용)**
   아이콘 문자열(데이터 모델) → 컴포넌트 맵핑을 별도 `ICON_MAP` 상수로 분리.
   - 학습: 이 패턴은 Phase 3 KpiCard, Phase 5 ModeToggle 등에서도 동일 구조 재사용 가능.

### 반복 이슈
없음. Phase 2는 Phase 0/1과 무관한 신규 파일만 생성.

### Trace Gap
없음. Phase 2 verify PASS — 모든 요구사항 AC 충족.

### Phase 1→2 학습 전이 확인
- Phase 1 패턴 #1 (NavLink aria-current): Phase 2에서 Link wrapper 분리로 선제 회피. 학습 적용됨.
- Phase 0 패턴 #1 (Vite Alias Triple-Sync): Phase 2에서 @/ alias 사용. 3곳 이미 설정되어 있어 미발생.

---

## Phase 3 회고 — gido-ux-refactor (2026-05-23)

**범위**: T3-1~T3-3 (KpiCard + KPI 8종 데이터 + Overview 레이아웃)
**Iteration**: 1/3 (첫 시도 PASS)
**테스트 증가**: 신규 16건 (KpiCard 7, useKpiData 5, Overview 4) — 누적 163건

### 발견 패턴

1. **플레이스홀더→실제 구현 전환 회귀 (확률 높음)**
   Phase 1 placeholder 페이지의 textContent에 의존하는 테스트는 Phase 3에서 페이지가 실제 컴포넌트를 렌더하면 깨짐.
   - 증상: AppRouter.test.tsx `/overview/i` textContent 매칭 실패
   - 해결: `data-view` 속성 기반으로 전환. 페이지 컨텐츠 변화에 무관.
   - 학습: placeholder 페이지 테스트는 항상 `data-*` 속성 기반으로 작성. textContent 매칭은 내용 확정 후에만 사용.

2. **단위 없는 메트릭의 unit 빈 문자열 (확률 중간)**
   count-type KPI는 `unit: ""`. `toBeTruthy()`로 검사하면 실패.
   - 학습: KPI 메타데이터 검증 시 `toBeDefined()` 사용. truthy는 non-empty string에만.

### 반복 이슈
없음.

### Trace Gap
없음.

---

## Phase 4 회고 — gido-ux-refactor (2026-05-23)

**범위**: T4-1~T4-3 (shadcn 8개 + 색 감지 + AiBadge)
**Iteration**: 1/3 (첫 시도 PASS)
**테스트 증가**: 신규 11건 (no-hardcoded-colors 7, AiBadge 4) — 누적 174건

### 발견 패턴

1. **shadcn react-refresh 예상 이슈 미발생**
   Phase 0에서 "Phase 4에서 8배 증가"로 예상했던 react-refresh 위반은 미발생.
   학습: react-refresh/only-export-components는 function components만 검사. cva variants, types는 해당 없음.

2. **Radix 의존성 사전 설치 필요**
   shadcn 컴포넌트 추가 전 필요한 @radix-ui/* 패키지를 먼저 설치해야 함.
   학습: shadcn 컴포넌트 추가 시 1) Radix 설치 → 2) 파일 복사 순서.

### 반복 이슈
없음.

---

## Phase 5 풀샷 회고 — gido-ux-refactor (2026-05-23)

**범위**: Phase 5A~5F (공유 컴포넌트 7종 + 5뷰 풀샷 재작성)
**Iteration**: 1/3 (모든 Phase 첫 시도 verify PASS)
**테스트 증가**: 260 → 341 (신규 81건) — 29 files changed, +1604/-562

### 발견 패턴 (재발 가능성 높은 순)

1. **recharts ResponsiveContainer jsdom 0-dimension (확률 매우 높음)**
   recharts `ResponsiveContainer`은 jsdom에서 0×0 렌더링. `.recharts-surface`, `.recharts-legend`, `.recharts-pie` 미렌더. 테스트는 wrapper div(`data-testid`)만 검증 가능.
   - 발생: LineChart, BarChart, DonutChart 모든 컴포넌트
   - 학습: recharts 래핑 컴포넌트에 항상 `data-testid` wrapper div 제공. 내부 recharts DOM은 테스트하지 않음.

2. **ReactFlow type-only import 필수 (확률 높음)**
   `Node`, `Edge`는 TypeScript 타입. `verbatimModuleSyntax` 활성 시 반드시 `import type` 사용. 테스트는 통과하지만 **빌드 실패**. rolldown이 빌드 타임에만 검증.
   - 발생: QualityCompliance.tsx (5D), AiEngines.tsx (5E) — 2회 연속
   - 해결: `import ReactFlow from "reactflow"; import type { Node, Edge } from "reactflow"; import { Background, Controls } from "reactflow";`
   - 학습: ReactFlow 사용 시 항상 3줄 분리 import. 테스트로 잡히지 않으므로 build 검증 필수.

3. **ReactFlow ResizeObserver mock (확률 높음)**
   ReactFlow 렌더링 시 `ResizeObserver` 필요. jsdom에 미구현으로 `ReferenceError`. ReactFlow가 항상 화면에 노출되는 풀샷에서만 발생 (탭 내부 숨김 시 미발생).
   - 발생: AiEngines.tsx (항상 노출). QualityCompliance.tsx는 기본 탭에서 ReactFlow 미노출로 우회.
   - 해결: `src/test/setup.ts`에 `global.ResizeObserver` mock 추가 (1회).
   - 학습: ReactFlow 직접 렌더링 컴포넌트 테스트 시 setup.ts에 ResizeObserver mock 필요.

4. **풀샷 뷰 텍스트 중복 — getByText 실패 (확률 높음)**
   풀샷 뷰는 다수 컴포넌트 결합으로 동일 텍스트가 여러 위치에 나타남. "Sponte" (엔진 카드 + 지식그래프), "Completed" (KPI + 테이블), "Team Members" (KPI + 섹션 제목).
   - 해결: `getAllByText().length >= 1` 또는 `within()` 스코프 쿼리.
   - 학습: 풀샷 테스트에서 `getByText` 대신 `getAllByText` 우선 사용.

5. **DataTable generic `T extends Record<string, unknown>` (확률 중간)**
   DataTable 제네릭 제약으로 모든 데이터 인터페이스가 `extends Record<string, unknown>` 필요.
   - 학습: DataTable 데이터 인터페이스 정의 시 항상 `extends Record<string, unknown>` 포함.

6. **keyboard-a11y 테스트 — 구조 변경 시 필수 업데이트 (확률 높음)**
   풀샷 재작성마다 DOM 구조가 변하므로 keyboard-a11y 테스트도 수정 필요. 링크 카드 → DataTable, ReactFlow 추가 링크 등.
   - 학습: 풀샷 재작성 시 keyboard-a11y 테스트를 함께 업데이트하는 것을 기본 워크플로우에 포함.

### 반복 이슈
- ReactFlow type-only import: 5D에서 최초 발견 → 5E에서 재발 (2 Phase 연속). setup 단계에서 자동 검증 불가하므로 build 단계에서 항상 확인 필요.

### Trace Gap
없음. Phase 5A~5F verify PASS — 모든 요구사항 AC 충족.

---

## [2026-06-21] gido:research:deep dogfood — GIDO 자체 감사 패턴

**학습**: gido:research:deep 스킬 첫 실실행(프로젝트 자체 감사). contra→{radix‖astra‖lex} 4에이전트 + 메인 grep 검증. 
**발견 패턴**: 
1. 다관점 에이전트가 거짓 전제 위에 결론 내리는 것을 radix(환원)가 교정 (contra "9vs5 drift" → 실제 두 체계 혼동). → **교차검증 필수, 단일 에이전트 보고 신뢰 금지**.
2. 핵심긴장 = "선언(CRITICAL block) vs 구현(gate 미연결)". 헌법 강제가 빌드/커밋 경로에 wire 안 됨.
3. 내부 감사에선 Search Agent(WebSearch) 대신 메인 직접 grep이 더 빠르고 정확 → **스킬 적응: 주제가 codebase면 툴루프=grep, 외부면 WebSearch**.
**재사용**: phantom skill(gido:hada-*), 7-place drift 2/7, orchestrator 중첩 — 향후 감사 반복 패턴.
