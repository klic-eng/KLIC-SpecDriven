---
spec_id: "spec-cross-discovery"
version: "1.0.0"
tier: "core"
---

# 구현 태스크 — TIDE 기반 스펙 교차 발견

> 모든 태스크는 TDD (K-TDD-001): 테스트 먼저 → 구현 → 통과 확인
> Phase 0 완료 전 태스크 1.4 착수 금지 (R4 게이트)

---

## Phase 0 — 측정 게이트 (선행 필수)

- [x] **0.1** [G-SFR-DISC-000] 픽스처셋 구축
  - fulfills: AC-000-1
  - 구현: `GIDO/tests/fixtures/discover/{conflict_source,duplicate_id}/`
  - `labels.json` 정답 라벨 포함 (숨긴 이슈 목록)

- [x] **0.2** [G-SFR-DISC-000] 벤치마크 하니스
  - fulfills: AC-000-2
  - 구현: `GIDO/tests/discover_bench.rs`
  - 테스트: `cargo test --test discover_bench` → 탐지율·오탐율 stdout 출력

> ✅ Phase 0 통과 후 Phase 1 태스크 1.4 착수 허용

---

## Phase 1 — MVP

- [x] **1.1** [G-SFR-DISC-003] Thought Template 파서
  - fulfills: AC-003
  - 구현: `GIDO/src/discover/template.rs`
  - 테스트: `#[cfg(test)]` — 유효 템플릿 파싱·필드 누락 에러 케이스

- [x] **1.2** [G-SFR-DISC-001] 전체 스펙 인덱서
  - fulfills: AC-001
  - 구현: `GIDO/src/discover/index.rs`
  - 테스트: 픽스처 스펙 로드 → 인덱스 항목 수 검증

- [x] **1.3** [G-SFR-DISC-002] 결정적 선행 탐지기
  - fulfills: AC-002
  - 구현: `GIDO/src/discover/detect.rs`
  - 테스트: 픽스처셋 대비 탐지율 100% 검증 (LLM 미사용)
  - 테스트: `G-COR-CONST-*` 재사용 거버넌스 ID는 중복 ID false positive에서 제외

- [x] **1.4** [G-SFR-DISC-004] LLM 발견 라운드 (**Phase 0 완료 후 착수**)
  - fulfills: AC-004
  - 구현: `GIDO/src/discover/llm_round.rs` (← `src/llm/` 재사용)
  - 테스트: mock LLM 응답으로 프롬프트 구조·컨텍스트 주입 검증

- [x] **1.5** [G-SFR-DISC-005 + G-COR-CONST-001] 이슈 리포트
  - fulfills: AC-005
  - 구현: `GIDO/src/discover/report.rs`
  - 테스트: AI 생성 표시 포함·JSON 출력 형식 검증

- [x] **1.6** [G-SFR-DISC-001 + G-COR-DISC-001] CLI 배선
  - fulfills: AC-001, AC-PER-001
  - 구현: `GIDO/src/commands/analyze.rs` + `GIDO/src/cli.rs`
  - 테스트: `cargo run -- analyze discover --help` 동작·기존 `check spec` 테스트 전체 통과

- [x] **1.7** [G-SFR-DISC-003 + G-COR-DISC-002] 초기 Thought Template 파일 작성
  - fulfills: AC-003
  - 구현: `GIDO/marketplace/plugins/gido/templates/tide/conflicting-source-of-truth.md`
  - 구현: `GIDO/marketplace/plugins/gido/templates/tide/duplicate-requirement-id.md`
  - `.gido/plugins/gido/templates/tide/` 동기화 (플러그인 규칙 준수)

---

## Phase 2 — Core

- [x] **2.1** [G-SFR-DISC-010] 반복 라운드 루프
  - fulfills: AC-010
  - 구현: `GIDO/src/discover/loop_runner.rs` (sponte 인프라 참조)
  - 테스트: prior findings 주입·빈 라운드 조기 종료 검증

- [x] **2.2** [G-SFR-DISC-011] veritas 적대적 필터 연동
  - fulfills: AC-011
  - 구현: `GIDO/src/discover/filter.rs` (← `src/sponte/veritas_spec.rs`)
  - 테스트: confirmed/discarded 분기·discard 사유 출력 검증

- [x] **2.3** [G-SFR-DISC-012] 추가 템플릿 작성
  - fulfills: AC-012
  - 구현: `GIDO/marketplace/plugins/gido/templates/tide/tier-inconsistency.md`
  - 구현: `GIDO/marketplace/plugins/gido/templates/tide/deadline-mismatch.md`
  - `.gido/plugins/gido/templates/tide/` 동기화
