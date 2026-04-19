---
name: gido:project:status
description: 프로젝트 스펙·구현·품질 현황 요약
cli_command: gido project status [options]
category: project
arguments:
  - name: --verbose
    description: Detailed status information
    required: false
    type: boolean
  - name: --format
    description: Output format (text, json, markdown)
    required: false
    type: string
options:
  - name: --verbose
    description: Show detailed status with per-spec breakdown
    type: boolean
    default: false
  - name: --format
    description: Output format (text, json, markdown)
    type: string
    default: text
  - name: --tier
    description: Filter by tier (mvp, core, product, rfp)
    type: string
    default: all
  - name: --output
    description: Write report to file path
    type: string
    default: stdout
examples:
  - command: gido project status
    description: Show project status
  - command: gido project status --verbose
    description: Show detailed status
related:
  - gido:progress
  - gido:util:list
workflows:
  - name: "Status Check Workflow"
    steps:
      - gido:project:status
      - Review metrics
      - Plan next steps
---

## EARS + RFC 2119 요구사항

🟢 **[G-SFR-PSTAT-001]** MVP
WHEN 사용자가 `gido project status` 커맨드를 실행하면,
시스템은 프로젝트의 스펙 개요, 구현 현황, 품질 메트릭, 최근 활동, 건전성 지표를 **MUST** 출력한다.

🟢 **[G-SFR-PSTAT-002]** MVP
WHEN 사용자가 `--verbose` 플래그를 지정하면,
시스템은 스펙별 상세 분해, 요구사항 카테고리별 현황, 테스트 커버리지, 최근 커밋, 블로커 목록을 **MUST** 추가 표시한다.

🟢 **[G-SFR-PSTAT-003]** MVP
IF `.gido/` 디렉토리가 존재하지 않으면,
시스템은 "No project found — run `gido init` first" 에러 메시지를 출력하고 exit code 1로 **MUST** 종료한다.

🔵 **[G-SFR-PSTAT-004]** Core
WHEN 사용자가 `--format json` 옵션을 지정하면,
시스템은 모든 상태 데이터를 구조화된 JSON 형식으로 **MUST** 출력한다.

🔵 **[G-SFR-PSTAT-005]** Core
WHEN 사용자가 `--tier <tier>` 옵션을 지정하면,
시스템은 해당 티어(mvp/core/product/rfp)의 스펙만 필터링하여 **SHALL** 표시한다.

🟡 **[G-SFR-PSTAT-006]** Product
IF 스펙 디렉토리에 스펙 파일이 0개이면,
시스템은 "No specs found — create one with `gido spec new <name>`" 안내 메시지를 **SHOULD** 출력한다.

---

# /gido:project:status - Project Status

## Overview

Display comprehensive project status including specs, implementation progress, quality metrics, and recent activity.

**Core principle**: One command project status. Know where you stand.

## When to Use

**사용 시점:**
- 작업 세션 시작
- 커밋 전 리뷰
- 상태 미팅
- 프로젝트 건전성 확인
- 스프린트 계획

**사용하지 않을 때:**
- 상세 진행률 추적 (`gido progress` 사용)
- 품질 평가 (`gido quality` 사용)

## CLI Command

```bash
gido project status [options]
```

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--verbose` | flag | Detailed status information | false |
| `--format` | string | Output: text, json, markdown | text |
| `--tier` | string | Filter by tier | All |

## 실행 흐름

```
사용자: gido project status [options]
    ↓
### Step 1: 프로젝트 검증
    .gido/ 디렉토리 존재 확인
    ├─ 존재하지 않음 → 에러: "No project found" (exit 1)
    └─ 존재함 → 계속
    [Gate: .gido/ 미존재 시 즉시 종료]
    ↓
### Step 2: 스펙 수집 및 집계
    .gido/specs/ 디렉토리에서 모든 스펙 파일 로드
    ├─ 스펙 0개 → 안내 메시지 출력 후 종료
    └─ 스펙 존재 → 티어별·상태별 집계
    ↓
    --tier 플래그 지정?
    ├─ YES → 해당 티어만 필터링
    └─ NO  → 전체 티어 포함
    [Gate: --tier 값이 유효하지 않으면 에러 메시지 + exit 1]
    ↓
### Step 3: 메트릭 수집
    구현 현황 (완료/진행중/대기중) 집계
    품질 메트릭 수집 (테스트 커버리지, TRUST+ 점수, 헌법 위반)
    최근 활동 로그 수집
    건전성 지표 계산
    ↓
    --verbose 플래그?
    ├─ YES → 스펙별 상세 분해, 요구사항 카테고리, 커밋 히스토리, 블로커 추가
    └─ NO  → 기본 요약만
    ↓
### Step 4: 출력 포맷팅
    --format 플래그 확인
    ├─ json     → JSON 구조체 출력
    ├─ markdown → Markdown 테이블 출력
    └─ text     → 기본 텍스트 출력 (default)
    ↓
### Step 5: 결과 출력 및 종료
    --output 플래그 지정?
    ├─ YES → 파일에 기록 (경로가 유효하지 않으면 에러)
    └─ NO  → stdout 출력
    [Gate: --format 값이 유효하지 않으면 에러 메시지 + exit 1]
    exit code 0 반환
```

## 금지 사항 (Prohibitions)

- `.gido/` 디렉토리 외부의 파일을 **절대** 수정하지 않는다 (읽기 전용 커맨드)
- 스펙 파일의 내용을 **NEVER** 변경하지 않는다
- 네트워크 요청을 **절대** 수행하지 않는다 — 로컬 데이터만 사용
- 불완전한 데이터를 추측하여 채우지 **않는다** — 수집 실패 시 "N/A"로 표시

## Status Display

### Basic Status

```bash
gido project status
```

**출력:**
```markdown
## GIDO 프로젝트 상태

### 프로젝트: my-project
버전: 0.1.0
최종 업데이트: 2026-02-09 14:30:00

### 스펙 개요
| 티어 | 스펙 | 요구사항 | 구현됨 | 진행률 |
|------|-------|--------------|-------------|----------|
| MVP | 3 | 28 | 28 | 100% |
| Core | 2 | 45 | 12 | 27% |
| Product | 2 | 22 | 0 | 0% |
| **전체** | **7** | **95** | **40** | **42%** |

### 구현 현황
- **완료**: 2개 스펙 (user-auth, database)
- **진행중**: 1개 스펙 (api-core)
- **대기중**: 4개 스펙 (payment, admin-panel, notifications, analytics)

### 품질 메트릭
- **테스트 커버리지**: 79%
- **스펙 준수율**: 100%
- **TRUST+ 5 점수**: 82/100
- **헌법 위반**: 0건

### 최근 활동
- user-auth: 완료 (2026-02-08)
- api-core: 작업 3.2 진행중 (2026-02-09)
- payment: 스펙 생성 (2026-02-07)

### 건전성: 양호
```

### Verbose Status

```bash
gido project status --verbose
```

Includes detailed breakdowns of:
- All specs with status
- Requirements by category
- Test coverage by spec
- Recent commits
- Blockers and issues

## Status Categories

### Spec Status

| Status | Description |
|--------|-------------|
| Draft | Spec written, not approved |
| Review | Under review |
| Approved | Approved for implementation |
| Implemented | Fully implemented and tested |

### Tier Status

| Tier | Status | Action |
|------|--------|--------|
| MVP | 100% Complete | Start Core |
| Core | 27% Complete | Continue Core |
| Product | 0% Complete | Finish Core first |
| RFP | Not started | Later |

## Health Indicators

| Health | Criteria |
|--------|----------|
| Good | MVP complete, quality > 70, no blockers |
| Fair | MVP in progress, quality > 50, minor blockers |
| Poor | MVP incomplete, quality < 50, critical blockers |

## 에러 처리 (Error Handling)

| 에러 상황 | 메시지 | Exit Code | 복구 방법 |
|-----------|--------|-----------|-----------|
| `.gido/` 미존재 | "No project found" | 1 | `gido init` 실행 |
| 스펙 디렉토리 읽기 실패 | "Failed to read specs directory: {원인}" | 2 | 파일 권한 확인 |
| 스펙 파일 파싱 오류 | "Warning: Skipping malformed spec: {파일명}" | 0 (경고) | 해당 스펙 수정 후 재실행 |
| 품질 데이터 수집 실패 | "Quality metrics unavailable — run tests first" | 0 (경고) | `cargo test` 또는 품질 검사 실행 |
| `--tier` 값이 유효하지 않음 | "Invalid tier: {값}. Valid: mvp, core, product, rfp" | 1 | 올바른 티어 값 입력 |
| `--format` 값이 유효하지 않음 | "Invalid format: {값}. Valid: text, json, markdown" | 1 | 올바른 포맷 값 입력 |

## Edge Cases

| 상황 | 동작 |
|------|------|
| 스펙 0개 | 안내 메시지 출력, 빈 테이블 표시 안 함 |
| 모든 스펙이 draft 상태 | 구현 현황 0%, 건전성 "Fair" |
| 매핑 파일 없음 (구현 추적 불가) | "Implementation tracking unavailable" 경고 |
| `.gido/data/trends/` 비어있음 | 최근 활동 섹션 생략 |
| 매우 큰 프로젝트 (스펙 100+) | `--tier` 필터링 권장 안내 |
| TRUST+ 점수 산출 불가 | "N/A" 표시, 에러로 처리하지 않음 |
| 스펙 세트가 일부만 로드 가능한 경우 | 로드 성공한 스펙만 표시하고 실패 대안을 경고로 출력 **SHOULD** |
| 구현 중 스펙 변경 요청이 감지된 경우 | 변경된 스펙 목록을 별도 섹션으로 표시 **SHALL** |
| `--output` 경로에 쓰기 권한 없음 | 에러 메시지 출력 후 stdout 대안으로 폴백 **SHOULD** |

## 최종 출력

커맨드 실행 완료 시 다음을 보장한다:

1. **stdout**: 요청된 포맷(text/json/markdown)으로 프로젝트 상태 출력
2. **stderr**: 경고 메시지 (파싱 오류, 데이터 미수집 등)
3. **exit code**: 성공 시 0, 프로젝트 미초기화 시 1, 읽기 오류 시 2

**JSON 출력 스키마** (`--format json`):
```json
{
  "project": { "name": "string", "version": "string", "updated_at": "ISO8601" },
  "specs": { "total": 0, "by_tier": {}, "by_status": {} },
  "implementation": { "completed": 0, "in_progress": 0, "pending": 0 },
  "quality": { "test_coverage": 0.0, "spec_compliance": 0.0, "trust_score": 0, "violations": 0 },
  "health": "good|fair|poor",
  "recent_activity": []
}
```

## Usage Examples

### Quick Status Check

```bash
gido project status
```

Quick health check.

### MVP Status

```bash
gido project status --tier mvp
```

Shows MVP tier only.

### JSON Export

```bash
gido project status --format json
```

For integration with other tools.

### Markdown Report

```bash
gido project status --format markdown --output STATUS.md
```

Generates status document.

## 에이전트 연동 (Agent Invocation)

`gido project status`는 내부적으로 다음 에이전트를 호출할 수 있다:

| 단계 | 호출 대상 | 목적 |
|------|-----------|------|
| 품질 수집 | `gido:check:quality` 에이전트 호출 | TRUST+ 점수 및 품질 메트릭 수집 |
| 스펙 검증 | `gido:check:spec` Agent 도구 | 스펙 형식 유효성 검증 |
| 갭 분석 | `gido:analyze:gap` 에이전트 호출 | 구현 누락 현황 집계 |

### Agent 도구 상세

- **에이전트 호출 순서**: 스펙 수집 → 품질 에이전트 호출 → 갭 분석 Agent 도구 순서로 실행되며, 각 단계는 독립적으로 실패할 수 있다.
- **에이전트 호출 실패 시**: 해당 섹션을 "N/A"로 표시하고 나머지 섹션은 정상 출력한다. Agent 도구 타임아웃은 60초를 적용 **MUST** 한다.

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:progress` | Detailed progress tracking |
| `/gido:util:list` | List specs and resources |
| `/gido:quality` | Quality assessment |

## Tips

- **Run Daily**: Quick check before starting work
- **Review Trends**: Track progress over time
- **Check Health**: Address Poor status immediately
- **Export Reports**: Use for documentation
- **Verbose for Details**: Get full breakdown when needed

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Status displayed |
| 1 | Project not initialized or invalid arguments |
| 2 | Data read error |
