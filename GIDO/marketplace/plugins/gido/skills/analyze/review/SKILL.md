---
name: gido:analyze:review
description: 주간 회고(retrospective) — 커밋 히스토리, 스펙 진행률, Sponte 실험 결과 종합 분석. 코드 리뷰가 아님 (코드 리뷰는 gido:code:review)
cli_command: gido analyze review [period] [options]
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
    description: Include Sponte experiment results
    required: false
    type: boolean
  - name: --spec-coverage
    description: Include spec progress tracking
    required: false
    type: boolean
  - name: --team
    description: Include per-team-member breakdown
    required: false
    type: boolean
examples:
  - command: gido analyze review
    description: Last 7 days review
  - command: gido analyze review 14d --compare
    description: 2-week review with comparison
  - command: gido analyze review 7d --sponte --spec-coverage
    description: Full review with experiments and specs
related:
  - gido:sponte:status
  - gido:project:status
---

# 주간 리뷰 — 커밋 히스토리, 스펙 진행률, Sponte 실험 결과 종합 분석

주간 회고(retrospective) 시스템. gstack `/retro` + GIDO 스펙/Sponte 통합.

> ⚠️ **코드 리뷰가 아닙니다.** 코드 품질 검토는 `/gido:code:review`를 사용하세요. 이 스킬은 주간 개발 활동(커밋, 스펙 진행률, 실험 결과)을 회고하는 용도입니다.

**MANUAL TRIGGER ONLY**: `/gido:analyze:review` 직접 입력 시만 실행.

## Quick Start

```bash
gido analyze review                       # 이번 주 리뷰
gido analyze review 14d --compare         # 2주 비교
gido analyze review --sponte --spec-coverage  # 풀 리뷰
```

## Pipeline

```
Step 1-9:  gstack 표준 (git data, metrics, hotspots, team)
           → gstack 미설치 시 fallback: git log + git shortlog 직접 실행
Step 10:   스펙 진행률 (GIDO)
Step 11:   Sponte 실험 요약 (GIDO)
Step 12-13: 비교 + 히스토리 저장
Step 14:   Narrative 작성
```

**gstack fallback** (gstack 명령어 없는 환경):
```bash
# Step 1-3 대체
git log --oneline --since="7 days ago" | wc -l          # 커밋 수
git shortlog -sn --since="7 days ago"                   # 기여자별 커밋
git diff --stat HEAD~7 HEAD 2>/dev/null | tail -1        # 변경 규모
```

## GIDO Unique Features

- **Spec Progress**: 이번 주 스펙 진행률 변화 추적
- **Sponte Integration**: 실험 성공/실패 + belief 상태 요약
- **Spec-based Ship of the Week**: 가장 큰 PR에 연결된 스펙 ID 표시
