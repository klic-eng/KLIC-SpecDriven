---
name: gido:analyze:review
description: 주간 리뷰 — 커밋 히스토리, 작업 패턴, 스펙 진행률, Sponte 실험 결과 종합 분석
cli_command: gido analyze review [period]
category: analysis
arguments:
  - name: period
    description: Time period (7d|14d|24h|30d, default: 7d)
    required: false
    type: string
  - name: --compare
    description: Compare with previous same-length window
    required: false
    type: boolean
  - name: --sponte
    description: Include Sponte experiment results in review
    required: false
    type: boolean
  - name: --team
    description: Include per-team-member breakdown
    required: false
    type: boolean
  - name: --spec-coverage
    description: Include spec progress tracking
    required: false
    type: boolean
  - name: --json
    description: Output as JSON
    required: false
    type: boolean
examples:
  - command: gido analyze review
    description: Last 7 days review
  - command: gido analyze review 14d --compare
    description: 2-week review with comparison
  - command: gido analyze review 7d --sponte --spec-coverage
    description: Full review including experiments and spec progress
  - command: gido analyze review 30d --team
    description: Monthly review with team breakdown
related:
  - gido:sponte:status
  - gido:analyze:gap
  - gido:check:gate
workflows:
  - name: "Weekly Review"
    steps:
      - gido analyze review 7d
      - Review narrative
      - gido:sponte:strategy (if patterns detected)
---

# /gido:analyze:review - Weekly Engineering Review

## Overview

gstack의 `/retro`에서 영감받은 **주간 리뷰 시스템** + GIDO 고유의 **스펙 진행률**과 **Sponte 실험 결과** 통합.

> **Core Principle**: "Encouraging but candid. Specific and concrete, anchored in commits."
> 칭찬은 구체적으로, 개선은 레벨업으로 프레이밍.

## When to Use

- **Use when:**
  - 주간 리뷰가 필요할 때
  - "이번주 뭐했지?"라고 물을 때
  - 스프린트 종료 시
  - Sponte 실험 결과를 종합할 때
- **Don't use when:**
  - 단순 커밋 로그만 필요할 때 → `git log` 사용
  - 스펙 진행률만 필요할 때 → `gido project status` 사용

## CLI Command

```bash
gido analyze review [period] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `period` | string | no | 7d (기본), 14d, 24h, 30d |
| `--compare` | boolean | no | 이전 동일 기간과 비교 |
| `--sponte` | boolean | no | Sponte 실험 결과 포함 |
| `--team` | boolean | no | 팀원별 분석 포함 |
| `--spec-coverage` | boolean | no | 스펙 진행률 추적 |
| `--json` | boolean | no | JSON 출력 |

## Execution Flow

```
Step 1: Raw Data 수집 (12개 병렬 git 명령)
    ↓
Step 2: 메트릭 계산
    ↓
Step 3: 커밋 시간 분포 (시간별 히스토그램)
    ↓
Step 4: 작업 세션 감지 (45분 간격 기준)
    ↓
Step 5: 커밋 유형 분석 (conventional commit 분포)
    ↓
Step 6: 핫스팟 분석 (가장 많이 변경된 파일 TOP 10)
    ↓
Step 7: PR 크기 분포
    ↓
Step 8: 집중도 + Ship of the Week ← GIDO: 스펙 기반
    ↓
Step 9: 팀원 분석 (--team 시)
    ↓
Step 10: 스펙 진행률 ← GIDO UNIQUE (--spec-coverage 시)
    ↓
Step 11: Sponte 실험 요약 ← GIDO UNIQUE (--sponte 시)
    ↓
Step 12: 주간 비교 (--compare 시)
    ↓
Step 13: 리뷰 히스토리 저장
    ↓
Step 14: Narrative 작성
```

## Step Details

### Step 1: Raw Data Collection

12개 병렬 git 명령 실행:

```bash
# 1. 전체 커밋 (타임스탬프, 제목, 해시, 작성자, 파일변경, 삽입/삭제)
git log --since="$SINCE" --format="%H|%ai|%s|%an" --numstat

# 2. PR 번호
git log --since="$SINCE" --grep="#[0-9]" --oneline

# 3. 파일 핫스팟
git log --since="$SINCE" --format="" --name-only | sort | uniq -c | sort -rn

# 4. 작성자별 커밋 수
git shortlog -sn --since="$SINCE"

# 5. 테스트 파일 변경
git log --since="$SINCE" -- "*test*" "*spec*" --oneline

# 6-12: 추가 메트릭...
```

### Step 2: Computed Metrics

| 메트릭 | 설명 | 계산 |
|--------|------|------|
| Total Commits | 기간 내 커밋 수 | `git log --oneline \| wc -l` |
| Contributors | 기여자 수 | unique authors |
| PRs Merged | 병합된 PR | commit messages에서 `#NNN` 추출 |
| Net LOC | 순 코드 변화 | insertions - deletions |
| Test Ratio | 테스트 코드 비율 | test LOC / total LOC |
| Focus Score | 집중도 | 가장 많이 변경된 디렉토리 비율 |
| Active Days | 활동일 수 | unique commit dates |
| Sessions | 작업 세션 수 | 45분 간격 기준 |

### Step 4: Work Session Detection

45분 간격으로 세션 분리:

| 타입 | 길이 | 설명 |
|------|------|------|
| Deep | 50분+ | 심층 작업 |
| Medium | 20-50분 | 일반 작업 |
| Micro | 20분 미만 | 빠른 수정 |

### Step 6: Hotspot Analysis

TOP 10 자주 변경된 파일. **5회 이상 변경** 시 플래그.

```
🔥 Hotspot Analysis
┌────────────────────────┬───────┬──────────┐
│ File                   │ Times │ Category │
├────────────────────────┼───────┼──────────┤
│ src/auth/handler.rs    │ 8     │ 🔴 Refactor candidate │
│ src/api/routes.rs      │ 6     │ 🟡 Watch  │
│ tests/auth_test.rs     │ 4     │ ✅ Normal │
└────────────────────────┴───────┴──────────┘
```

### Step 8: Focus Score + Ship of the Week

**Focus Score**: 가장 많이 변경된 최상위 디렉토리의 커밋 비율.
**Ship of the Week**: 가장 큰 PR.

**GIDO 추가**: Ship of the Week에 **연결된 스펙 ID** 표시.

### Step 10: Spec Progress (GIDO Unique)

`--spec-coverage` 시 스펙 진행률 추적:

```
📊 Spec Progress (이번 주)
┌──────────────┬──────┬────────────┬─────────┐
│ Spec         │ Tier │ Status     │ Change  │
├──────────────┼──────┼────────────┼─────────┤
│ user-auth    │ MVP  │ ✅ Done    │ draft → implemented │
│ payment      │ Core │ 🔧 Active │ 60% → 85% │
│ admin-ui     │ MVP  │ 📝 Draft  │ New     │
└──────────────┴──────┴────────────┴─────────┘

📈 스펙 진행률: 3/12 MVP 완료 (25%)
```

데이터 출처:
- `.gido/specs/*/requirements.md` frontmatter
- `.gido/mappings/requirements.toml` 매핑 데이터
- `gido analyze gap` 결과

### Step 11: Sponte Experiment Summary (GIDO Unique)

`--sponte` 시 실험 결과 요약:

```
🧪 Sponte Experiments (이번 주)
┌────────┬──────────┬────────┬──────────┬─────────┐
│ Round  │ Track    │ Verdict│ Metric Δ │ Belief  │
├────────┼──────────┼────────┼──────────┼─────────┤
│ 42     │ Code     │ Keep   │ +3.2%    │ ✅ Confirmed │
│ 43     │ Code     │ Crash  │ -1.1%    │ ❌ Rejected  │
│ 44     │ Spec     │ Keep   │ +5.0%    │ ✅ Confirmed │
└────────┴──────────┴────────┴──────────┴─────────┘

📊 이번 주: 3/4 성공 (75%), 누적 벨리프 12 confirmed / 5 rejected
```

데이터 출처:
- `.gido/sponte/*/experiments.jsonl`
- `.gido/sponte/*/memory.md` (belief state)

### Step 14: Narrative Structure

```
## 📋 Week N Retrospective ({start} ~ {end})

{트위터용 한 줄 요약}

### Summary
| 메트릭 | 이번 주 | 저번 주 | 변화 |
|--------|---------|---------|------|

### 🕐 Time & Session Patterns
- 피크 시간대, 세션 분포

### 🚀 Shipping Velocity
- PR 크기 분포, 병합 속도

### 📊 Code Quality Signals
- 테스트 비율, 핫스팟, 복잡도

### 📝 Spec Progress (if --spec-coverage)
- 스펙 진행률 변화

### 🧪 Experiments (if --sponte)
- Sponte 실험 성공/실패 요약

### 🏆 Top 3 Wins
1. {구체적 성과, 커밋 해시 기반}
2. ...
3. ...

### 📈 3 Things to Improve
1. {구체적 개선점, 레벨업 프레이밍}
2. ...
3. ...

### 🎯 3 Habits for Next Week
1. ...
2. ...
3. ...
```

## Review History

리뷰 결과는 `.gido/data/reviews/{date}-{N}.json`에 저장:

```json
{
  "date": "2026-04-11",
  "period": "7d",
  "metrics": {
    "total_commits": 47,
    "contributors": 2,
    "prs_merged": 5,
    "net_loc": 2340,
    "test_ratio": 0.32,
    "focus_score": 0.71,
    "active_days": 5,
    "sessions": 12
  },
  "spec_progress": {
    "total": 12,
    "completed_this_week": 2,
    "active": 4
  },
  "sponte_summary": {
    "experiments": 4,
    "keep": 3,
    "crash": 1,
    "confirmed_beliefs": 12
  },
  "hotspots": ["src/auth/handler.rs"],
  "streak": 5
}
```

## Compare Mode

`--compare` 시 이전 동일 기간과 비교:

```
📈 Week-over-Week Comparison
┌──────────────┬──────────┬──────────┬─────────┐
│ Metric       │ This Week│ Last Week│ Delta   │
├──────────────┼──────────┼──────────┼─────────┤
│ Commits      │ 47       │ 35       │ +34% ↑  │
│ Test Ratio   │ 32%      │ 28%      │ +4% ↑   │
│ Focus Score  │ 0.71     │ 0.54     │ +17% ↑  │
│ Spec Done    │ 2        │ 1        │ +1 ↑    │
└──────────────┴──────────┴──────────┴─────────┘
```

## Important Rules

- 모든 출력은 **대화로** (`.gido/data/reviews/` JSON만 파일 저장)
- `origin/` 기준으로 git 쿼리
- 로컬 타임존 사용
- 커밋 0개 → 다른 기간 제안
- LOC/시간은 50 단위로 반올림
- **톤**: 격려하되 솔직하게, 구체적이고 커밋에 근거
- AI(Co-Authored-By)는 팀원에서 **제외**
- 일반적 칭찬 금지, 반드시 구체적 커밋에 근거

## Related Commands

| Command | Purpose |
|---------|---------|
| `gido sponte status` | Sponte 실험 상태 |
| `gido sponte report` | 실험 상세 보고서 |
| `gido project status` | 프로젝트 상태 |
| `gido analyze gap` | 갭 분석 |

## Workflow Context

```mermaid
graph LR
    A[Friday] --> B[gido analyze review 7d]
    B --> C{패턴 발견?}
    C -->|Yes| D[gido sponte strategy]
    C -->|No| E[Next week]
    D --> E
```

## Tips

- **금요일에 실행**: `gido analyze review 7d`로 주간 리뷰
- **Sponte 통합**: `--sponte`로 실험 결과를 자연스럽게 리뷰에 포함
- **비교 모드**: `--compare`로 주간 트렌드 파악
- **핫스팟 주의**: 같은 파일이 5회+ 변경되면 리팩토링 후보
- **테스트 비율 < 20%**: 경고, 다음 주에 테스트 우선
