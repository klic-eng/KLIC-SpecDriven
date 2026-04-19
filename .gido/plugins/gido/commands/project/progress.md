---
name: gido:project:progress
description: 진행률 (기도북)
cli_command: gido project status [feature] [options]
category: project
arguments:
  - name: feature
    description: Specific feature for detailed progress
    required: false
    type: string
  - name: --detailed
    description: Show detailed progress with task breakdown
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
examples:
  - command: gido progress
    description: Show overall project progress
  - command: gido progress media-gallery --detailed
    description: Show detailed progress for media-gallery
  - command: gido progress --format json
    description: Export progress as JSON
related:
  - gido:project:status
  - gido:util:list
  - gido:spec
workflows:
  - name: "Progress Workflow"
    steps:
      - gido:progress
      - Identify incomplete items
      - Plan next steps
      - Continue implementation
---

# /gido:progress - Project Progress (기도북)

## Overview

View project and feature progress. Track spec implementation status, task completion, and test coverage.

**Core principle**: Visibility drives progress. See what's done and what's next.

**기도북 (Prayer Book)** = Spec dashboard

## When to Use

**사용 시점:**
- 프로젝트 상태 확인
- 기능 진행률 검토
- 다음 단계 계획
- 스프린트 리뷰
- 상태 미팅

**사용하지 않을 때:**
- 전체 스펙 목록 (`gido util list specs` 사용)
- 품질 확인 (`gido quality` 사용)

## CLI Command

```bash
gido project status [feature] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `feature` | string | No | Specific feature for detailed progress |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--detailed` | flag | Show detailed task breakdown | false |
| `--format` | string | Output: text, json, markdown | text |
| `--tier` | string | Filter by tier (mvp, core, product, rfp) | All |
| `--sort` | string | Sort by: name, status, progress | status |

## Progress Display

### Overall Progress

```bash
gido progress
```

**출력:**
```markdown
## GIDO 기도북 - 프로젝트 진행률

### 기능 개요

| 기능 | 티어 | 상태 | 진행률 | 작업 | 커버리지 |
|---------|------|--------|----------|-------|----------|
| user-auth | MVP | ✅ 완료 | 100% | 5/5 | 87% |
| database | MVP | ✅ 완료 | 100% | 3/3 | 92% |
| api-core | MVP | 🔄 진행중 | 80% | 12/15 | 72% |
| media-gallery | MVP | 🔄 진행중 | 67% | 4/6 | 65% |
| payment | Core | 📝 초안 | 0% | 0/8 | - |
| admin-panel | Core | 📝 초안 | 0% | 0/10 | - |
| notifications | Product | ⏳ 계획됨 | 0% | 0/6 | - |
| analytics | Product | ⏳ 계획됨 | 0% | 0/4 | - |

### 요약
- **전체 기능**: 8개
- **완료**: 2개 (25%)
- **진행중**: 2개 (25%)
- **대기중**: 4개 (50%)
- **전체 진행률**: 43%

### 티어별 진행률
| 티어 | 기능 | 완료 | 진행중 | 대기중 |
|------|----------|----------|-------------|--------|
| MVP | 4 | 2 (50%) | 2 (50%) | 0 |
| Core | 2 | 0 | 0 | 2 (100%) |
| Product | 2 | 0 | 0 | 2 (100%) |

### 품질 메트릭
- **평균 커버리지**: 79%
- **스펙 준수율**: 100%
- **헌법 위반**: 0건
- **TRUST+ 5 점수**: 82/100

### 다음 단계
1. api-core 완료 (남은 작업 3개)
2. media-gallery 완료 (남은 작업 2개)
3. payment 구현 시작
```

### Detailed Feature Progress

```bash
gido progress media-gallery --detailed
```

**출력:**
```markdown
## media-gallery - 상세 진행률

### 상태: 🔄 진행중 (67%)

### 요구사항 현황
| ID | 티어 | 요구사항 | 상태 | 구현 위치 |
|----|------|-------------|--------|----------------|
| G-SFR-MEDIA-001 | MVP | 이미지 업로드 | ✅ | src/upload.rs:42 |
| G-SFR-MEDIA-002 | MVP | 이미지 리사이징 | ✅ | src/resize.rs:15 |
| G-SFR-MEDIA-003 | MVP | 메타데이터 추출 | 🔄 | src/metadata.rs:8 |
| G-SFR-MEDIA-004 | MVP | 썸네일 생성 | ⏳ | - |
| G-DAR-MEDIA-001 | MVP | 저장소 스키마 | ✅ | migrations/001.sql |
| G-SER-MEDIA-001 | MVP | 파일 크기 제한 | 🔄 | src/validate.rs:22 |

### 작업 분석
| 작업 | 상태 | RED | GREEN | REFACTOR | 커버리지 |
|------|--------|-----|-------|----------|----------|
| 1. 업로드 엔드포인트 | ✅ | ✅ | ✅ | ✅ | 85% |
| 2. 리사이징 서비스 | ✅ | ✅ | ✅ | ✅ | 92% |
| 3. 메타데이터 파서 | 🔄 | ✅ | 🔄 | - | 45% |
| 4. 썸네일 생성기 | ⏳ | ❌ | - | - | 0% |
| 5. 저장소 백엔드 | ✅ | ✅ | ✅ | ✅ | 88% |
| 6. 검증 미들웨어 | 🔄 | ✅ | ✅ | - | 72% |

### TDD 진행률
- **RED**: 6/6 테스트 작성 완료 ✅
- **GREEN**: 4/6 테스트 통과 (67%)
- **REFACTOR**: 3/6 리팩토링 완료 (50%)

### 차단 요소
- ⚠️ 작업 3: 이미지 형식 스펙 대기중
- ⚠️ 작업 4: 작업 3에 의해 차단됨

### 예상 완료일
- **남은 작업**: 2개
- **예상 작업량**: 4시간
- **목표 일자**: 2026-02-11
```

## Status Indicators

| Status | Icon | Description |
|--------|------|-------------|
| Complete | ✅ | All requirements implemented |
| In Progress | 🔄 | Implementation in progress |
| Draft | 📝 | Spec written, not started |
| Planned | ⏳ | Scheduled, not started |
| Blocked | 🚫 | Blocked by dependencies |

## Progress Calculation

```
Feature Progress = (Implemented Requirements / Total Requirements) × 100
Task Progress = (Completed Tasks / Total Tasks) × 100
Overall Progress = (Sum of Feature Progress / Total Features)
```

## Usage Examples

### Quick Overview

```bash
gido progress
```

Shows all features at a glance.

### MVP Progress Only

```bash
gido progress --tier mvp
```

Shows MVP tier progress.

### Sorted by Status

```bash
gido progress --sort progress
```

Shows features in completion order.

### Export Progress

```bash
gido progress --format json --output progress.json
```

Exports for reporting dashboards.

### Markdown Report

```bash
gido progress --format markdown --output PROGRESS.md
```

Generates documentation.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:project:status` | Project status summary |
| `/gido:util:list` | List specs and resources |
| `/gido:spec` | View/edit spec |

## Tips

- **Review Regularly**: Check progress weekly or bi-weekly
- **Use Detailed Mode**: Get full task breakdown for features
- **Track Blockers**: Identify and resolve dependencies
- **Export Reports**: Use `--format json` for dashboards
- **Sort by Progress**: See what's closest to completion

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "No progress data" | Run `gido project init` first |
| "Tasks not showing" | Check tasks.md in spec directory |
| "Coverage not found" | Run tests first |
| "Outdated progress" | Run `gido analyze sync` to update |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Progress displayed | Review output |
| 1 | Feature not found | Check feature name |
| 2 | No progress data | Initialize project first |

## Progress Tracking

### Automatic Updates

Progress updates automatically when:
- Tests pass (GREEN status)
- Requirements implemented
- Specs validated

### Manual Updates

Update task status in `tasks.md`:
```markdown
## Tasks
- [x] Task 1 - Complete
- [ ] Task 2 - In progress
- [ ] Task 3 - Pending
```

### Progress Sources

Progress data comes from:
1. **Spec files** - Requirements and status
2. **tasks.md** - Task completion
3. **Test results** - Coverage data
4. **Mapping data** - Implementation status

## Dashboard Integration

Web dashboard shows real-time progress:
```bash
gido web start
# Visit http://localhost:5555
```

Dashboard includes:
- Progress charts
- Burndown graphs
- Trend analysis
- Blocker alerts
