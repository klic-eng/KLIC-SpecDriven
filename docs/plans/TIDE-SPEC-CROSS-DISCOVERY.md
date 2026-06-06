# TIDE 기반 스펙 교차 발견 (Proactive Multi-Problem Discovery) 설계 초안

- **작성일**: 2026-06-06
- **상태**: 설계 제안 (승인 대기)
- **범위**: 신규 발견 모드 `gido analyze discover` — `.gido/specs/` 전체를 대상으로 한 선제적·반복적 교차 문제 발견
- **비범위**: 기존 `gido check spec` / `validate_spec_content`(단일 파일 구조 린트)의 동작 변경, 코드 레벨 버그 탐지(별도 `gido harness`)
- **출처 자료**: TIDE — Template-guided Iterative Discovery and rEsolution (KAIST), https://jkf87.github.io/2026-06-06-tide-proactive-multi-problem-discovery

> ⚠️ AI 생성 문서 (K-LAW_004). 본 설계의 진단은 GIDO 소스 정적 분석 + 외부 자료(TIDE) 기반이며, 라이브 PoC는 미수행. TIDE 성능 수치는 원저자 주장(1차 검증 미수행, K-EVID 출처 구분).

---

## 1. 문제 정의 (BLUF)

**현재 GIDO 스펙 검증은 "단일 파일 구조 린터"이고, 스펙 간 모순은 구조적으로 탐지 불가능하다.** `validate_spec_content`(`GIDO/src/commands/spec/validate.rs:230`)는 **한 파일** 내부에서 EARS/RFC2119/GIVEN-WHEN-THEN 등 마커의 존재·부재만 정규식으로 확인하고 감점한다. 따라서 다음 부류의 결함은 **검증을 100점으로 통과하면서도 그대로 남는다**:

- 동일 요구사항 ID가 두 스펙에 중복 정의
- 같은 데이터/설정의 정규소스가 복수 스펙에 충돌 값으로 존재 (K-INV-001 위반인데 파일 단위라 미탐지)
- tier 모순 (스펙 A는 MVP, 의존 스펙 B는 RFP)
- 데드라인/승인자/제약의 스펙 간 불일치

TIDE는 정확히 이 빈틈 — **사용자가 명시적으로 묻지 않은, 여러 산출물에 흩어진 상호연결 문제의 선제 발견** — 을 표적으로 한다. 그러나 이는 현재 검증 로직의 보강이 아니라 **성격이 정반대인 별도 모드**다 (아래 §2 대조표).

---

## 2. 증거 (관측) — 현재 검증의 성격

| 축 | 현재 `gido check spec` | TIDE | 출처 |
|---|---|---|---|
| 대상 | **단일 스펙 1개** | 여러 산출물 교차 | `validate.rs:230` `validate_spec_content(content, strict)` |
| 방식 | 구조 마커 정규식 (`contains("WHEN")`, `RFC_2119_KEYWORDS`) | LLM 반복 추론 | `validate.rs:237-353` |
| 시점 | **반응형** (파일 지정 필요) | **선제형** (안 물어본 문제 발굴) | `validate.rs:77` `handle_validate(name, strict)` |
| 패스 | **단일 패스**, 감점식 채점 | **반복 라운드** (`ΔP^(t)=LLM(D,T,P^(t−1),k)`), 빈 라운드 종료 | TIDE 원문 |
| 사각지대 | 스펙 A↔B 충돌·ID 중복·tier 모순 | (이것이 TIDE 표적) | — |

**결론**: 현재 검증은 "이 파일이 양식을 갖췄나"를, TIDE는 "스펙 전체에 숨은 모순이 몇 개인가"를 본다. 레이어가 다르므로 **같은 코드 경로에 섞지 않는다.**

---

## 3. 핵심 인사이트 — TIDE 3요소가 이미 GIDO에 존재

TIDE는 신규 발명이 아니라 **기존 GIDO 서브시스템의 재조합**에 가깝다. 이 점이 도입 타당성의 근거다.

| TIDE 요소 | GIDO 기존 자산 | 빠진 조각 |
|---|---|---|
| **Thought Template** (`name`+`pattern`+`evidence_flow`) | Constitution 규칙 `K-INV-*`/`K-SPEC-*`/`K-LAW_*` (이미 `name`+`pattern` 보유) | **`evidence_flow`** — 규칙은 "무엇이 위반"만 말하고 "①②③ 신호 추적 절차"가 없음 |
| **Iterative Discovery** 루프 | `sponte/` (NEVER-STOP 실험 루프, `track.rs`, `orchestrator.rs`) | 스펙-문제 발견용 루프 본체 |
| **교차 스캔 기판** | **Copula** 지식 그래프 (`gido copula index/search`) + `.gido/mappings/` | 발견 쿼리 계층 |
| **템플릿 부트스트랩** | **MUSE** (`muse analyze`: 패턴→스킬 추출) | "패턴→TIDE 템플릿" 변환기 |
| **적대적 필터** | `sponte/veritas_spec.rs`, `sponte:modus` 판정 | 발견 결과 confirmed/discarded 분기 |

**가장 직접적 매핑**: TIDE의 **"Conflicting Source-of-Truth"** 템플릿 ≡ GIDO **K-INV-001 정규소스단일성**. 개념이 사실상 동일한데, GIDO는 코드 레벨에서만 보고 **스펙 간 충돌은 전혀 못 본다.** → MVP의 첫 표적.

---

## 4. 설계 개요

### 4.1 신규 인터페이스 (기존과 분리)

```bash
gido analyze discover [--rounds N] [--track spec] [--templates <dir>] [--json]
```

- 기존 `gido check spec`(결정적·LLM 비호출·빠름)은 **그대로 유지**. discover는 별도 opt-in 경로.
- 출력: 감점 점수가 아니라 **"발견된 교차 이슈 목록"** (각 이슈 = 템플릿명 + 관련 스펙/라인 + 증거 + 판정).

### 4.2 Thought Template 포맷

`.gido/plugins/gido/templates/tide/*.md` (개발 원본은 `GIDO/marketplace/plugins/gido/templates/tide/`, 플러그인 동기화 규칙 준수):

```markdown
---
name: conflicting-source-of-truth
maps_to: K-INV-001
severity: CRITICAL
---
## pattern
동일 설정/데이터/요구사항 ID가 둘 이상의 스펙에 서로 다른 값으로 존재한다.

## evidence_flow
① 모든 스펙에서 요구사항 ID·데이터 정의·tier 추출
② 동일 키가 복수 스펙에 등장하는지 매칭
③ 값/소유자/데드라인 충돌 여부 확인 → 충돌 시 이슈 생성
```

### 4.3 발견 루프 (Core 이상)

```
findings = []
for round in 1..=N:
    Δ = discover(specs, templates, prior=findings)   # 직전 발견 조건부 주입
    if Δ.is_empty(): break                            # 빈 라운드 종료
    Δ = veritas_spec.filter(Δ)                        # 적대적 필터 → confirmed만
    findings += Δ.confirmed
```

- `sponte` 인프라(`track.rs`/`orchestrator.rs`/`veritas_spec.rs`) 재사용.

---

## 5. 요구사항 (티어별)

### 🟢 MVP (1순위 · LLM 발견 포함, 결정적 선행 패스 병행)
- **G-SFR-DISC-001** — discover는 단일 파일이 아니라 `.gido/specs/` **전체**를 대상으로 한다 (MUST)
- **G-SFR-DISC-002** — 결정적 선행 패스로 요구사항 ID 중복·K-INV-001 정규소스 충돌을 **LLM 없이** 1차 탐지한다 (MUST · LLM 토큰 낭비 방지용 cheap pre-pass)
- **G-SFR-DISC-003** — Thought Template 포맷(`name`/`pattern`/`evidence_flow`/`maps_to`)을 정의·로드한다 (MUST)
- **G-SFR-DISC-004** — Thought Template의 `evidence_flow`를 따라 **LLM이 교차 이슈를 발견**한다 (MUST · TIDE 본체). MVP는 단일 라운드(`k=1`)로 시작 (MUST)
- **G-COR-CONST-001** — 모든 발견 산출물은 AI 생성 표시(K-LAW_004)와 증거 인용(K-EVID-007)을 포함한다 (MUST)

### 🔵 Core (2순위)
- **G-SFR-DISC-010** — 반복 발견 루프(직전 findings 조건부 주입, 빈 라운드 종료)를 구현한다 (SHALL)
- **G-SFR-DISC-011** — `veritas_spec` 적대적 필터로 confirmed/discarded를 분기한다 (SHALL)
- **G-SFR-DISC-012** — 템플릿 확장: tier 모순, 데드라인/승인자 불일치 (SHOULD)

### 🟡 Product (3순위)
- **G-SFR-DISC-020** — Copula 인덱스 기반으로 스펙+코드+mappings를 교차 스캔한다 (SHOULD)
- **G-SFR-DISC-021** — MUSE 패턴 추출을 템플릿 자동 부트스트랩으로 연결한다 (MAY)

### 🔴 RFP (4순위)
- **G-SFR-DISC-030** — Sponte 스펙 트랙과 cross-track 통합(상시 자율 발견) (MAY)

### 비기능 / 제약
- **G-PER-DISC-001** — 기본 `validate`는 LLM 비호출·결정적·오프라인 동작을 유지한다 (MUST · 분리 보장)
- **G-QUR-DISC-001** — 효과 주장 전 **숨은 충돌이 심긴 스펙 벤치마크**가 선행해야 한다 (MUST · §7 게이트)

---

## 6. Phase 계획 (의존성 정렬)

> 각 Phase는 독립 검증 가능한 단위 (K-KAR-004). 모든 태스크는 TDD (K-TDD-001).

### Phase 0 — 측정 게이트 (선행 필수)
- [ ] 0.1 [G-QUR-DISC-001] 숨은 충돌(ID중복/소스충돌/tier모순)을 심은 스펙 픽스처셋 구축 — `GIDO/tests/fixtures/discover/`
- [ ] 0.2 [G-QUR-DISC-001] 정답 라벨(예상 이슈 목록) 작성 + 커버리지/오탐 측정 하니스 — `GIDO/tests/discover_bench.rs`

> Phase 0 미완 시 이후 단계의 "효과 있다" 주장은 **무효** (K-EVID-005). LLM 발견이 MVP에 포함되므로(태스크 1.4), Phase 0은 **태스크 1.4 착수 전** 반드시 통과해야 한다. 결정적 선행 패스(1.1~1.3)는 게이트 무관하게 진행 가능.

### Phase 1 — MVP (결정적 선행 패스 + LLM 단일 라운드 발견)
- [ ] 1.1 [G-SFR-DISC-003] 템플릿 포맷 파서 — 구현: `GIDO/src/discover/template.rs` / 테스트: 동 모듈 `#[cfg(test)]`
- [ ] 1.2 [G-SFR-DISC-001] 전체 스펙 로드·인덱싱(요구사항 ID/데이터/tier 추출) — 구현: `GIDO/src/discover/index.rs`
- [ ] 1.3 [G-SFR-DISC-002] K-INV-001 충돌 + ID 중복 결정적 선행 탐지기 — 구현: `GIDO/src/discover/detect.rs`
- [ ] 1.4 [G-SFR-DISC-004] LLM 발견 라운드(`k=1`): 템플릿 `evidence_flow` + 인덱스 + 선행 패스 결과를 컨텍스트로 주입 — 구현: `GIDO/src/discover/llm_round.rs` (← `GIDO/src/llm/`)
- [ ] 1.5 [G-SFR-DISC-001] `gido analyze discover` CLI 배선 — 구현: `GIDO/src/commands/analyze.rs`, `GIDO/src/cli.rs`
- [ ] 1.6 [G-COR-CONST-001] AI 생성 표시 + 증거 인용 출력 포맷 — 구현: `GIDO/src/discover/report.rs`

### Phase 2 — Core (반복 루프 + 적대적 필터)
- [ ] 2.1 [G-SFR-DISC-010] 반복 라운드 루프(prior 주입/빈 라운드 종료) — `sponte/` 재사용, 구현: `GIDO/src/discover/loop.rs`
- [ ] 2.2 [G-SFR-DISC-011] `veritas_spec` 필터 연동 — 구현: `GIDO/src/discover/filter.rs` (← `sponte/veritas_spec.rs`)
- [ ] 2.3 [G-SFR-DISC-012] tier 모순·데드라인 불일치 템플릿 추가 — `.gido/.../templates/tide/`

### Phase 3 — Product (Copula/MUSE 통합)
- [ ] 3.1 [G-SFR-DISC-020] Copula 인덱스 교차 스캔 어댑터 — 구현: `GIDO/src/discover/copula_source.rs`
- [ ] 3.2 [G-SFR-DISC-021] MUSE 패턴→템플릿 변환기 — 구현: `GIDO/src/muse/` 연계

### Phase 4 — RFP (Sponte cross-track)
- [ ] 4.1 [G-SFR-DISC-030] Sponte 스펙 트랙 cross-track 통합 — `sponte/cross_track.rs` 연계

---

## 7. 리스크 / 차단 게이트 (contra)

| # | 리스크 | 근거 | 완화 / 게이트 |
|---|--------|------|---------------|
| R1 | **절대 성능 낮음** | TIDE Code Coverage **18.61%** (원저자). 숨은 결함 ~80% 미탐 | "탐지율 향상 보조 도구"로 포지셔닝. 100% 보장 주장 금지 |
| R2 | **결정성·속도·오프라인성 훼손** | `validate`의 가치는 빠른 결정적 린트. LLM 루프는 느림·비결정·토큰비용 | **§4.1 분리 강제** + G-PER-DISC-001. MVP는 LLM 미사용 결정적 탐지부터 |
| R3 | **거짓 양성(speculative)** | 선제 발견은 넘겨짚기 양산 | G-SFR-DISC-011 `veritas_spec` 적대적 필터 필수 |
| R4 | **효과 반증 불가** | 벤치마크 없으면 도입 효과 측정 불가 (K-EVID-005). LLM이 MVP에 포함되어 비결정성↑ → 더 중요 | **Phase 0 = 하드 게이트.** 미완 시 **LLM 라운드(태스크 1.4) 및 Phase 2+ 착수 금지** |
| R5 | **템플릿 큐레이션 비용** | TIDE는 40~108개 템플릿 사용 | 기존 Constitution 규칙에서 부트스트랩(§3) + MUSE 자동화(Phase 3) |
| R6 | **플러그인 7곳 동기화 누락** | 템플릿이 `templates/tide/`에 추가됨 | `scripts/check-plugin-drift.sh`로 검증, 개발 원본은 `GIDO/marketplace/` |

---

## 8. 미해결 질문 (승인 전 결정 필요)

1. ~~discover 위치 — `gido analyze discover` vs `gido check spec --discover`?~~ **[해결 2026-06-06]** `gido analyze discover` 확정. 단일 파일 구조 검증(`check spec`)과 명확히 분리되며, 다른 발견·분석 도구(`analyze gap`/`impact`/`sync`)와 동일 계열.
2. ~~MVP에서 LLM을 아예 배제하고 결정적 탐지만 갈지, 최소 LLM 라운드 1회를 포함할지?~~ **[해결 2026-06-06]** MVP에 LLM 발견(단일 라운드 `k=1`)을 포함한다. 결정적 탐지는 토큰 절약용 선행 패스로 병행. → 벤치마크 게이트(Phase 0)가 LLM 라운드(태스크 1.4)보다 선행해야 함.
3. ~~템플릿 정규소스 — Constitution 규칙에서 생성(파생) vs 별도 파일로 분리 관리?~~ **[해결 2026-06-06]** 별도 파일(`templates/tide/*.md`)로 관리. K-INV-001 자기준수를 위해 **책임 경계**를 못 박는다: 규칙(`K-INV-*` 등)은 **규범(norm)의 정규소스**, 템플릿은 **탐지 절차(`evidence_flow`)의 정규소스**. 템플릿은 규범 내용을 재정의하지 않고 `maps_to`로만 규칙을 참조한다(서로 다른 관심사이므로 이중 소스 아님).

---

## 9. 다음 단계 권장

1. 본 초안 사용자 승인 → 미해결 질문(§8) 확정
2. `gido spec new spec-cross-discovery`로 정식 스펙화 (EARS+RFC2119, §5 요구사항 이관)
3. `gido check spec` 통과 후 `/gido:project:implement` 또는 `/gido:tdd`로 Phase 0부터 착수
4. **Phase 0(벤치마크) 통과 전 LLM 라운드(태스크 1.4) 및 Phase 2+ 착수 금지** (R4)
