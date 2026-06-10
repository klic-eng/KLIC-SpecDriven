---
spec_id: "spec-cross-discovery"
version: "1.0.0"
tier: "core"
---

# 수용 기준 — TIDE 기반 스펙 교차 발견

## Phase 0 — 측정 게이트

### AC-000-1 — 픽스처셋 존재 [G-SFR-DISC-000]
- `GIDO/tests/fixtures/discover/conflict_source/` 에 K-INV-001 충돌이 심긴 스펙 2건 이상 존재
- `GIDO/tests/fixtures/discover/duplicate_id/` 에 중복 ID가 심긴 스펙 2건 이상 존재
- `GIDO/tests/fixtures/discover/labels.json` 에 정답 라벨 존재

### AC-000-2 — 측정 하니스 동작 [G-SFR-DISC-000]
- `cargo test --test discover_bench` 가 탐지율(recall)·오탐율(FPR) 수치를 stdout에 출력하며 통과
- **이 기준 미통과 시 AC-004(LLM 라운드) 실행 불가**

---

## Phase 1 — MVP

### AC-001 — 전체 스펙 스캔 [G-SFR-DISC-001]
- `gido analyze discover` 실행 시 `.gido/specs/` 하위 모든 `requirements.md`를 로드
- 스펙이 0개이면 "스펙 없음" 메시지 출력 후 정상 종료 (exit 0)

### AC-002 — 결정적 선행 탐지 [G-SFR-DISC-002]
- 동일 요구사항 ID가 두 스펙에 존재하면 탐지·출력
- `G-COR-CONST-*` 헌법 준수 요구사항이 여러 스펙에 반복되면 중복 ID로 출력하지 않음
- 동일 데이터 키의 값이 두 스펙에 다르게 정의되면 탐지·출력
- LLM API 호출 없이 동작 (네트워크 오프라인 환경에서도 통과)
- 픽스처셋(AC-000-1) 대비 **탐지율 100%** (결정적이므로)

### AC-003 — Thought Template 로드 [G-SFR-DISC-003]
- `.gido/plugins/gido/templates/tide/` 하위 `.md` 파일이 파싱 성공
- `name`, `pattern`, `evidence_flow`, `maps_to` 필드 누락 시 로드 에러 출력
- 템플릿 0개이면 경고 후 결정적 탐지만 수행

### AC-004 — LLM 발견 라운드 [G-SFR-DISC-004]
**전제: AC-000-2(측정 하니스) 통과 후 실행**
- `ANTHROPIC_API_KEY` 설정 시 LLM 호출 1회 발생
- 템플릿 `evidence_flow` 내용이 프롬프트에 포함됨을 로그에서 확인 가능 (`--verbose`)
- 결정적 탐지 결과가 LLM 컨텍스트에 주입됨을 로그에서 확인 가능 (`--verbose`)
- 픽스처셋 대비 LLM 발견 커버리지 > 결정적 탐지만 했을 때 (추가 이슈 1건 이상)

### AC-005 — 이슈 리포트 [G-SFR-DISC-005]
- 출력에 각 이슈마다: 템플릿명·관련 스펙 경로·증거 텍스트·판정 포함
- 출력 첫 줄 또는 푸터에 "AI 생성" 표시 포함 (K-LAW_004)
- `--json` 플래그 사용 시 JSON 형식 출력

### AC-PER-001 — 기본 validate 불변 [G-PER-DISC-001]
- `gido check spec <name>` 이 discover 도입 이후에도 LLM 없이 동작
- `cargo test --lib commands::spec` 전체 통과

---

## Phase 2 — Core

### AC-010 — 반복 루프 [G-SFR-DISC-010]
- `gido analyze discover --rounds 3` 실행 시 최대 3라운드 동작
- 라운드마다 직전 findings가 다음 라운드 프롬프트에 포함됨을 `--verbose`로 확인
- 빈 라운드(새 이슈 0개) 반환 시 남은 라운드 생략 후 종료
- 각 라운드 발견 수를 stdout에 출력

### AC-011 — veritas 필터 [G-SFR-DISC-011]
- 발견 이슈마다 confirmed/discarded 판정 표시
- discarded 이슈는 사유와 함께 별도 섹션에 출력
- confirmed 이슈만 최종 리포트 카운트에 포함

### AC-012 — 추가 템플릿 [G-SFR-DISC-012]
- `tier-inconsistency.md` 템플릿 로드 및 tier 모순 탐지 동작
- `deadline-mismatch.md` 템플릿 로드 및 데드라인 불일치 탐지 동작
