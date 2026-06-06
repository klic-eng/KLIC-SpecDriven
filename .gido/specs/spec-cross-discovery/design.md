---
spec_id: "spec-cross-discovery"
version: "1.0.0"
tier: "core"
---

# 설계 문서 — TIDE 기반 스펙 교차 발견

> 상세 설계 근거: `docs/plans/TIDE-SPEC-CROSS-DISCOVERY.md`

## Tech Stack

- **언어**: Rust (기존 GIDO 스택)
- **아키텍처**: 모놀리식 — GIDO CLI 내 신규 모듈 추가
- **설계 방법론**: Layered (기존 `src/commands/` → `src/discover/` 패턴 답습)
- **프론트엔드**: 없음 (CLI 전용)
- **데이터 저장**: 파일시스템 (`.gido/specs/`, `.gido/plugins/gido/templates/tide/`)
- **LLM**: `src/llm/` 기존 어댑터 재사용 (`call_claude()` 등)
- **Design Token Strategy**: none
- **Dark Mode**: no
- **Multi-brand**: no

## 모듈 구조

```
GIDO/src/
├── discover/                      # 신규 모듈 (이 스펙 범위)
│   ├── mod.rs
│   ├── template.rs                # Thought Template 파서/로더
│   ├── index.rs                   # 전체 스펙 로드·인덱싱
│   ├── detect.rs                  # 결정적 선행 탐지 (LLM 미사용)
│   ├── llm_round.rs               # LLM 발견 라운드 (k=1 기본)
│   ├── loop.rs                    # 반복 라운드 루프 [Core]
│   ├── filter.rs                  # veritas_spec 적대적 필터 [Core]
│   └── report.rs                  # 이슈 리포트 출력 + AI 생성 표시
├── commands/
│   └── analyze.rs                 # `gido analyze discover` CLI 배선 추가
└── cli.rs                         # Analyze 서브커맨드에 Discover 추가

GIDO/marketplace/plugins/gido/
└── templates/tide/                # Thought Template 파일들 (개발 원본)
    ├── conflicting-source-of-truth.md   # K-INV-001 매핑
    ├── duplicate-requirement-id.md
    ├── tier-inconsistency.md            # [Core]
    └── deadline-mismatch.md             # [Core]

.gido/plugins/gido/templates/tide/ # 설치 미러 (편집 금지)

GIDO/tests/
├── fixtures/discover/             # Phase 0 벤치마크 픽스처
│   ├── conflict_source/           # K-INV-001 충돌 심긴 스펙
│   ├── duplicate_id/              # 중복 ID 심긴 스펙
│   └── labels.json                # 정답 라벨
└── discover_bench.rs              # 탐지율/오탐율 측정 하니스
```

## Thought Template 포맷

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

> 템플릿은 규범(norm) 재정의 금지. `maps_to`로 Constitution 규칙만 참조 (K-INV-001 자기준수, G-COR-DISC-002)

## 발견 흐름

```
gido analyze discover [--rounds N]
        │
        ▼
[index.rs] 전체 .gido/specs/ 스캔 → 인덱스 생성
        │
        ▼
[detect.rs] 결정적 선행 탐지 (LLM 없음)
  ① ID 중복    ② K-INV-001 충돌
        │
        ▼  (Phase 0 게이트 통과 후)
[llm_round.rs] LLM 발견 라운드 k=1
  컨텍스트: 인덱스 + 선행 탐지 결과 + Thought Templates
        │
        ▼  [Core: loop.rs]
  반복 라운드 — prior findings 주입, 빈 라운드 종료
        │
        ▼  [Core: filter.rs]
  veritas_spec 적대적 필터 → confirmed / discarded 분기
        │
        ▼
[report.rs] 이슈 리포트 출력 (AI 생성 표시 포함)
```

## 핵심 결정 사항

| 결정 | 선택 | 근거 |
|------|------|------|
| CLI 위치 | `gido analyze discover` | `check spec`과 명확 분리; `analyze gap/impact/sync`와 동일 계열 |
| MVP LLM 포함 | 단일 라운드 `k=1` | TIDE 본질 = LLM 반복 발견; 결정적 탐지만이면 교차 린터에 불과 |
| 결정적 선행 패스 | LLM 전 실행 | LLM 토큰 낭비 방지; 단순 중복/충돌은 규칙 기반이 신뢰성 높음 |
| 템플릿 정규소스 | 별도 `templates/tide/` 파일 | 탐지 절차(`evidence_flow`)와 규범(`K-INV-*`)의 책임 분리 |
| sponte 재사용 | `veritas_spec.rs` 연계 | 기존 적대적 필터 인프라 재사용, 중복 구현 방지 |
