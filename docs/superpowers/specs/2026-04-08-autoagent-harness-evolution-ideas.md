# Autoagent Harness Evolution - GIDO 적용 아이디어

> **원본:** https://github.com/kevinrgu/autoagent
> **분석일:** 2026-04-08
> **상태:** 아이디어 수집 완료, 구현 미정

## autoagent 핵심 구조

```
program.md (인간 작성, 루프 정의)
    ↓
Meta-Agent (Claude/Cursor)
    ↓
agent.py 수정 (editable surface)
    ↓
Benchmark 실행 (Docker 격리, Harbor tasks)
    ↓
Score (0.0~1.0) 판정
    ↓
Keep (스코어 상승) / Discard (스코어 하락)
    ↓
다시 루프
```

인간은 `program.md`만 편집하고, Meta-Agent가 하네스 코드를 자율 수정하면서 벤치마크 스코어를 올린다.

### 핵심 파일들

| 파일 | 역할 | 편집자 |
|------|------|--------|
| `program.md` | Meta-Agent 지시문 + 디렉티브 | 인간 |
| `agent.py` | 단일 파일 하네스 (config, tools, registry, routing) | Meta-Agent |
| `tasks/` | Harbor 벤치마크 태스크 | 인간 |
| `.agent/` | 재사용 프롬프트/스킬 | Meta-Agent |
| `results.tsv` | 실험 로그 (score 기록) | Meta-Agent |

### 디자인 철학

1. **Program the meta-agent, not the harness** — 인간은 program.md로 루프를 조종하고, 하네스 코드는 Meta-Agent가 수정
2. **Single-file, registry-driven** — 구현은 단일 파일에 모두 두되, 등록 패턴으로 구조 유지
3. **Docker isolation** — 에이전트가 호스트를 손상할 수 없음
4. **Score-driven** — 모든 실험이 수치 스코어를 산출, hill-climbing으로 자동 개선
5. **Harbor-compatible** — 표준 태스크 포맷으로 다른 데이터셋에서도 동일 하네스 평가

---

## GIDO vs autoagent 비교

| 개념 | autoagent | GIDO 현재 | 격차 |
|------|-----------|-----------|------|
| 지시문 | `program.md` | Sponte `program.md` | 유사 |
| 자율 수정 루프 | Meta-Agent가 `agent.py` 직접 수정 | 수동 (인간이 에이전트 .md 수정) | **핵심 격차** |
| 스코어 | 0.0~1.0 수치 → 자동 hill-climbing | KEEP/DISCARD/CRASH 정성 판정 | 정량화 필요 |
| 수정 범위 보호 | Editable / Fixed 구분 | 없음 | 에이전트 정의 보호 필요 |
| 평가 | Harbor tasks (Docker 격리) | cargo test | 표준화 부족 |
| 하네스 | 단일 파일 `agent.py` | 분산된 `.md` 파일 | 구조 차이 |
| 컨텍스트 엔지니어링 | context7 skills 통합 | MUSE (코드 패턴 학습) | 방향 차이 |

---

## 도입 아이디어

### 아이디어 1: 에이전트 자율 진화 루프 (가장 임팩트 큼)

autoagent의 핵심 — Meta-Agent가 에이전트 정의를 수정하면서 스코어를 올리는 루프.

**GIDO 적용:**

```
program.md (인간: "분석 에이전트를 더 정확하게 만들어라")
    ↓
Corpus 에이전트 (agents/ratio.md 수정)
    ↓
Veritas (cargo test → score 산출)
    ↓
Ratio (스코어 비교 분석)
    ↓
Contra (변경의 위험 식별)
    ↓
Keep / Discard / Revise
```

현재 Sponte는 `program.md`의 목표를 달성하기 위해 **프로덕션 코드**를 수정. autoagent 방식은 **에이전트 정의 자체** (`.md` 프롬프트)를 수정 대상으로 삼는다.

**장점:**
- GIDO는 `.md` 파일 수정이 `agent.py` 수정보다 안전 (컴파일 불필요)
- Sponte 인프라 (Ratio/Corpus/Veritas) 이미 존재 → 확장 용이
- 프롬프트 엔지니어링을 자동화 가능

**구현 포인트:**
- Sponte track에 `agent` 트랙 추가 (기존 `spec`/`code`와 병렬)
- Corpus가 에이전트 `.md`의 EDITABLE 섹션만 수정
- Veritas가 수정 전후 스코어 비교

---

### 아이디어 2: Editable Surface 마킹

에이전트 `.md` 파일에 수정 가능/불가 영역을 명시.

**적용 예:**

```markdown
---
name: ratio
model: sonnet
tools: [...]          <!-- FIXED: Meta-Agent가 변경 불가 -->
---

<!-- FIXED_START -->
## Persona
당신은 시스템의 두뇌인 Ratio입니다...
<!-- FIXED_END -->

<!-- EDITABLE_START -->
## Core Capabilities
(이 섹션은 Meta-Agent가 실험적으로 수정 가능)
<!-- EDITABLE_END -->

<!-- EDITABLE_START -->
## Output Format
<!-- EDITABLE_END -->
```

autoagent의 adapter(고정) vs harness(수정 가능) 구분을 GIDO 에이전트 정의에 적용.

**구현 포인트:**
- `<!-- FIXED_START -->` / `<!-- FIXED_END -->` 마커 파싱
- Corpus 에이전트가 FIXED 영역 편집 시 Veritas가 CRASH 판정
- program.md에서 "어떤 섹션을 editable로 열 것인가" 제어

---

### 아이디어 3: 정량 스코어 + Hill-Climbing

현재 Sponte Veritas 판정을 수치화하여 자동 개선 루프 가능하게.

**현재:**
```
Veritas 판정: KEEP / DISCARD / CRASH (정성)
```

**변경:**
```
score = (passed_tests / total_tests) * weight_precision * weight_quality
      → 0.0 ~ 1.0

if score > prev_score: KEEP (기준선 업데이트)
if score <= prev_score: DISCARD (rollback)
if score == 0.0: CRASH
```

**데이터 소스 (score 계산):**
- `cargo test` pass rate
- `cargo clippy` warning count (반비례)
- `gido check:quality` TRUST+ 점수
- `gido check:security` 취약점 count (반비례)

**구현 포인트:**
- `results.tsv` 실험 로그 도입 (autoagent와 동일)
- Sponte `mem.md`에 `baseline_score` 필드 추가
- program.md에서 score 가중치 설정 가능

---

## 우선순위 제안

| 순위 | 아이디어 | 복잡도 | 임팩트 | 선행 조건 |
|------|---------|--------|--------|----------|
| 1 | 정량 스코어 (아이디어 3) | 낮음 | 중간 | Veritas 판정 로직 수정 |
| 2 | Editable Surface (아이디어 2) | 낮음 | 중간 | 마커 파싱 + Corpus 제약 |
| 3 | 자율 진화 루프 (아이디어 1) | 높음 | 높음 | 1 + 2 + Sponte track 확장 |

아이디어 3 → 2 → 1 순으로 단계적 구현 권장.

---

## 참고

- autoagent 라이선스: MIT
- Harbor 태스크 포맷: https://github.com/kevinrgu/harbor
- Third Layer (상업화): https://www.thirdlayer.inc/
