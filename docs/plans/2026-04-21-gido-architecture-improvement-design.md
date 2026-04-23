# GIDO CLI 아키텍처 개선 설계

> harness:plan 분석 결과 — contra/radix/astra/lex/summa 5패턴 종합

**날짜**: 2026-04-21
**상태**: Proposed
**분석 범위**: GIDO/src/ (127K 라인, ~200개 .rs 파일)

---

## 1. 현황 진단

### 1.1 구조 지표

| 지표 | 수치 | 비고 |
|------|------|------|
| 코드 규모 | 127,038 라인, ~200개 `.rs` 파일 | 단일 크레이트 모놀리스 |
| Monster 파일 (1000+ 라인) | 10개 | `graph.rs` 2035L, `autofix.rs` 1323L, `hada.rs` 1314L, `gap.rs` 1228L, `quality.rs` 1041L, `sync.rs` 1036L, `hooks.rs` 1030L, `spec/templates.rs` 1017L, `spec_trust10.rs` 1305L |
| 명령 구조 | 41 flat + 14 subdir | Strangler Fig 진행 중 |
| 에러 타입 | 3종 혼재 | `String` 323곳, `Box<dyn Error>` 26곳, `anyhow` 1곳 |
| Runtime 과다 생성 | 20+ `Runtime::new()` | panic 위험 |
| 테스트 커버리지 | 51% (204/400) | 196개 파일 무테스트 |
| Glob re-export | 5곳 | `pub use init::*`, `hada::*`, `change::*`, `domain::*`, `workflow::*` |

### 1.2 핵심 아키텍처 이슈 (Radix)

#### Issue 1: `commands/` flat+subdir 혼재

- 41개 flat 파일이 14개 서브디렉토리와 공존
- Phase 2 계층적 명령(`code.rs`, `check.rs`, `analyze.rs`)은 기존 flat 모듈 호출하는 얇은 디스패처
- 신규 개발자가 어떤 패턴을 따라야 할지 혼란

#### Issue 2: Glob re-export 네임스페이스 오염

- `commands/mod.rs`에서 `pub use init::*`, `hada::*` 등 glob export
- `project.rs`가 `super::InstallScope`, `super::InitMode` 참조 — glob export에 의존
- glob 제거 시 연쇄 파열 위험

#### Issue 3: main.rs/lib.rs 모듈 divergence

- `main.rs`는 `mod assistant; mod planning; mod reverse; mod utils;` 선언
- `lib.rs`는 `pub mod code_quality; pub mod lacuna; pub mod mapping;` 선언
- 양쪽에 서로 다른 모듈 노출 → 외부 테스트 크레이트에서 일부 모듈 접근 불가

#### Issue 4: `gido_paths.rs` 494라인 path catalog

- 60+ `pub fn` 접근자, `.gido/` 하위 경로마다 함수 추가 필요
- `sanitize_id` 헬퍼가 일부 경로에만 적용 (불일치)

#### Issue 5: `utils.rs` 1,194라인 catch-all

- `TaskSize`, `PdcaLevel`, 템플릿 렌더링, 파일 헬퍼, GIDO 소스 탐색 등 혼재
- 전형적인 "utils" 안티패턴

#### Issue 6: `sponte/` 아키텍처 격리

- 8,572 라인, 32개 파일, 외부에서 의존하는 모듈 없음
- 서브 크레이트 추출 최적 후보

---

## 2. 위험 카탈로그 (Contra)

### HIGH 위험

| # | 위험 | 파일 | 근거 |
|---|------|------|------|
| 1 | Monster 파일 무분할 | `graph.rs` 2035L, `autofix.rs` 1323L 등 10개 | 기능 추가 시 선형 성장, 순환 복잡도 증가 |
| 2 | 3종 에러 타입 혼재 | `main.rs:31-38`, 110개 명령 파일 | `map_string_error`/`map_anyhow_error` 래퍼 16회 반복 |
| 3 | Runtime::new() 20+ 생성 | `hada.rs:133`, `hooks.rs` 6곳, `muse/` 4곳 등 | "Cannot start a runtime from within a runtime" panic 위험 |
| 4 | 요구사항 ID 파서 3중 복제 | `requirement_ids.rs`, `gap.rs:658`, `spec/parse.rs` | 파서 드리프트 시 스펙 준수율 오보고 |

### MEDIUM 위험

| # | 위험 | 파일 | 근거 |
|---|------|------|------|
| 5 | LLM 직접 결합 | `autofix.rs:13`, `web/handlers/llm.rs:14` | `LlmClient` 직접 import, 간접 계층(`LlmExecutor`)과 공존 |
| 6 | 셸 명령 인젝션 | `sponte/orchestrator.rs:38-63`, `hooks/script.rs:45` | `std::process::Command`로 git/shell 실행 |
| 7 | 단일 match dispatch | `main.rs:69-146` | 16개 서브커맨드가 하드코딩 match, 신규 추가 시 3곳 수동 동기화 |

### 실패 시나리오

**시나리오 A — 요구사항 ID 파서 드리프트**:
`requirement_ids.rs` 정규식 업데이트 시 `gap.rs` 파서 누락 → CI에서만 감지 → 로컬에서 스펙 준수율 오보고

**시나리오 B — Runtime Panic in HADA**:
웹 핸들러에서 `run_think_workflow` 호출 시 "Cannot start a runtime from within a runtime" panic. 현재 CLI에서만 호출되나 REST API 추가 시 크래시

**시나리오 C — git reset --hard 데이터 손실**:
`sponte/orchestrator.rs:51` 자동 호출 시 working tree 미저장 변경사항 손실

---

## 3. 규정 준수 현황 (Lex)

| 규칙 | 판정 | 심각도 | 비고 |
|------|------|--------|------|
| K-SEC-001 (비밀금지) | **PASS** | CRITICAL | 모든 API 키 `.env` 외부화 |
| K-LAW_024-030 (PII금지) | **PASS** | ABSOLUTE | 가짜 패턴만 사용 (테스트용) |
| K-SPEC-001 (스펙준수) | **PASS** | CRITICAL | 스펙 외 기능 없음 |
| K-TDD-001/002 (TDD) | **WARNING** | CRITICAL | 49% 파일 무테스트. `autofix.rs`(1323L), `hada.rs`(1314L), `assistant/tools.rs`(1210L) 핵심 모듈 포함 |
| K-SEC-002 (OWASP) | **WARNING** | CRITICAL | `sponte/metric.rs` `bash -c`, `hooks/script.rs` `sh -c`, `qmd_client.rs` Docker exec — 셸 인젝션 벡터 |
| K-QUAL-001 (복잡도<10) | **FAIL** | HIGH | `run_iteration_cycle` CC~25, `run_review` CC~20, `run_think_workflow` CC~15 |

### K-QUAL-001 FAIL 상세

| 함수 | 파일 | 라인 | 추정 CC | 한도 초과 |
|------|------|------|---------|----------|
| `run_iteration_cycle` | `autofix.rs:312-539` | 228L | ~25 | 2.5x |
| `run_review` | `hada.rs:1053-1268` | 215L | ~20 | 2.0x |
| `run_think_workflow` | `hada.rs:104-338` | 234L | ~15 | 1.5x |

### K-SEC-002 WARNING 상세

| 위치 | 패턴 | 위험 |
|------|------|------|
| `sponte/metric.rs:122-123` | `bash -c` + TOML 설정 문자열 | 악의적 TOML → 임의 명령 실행 |
| `hooks/script.rs:45-46` | `sh -c` + 훅 스크립트 | 훅 설정 파일 변조 시 명령 실행 |
| `muse/search/qmd_client.rs:91-93` | Docker exec + 설정 컨테이너명 | 컨테이너명 오용 시 권한 탈출 |

---

## 4. 10X 비전 (Astra)

### 비전 A: Core Crate Extraction + LSP-Native

GIDO를 7개 workspace 크레이트로 분리:

| 크레이트 | 역할 | 현재 위치 |
|----------|------|-----------|
| `gido-core` | `LanguageAnalyzer` trait, `AnalyzerRegistry`, `FileAnalysis` | `analyzers/traits.rs` |
| `gido-spec` | EARS 파서, RFC 2119 검증, TRUST+ 분석기 | `commands/spec/`, `compliance/` |
| `gido-lsp` | tower-lsp 기반 LSP 서버 (이미 420L 존재) | `commands/lsp.rs` |
| `gido-sponte` | 자율 실험 엔진 (8,572L, zero incoming deps) | `sponte/` |
| `gido-web` | Axum 웹 서버 + React 대시보드 | `commands/web/` |
| `gido-muse` | 자기 개선 엔진 | `muse/` |
| `gido-cli` | 얇은 clap 매핑 레이어 | `main.rs`, `cli.rs` |

**창발적 효과**:
- LSP가 `spec_trust10.rs`의 1305L 분석 엔진을 실시간 진단으로 제공 (현재 단절)
- `gido-core` cdylib → Claude Code FFI 직접 호출 (CLI subprocess 대체)
- WASM 타겟으로 웹 대시보드에 스펙 엔진 임베딩

### 비전 B: Streaming Event Pipeline

파일 변경 이벤트 기반 증분 분석:
- `watch.rs` (notify 크레이트) → 이벤트 버스 → `AnalyzerRegistry` + `compliance` + `hooks` 동시 트리거
- 현재 5개 독립 분석 채널을 단일 파이프라인 통합
- **전제조건**: 비전 A의 크레이트 분리 선행 필요

---

## 5. 최종 권장안: 3-Phase 로드맵 (Summa)

### Phase 1: 안정화 (1-2주) — 즉시 착수

> 규정 준수 FAIL/WARNING 해소, 런타임 panic 위험 제거

| 작업 | 우선순위 | 근거 | 예상 공수 |
|------|----------|------|-----------|
| `run_iteration_cycle` CC~25 → 4-5개 서브함수 분할 | P0 | K-QUAL-001 FAIL | 0.5일 |
| `run_review` CC~20 → 서브함수 분할 | P0 | K-QUAL-001 FAIL | 0.5일 |
| `run_think_workflow` CC~15 → 서브함수 분할 | P0 | K-QUAL-001 FAIL | 0.5일 |
| `sponte/metric.rs` `bash -c` → 허용 목록 패턴 | P0 | K-SEC-002 WARNING | 0.5일 |
| `hooks/script.rs` `sh -c` → 매개변수화 실행 | P1 | K-SEC-002 WARNING | 0.5일 |
| 3개 에러 타입 → `anyhow` 단일화 | P1 | Contra Risk #2 | 2일 |
| 20+ `Runtime::new()` → 단일 runtime 전달 | P1 | Contra Risk #3 | 2일 |
| 무테스트 핵심 5개 스모크 테스트 추가 | P1 | K-TDD WARNING | 2일 |

**완료 기준**: K-QUAL-001 PASS, K-SEC-002 PASS, Runtime panic 시나리오 제거

### Phase 2: 구조 정리 (2-3주) — Phase 1 완료 후

> 명령 구조 일관성, 네임스페이스 위생

| 작업 | 근거 | 예상 공수 |
|------|------|-----------|
| Strangler Fig 완료: flat 명령 → subdir 마이그레이션 | Radix Issue #1 | 3일 |
| Glob re-export 제거, 명시적 export 교체 | Radix Issue #2 | 1일 |
| `main.rs`/`lib.rs` 모듈 통합 | Radix Issue #3 | 1일 |
| `utils.rs` 1194L → 기능별 3-4개 모듈 분할 | Radix Issue #5 | 1일 |
| `graph.rs` 2035L → 포맷별 모듈 분할 | Contra Risk #1 | 1일 |
| 요구사항 ID 파서 3중 복제 → 단일 파서 통합 | Contra Risk #4 | 1일 |

**완료 기준**: flat 명령 0개, glob re-export 0개, main/lib 모듈 일치

### Phase 3: 플랫폼화 (4-8주) — 선택적 진행

> CLI → 플랫폼 전환, LSP/CI/WASM 다중 진입점

| 작업 | 근거 | 예상 공수 |
|------|------|-----------|
| `sponte/` → workspace 서브 크레이트 추출 | Radix 옵션 B | 2일 |
| `gido-core` 크레이트: `LanguageAnalyzer` + `AnalyzerRegistry` | Astra 비전 A | 3일 |
| `gido-spec` 크레이트: EARS 파서 + TRUST+ 분석기 | Astra 비전 A | 3일 |
| `gido-lsp` 크레이트: 기존 tower-lsp 서버 활용 | Astra 비전 A | 2일 |
| Streaming 이벤트 파이프라인 (watch + hooks 통합) | Astra 비전 B | 5일 |

**진행 조건**:
- [ ] Phase 1 완료 (FAIL/WARNING 0개)
- [ ] Phase 2 완료 (flat 명령 0개)
- [ ] 외부 소비자 요청 존재 (IDE 플러그인, CI 임베딩, WASM)
- [ ] 크레이트 분리 후 컴파일 시간 30%+ 개선 확인

---

## 6. 숨겨진 가정 (검증 필요)

| 가정 | 위험 | 검증 방법 |
|------|------|-----------|
| `gido_paths.rs` LazyLock 캐시가 프로세스 수명 동안 유효 | `gido project init` 후 캐시 미갱신 | init 실행 후 경로 재조회 테스트 |
| 모든 CLI 명령이 동기 실행 | 20+ Runtime::new() 리소스 경합 | 동시 명령 실행 스트레스 테스트 |
| `spec_trust10.rs`와 `trust10.rs` 독립 유지보수 무해 | 분석 결과 불일치 가능 | 동일 입력에 대한 출력 비교 테스트 |

---

## 7. 참조

- 기존 분석: `docs/plans/2026-04-21-harness-loom-architecture-analysis.md`
- MUSE 마스터 플랜: `docs/plans/GIDO_MUSE_Master_Plan.md`
- Sponte 연구 프레임워크: `docs/plans/2026-04-14-sponte-research-framework.md`
- 헌법 규칙: `.gido/plugins/gido/rules/gido-development.md`, `ai-behavior.md`, `korean-ai-law.md`
