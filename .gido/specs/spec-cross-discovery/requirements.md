---
spec_id: "spec-cross-discovery"
title: "TIDE 기반 스펙 교차 발견"
version: "1.0.0"
tier: "core"
status: "draft"
created: "2026-06-06"
design_ref: "docs/plans/TIDE-SPEC-CROSS-DISCOVERY.md"
---

# TIDE 기반 스펙 교차 발견 요구사항

## 1. 개요

- **목적**: `.gido/specs/` 전체를 대상으로 단일 파일 린터로는 탐지 불가능한 스펙 간 교차 모순을 선제적·반복적으로 발견한다
- **범위**: `gido analyze discover` CLI 명령 신설 — 결정적 선행 탐지 + LLM Thought Template 기반 반복 발견 + veritas 필터
- **비범위**: 기존 `gido check spec`(단일 파일 구조 린트) 동작 변경 없음

> **결정 근거**: 현재 `validate_spec_content`(`src/commands/spec/validate.rs:230`)는 단일 파일 마커만 검사하므로 K-INV-001 정규소스 충돌·요구사항 ID 중복·tier 모순은 탐지 불가 → `docs/plans/TIDE-SPEC-CROSS-DISCOVERY.md` §1 참조

---

## 2. 기능 요구사항

### Phase 0 — 측정 게이트 (LLM 라운드 착수 전 필수)

🟢 **[G-SFR-DISC-000]** MVP — 벤치마크 픽스처
WHEN Phase 0 게이트를 실행하면
시스템은 숨은 충돌(ID 중복·정규소스 충돌·tier 모순)이 심긴 스펙 픽스처셋과 정답 라벨을 **MUST** 보유해야 한다
- `GIDO/tests/fixtures/discover/` 하위에 위치
- 탐지율(recall)·오탐율(false positive rate) 측정 하니스 포함

> **결정**: Phase 0 미통과 시 LLM 라운드(G-SFR-DISC-004) 착수 금지 (K-EVID-005·R4)

---

### Phase 1 — MVP (결정적 선행 패스 + LLM 단일 라운드)

🟢 **[G-SFR-DISC-001]** MVP — 전체 스펙 스캔
WHEN `gido analyze discover`를 실행하면
시스템은 `.gido/specs/` 하위 모든 `requirements.md`를 **MUST** 로드하고 요구사항 ID·데이터 정의·tier를 인덱싱해야 한다

🟢 **[G-SFR-DISC-002]** MVP — 결정적 선행 탐지 (LLM 미사용, 빠른 cheap pre-pass)
WHEN 전체 스펙 인덱스가 생성되면
시스템은 다음 항목을 LLM 없이 결정적으로 **MUST** 탐지해야 한다:
- 동일 요구사항 ID가 둘 이상의 스펙에 존재 (중복 ID)
- 동일 데이터/설정의 정규소스가 복수 스펙에 충돌 값으로 정의 (K-INV-001 위반)

단, `G-COR-CONST-*` 헌법 준수 요구사항은 K-SPEC-004에 따라 모든 스펙에 포함되는 재사용 거버넌스 ID이므로 중복 ID 이슈에서 **MUST NOT** 보고해야 한다.

🟢 **[G-SFR-DISC-003]** MVP — Thought Template 로드
WHEN discover를 시작하면
시스템은 `.gido/plugins/gido/templates/tide/*.md` 파일들을 **MUST** 로드해야 한다
- 각 템플릿은 `name`, `pattern`, `evidence_flow`, `maps_to` 필드를 포함
- 템플릿은 규범(norm)을 재정의하지 않고 `maps_to`로 Constitution 규칙만 참조 (K-INV-001 자기준수)

🟢 **[G-SFR-DISC-004]** MVP — LLM 발견 라운드 (단일 라운드 `k=1`)
WHEN Phase 0 게이트 통과 후 discover를 실행하면
시스템은 Thought Template의 `evidence_flow` + 스펙 인덱스 + 결정적 선행 탐지 결과를 컨텍스트로 주입하여 LLM이 교차 이슈를 **MUST** 발견해야 한다
- `--rounds 1` 기본값 (MVP)
- `ANTHROPIC_API_KEY` 또는 설정된 LLM provider 사용

🟢 **[G-SFR-DISC-005]** MVP — 이슈 리포트 출력
WHEN discover가 완료되면
시스템은 발견된 교차 이슈 목록을 **MUST** 출력해야 한다
- 각 이슈: 템플릿명·관련 스펙 경로·관련 라인·증거·판정(confirmed/discarded) 포함
- AI 생성 표시 포함 (K-LAW_004)

🟢 **[G-COR-CONST-001]** MVP — 헌법 준수
모든 발견 산출물은 **MUST**:
- AI 생성임을 명시 (K-LAW_004)
- 증거를 인용 (K-EVID-007)
- 확신 수준이 제시된 증거 강도를 초과하지 않음 (K-EVID-006)

---

### Phase 2 — Core (반복 루프 + veritas 필터 + 추가 템플릿)

🔵 **[G-SFR-DISC-010]** Core — 반복 발견 루프
WHEN `--rounds N` (N>1)로 실행하면
시스템은 직전 라운드의 발견 결과를 컨텍스트로 주입하여 **SHALL** 새 이슈만 탐색해야 한다
- 빈 라운드 반환 시 자동 종료 (`ΔP^(t) = LLM(D, T, P^(t−1), k)`)
- 라운드별 발견 수 로그 출력

🔵 **[G-SFR-DISC-011]** Core — veritas 적대적 필터
WHEN LLM이 이슈를 발견하면
시스템은 `sponte/veritas_spec.rs` 판정을 통해 **SHALL** confirmed/discarded를 분기해야 한다
- confirmed만 최종 리포트에 포함
- discarded 이유를 별도 표시

🔵 **[G-SFR-DISC-012]** Core — 추가 템플릿
시스템은 다음 교차 이슈 유형의 템플릿을 **SHOULD** 보유해야 한다:
- tier 모순 (스펙 A MVP ↔ 의존 스펙 B RFP)
- 데드라인/승인자 불일치

---

## 3. 비기능 요구사항

🟢 **[G-PER-DISC-001]** MVP — 기본 validate 불변
WHEN `gido check spec`을 실행하면
시스템은 LLM 없이 결정적으로 **MUST** 동작해야 한다 (discover 도입 이후에도 불변)

🔵 **[G-QUR-DISC-001]** Core — 측정 가능성
시스템은 탐지율(recall)과 오탐율을 벤치마크 픽스처 대비 **SHALL** 측정할 수 있어야 한다

---

## 4. 제약

🟢 **[G-COR-DISC-001]** MVP — 분리 강제
`gido analyze discover`는 `gido check spec`과 **MUST** 별도 코드 경로로 구현해야 한다
- 동일 함수/모듈에 혼합 금지

## 5. 시나리오 (GIVEN-WHEN-THEN)

### 시나리오 1 — 결정적 중복 ID 탐지

GIVEN 두 스펙(`auth/requirements.md`, `user/requirements.md`)에 동일한 요구사항 ID `G-SFR-001`이 존재하고
WHEN `gido analyze discover`를 실행하면
THEN 시스템은 ID 충돌 이슈 1건을 LLM 없이 출력해야 한다

### 시나리오 2 — LLM 교차 발견 라운드

GIVEN Thought Template `conflicting-source-of-truth.md`가 로드되고 두 스펙에 동일 설정 키의 값이 다르게 정의되어 있으며 `ANTHROPIC_API_KEY`가 설정되어 있고
WHEN `gido analyze discover`를 실행하면
THEN 시스템은 LLM을 1회 호출하여 추가 교차 이슈를 발견하고 리포트에 AI 생성 표시와 함께 출력해야 한다

### 시나리오 3 — 기존 validate 불변

GIVEN `gido analyze discover`가 설치된 이후에
WHEN `gido check spec auth`를 실행하면
THEN 시스템은 LLM 없이 결정적으로 동작하며 기존과 동일한 결과를 반환해야 한다

---

## 6. 검증 기준

- 픽스처셋(Phase 0) 대비 결정적 탐지율 100%
- LLM 발견이 결정적 탐지 대비 이슈 1건 이상 추가 발견
- `cargo test --lib commands::spec` 전체 통과 (기존 validate 불변)
- 모든 이슈 출력에 AI 생성 표시 포함 (K-LAW_004)

---

## Context

### Current State
- `gido check spec`: 단일 파일 구조 린터 (`src/commands/spec/validate.rs:230`)
- 스펙 간 교차 탐지 기능: 없음

### Dependencies
- `src/llm/`: LLM API 어댑터 (`call_claude()`)
- `src/sponte/veritas_spec.rs`: 적대적 필터 [Core]
- `.gido/plugins/gido/templates/tide/`: Thought Template 파일

### Related Files
- `GIDO/src/commands/spec/validate.rs` — 기존 단일 파일 검증 (변경 금지)
- `GIDO/src/commands/analyze.rs` — `discover` 서브커맨드 추가 대상
- `GIDO/src/cli.rs` — Analyze enum 확장 대상
- `docs/plans/TIDE-SPEC-CROSS-DISCOVERY.md` — 상세 설계 근거

### Implementation Context
- `G-SFR-DISC-*` → `GIDO/src/discover/` (신규 모듈)
- `G-COR-DISC-001` → 분리 강제: `commands/analyze.rs`와 `commands/spec/validate.rs` 혼합 금지

---

## 8. 보안 요구사항 (G-SER)

🟢 **[G-SER-DISC-001]** MVP
WHEN LLM API를 호출하면
시스템은 스펙 내 개인정보(주민번호·계좌번호 등)를 **MUST NOT** LLM에 전송해야 한다 (K-LAW_024/025)

🟢 **[G-COR-DISC-002]** MVP — 템플릿 정규소스 분리
Thought Template(`templates/tide/*.md`)은 Constitution 규칙의 규범 내용을 **MUST NOT** 재정의해야 한다
- `maps_to` 참조만 허용 (K-INV-001 자기준수)

🟢 **[G-SEC-DISC-001]** MVP — API 키 보안
LLM API 키는 `.env` 파일 또는 환경변수로만 **MUST** 관리해야 한다 (K-SEC-001)
