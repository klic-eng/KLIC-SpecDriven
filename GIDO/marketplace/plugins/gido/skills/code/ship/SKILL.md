---
name: gido:code:ship
description: 스펙 준수 검증 → 품질 게이트 → 테스트 → 버전범프 → CHANGELOG → PR 생성 전체 파이프라인
cli_command: gido code ship [options]
category: code
arguments:
  - name: --spec
    description: Target spec to ship (default: all changed specs)
    required: false
    type: string
  - name: --tier
    description: Target tier threshold (mvp|core|product|rfp)
    required: false
    type: string
  - name: --skip-review
    description: Skip pre-landing review (NOT recommended)
    required: false
    type: boolean
  - name: --skip-tests
    description: Skip test execution (ONLY for doc-only changes)
    required: false
    type: boolean
  - name: --dry-run
    description: Preview all steps without executing
    required: false
    type: boolean
  - name: --base
    description: Override base branch detection
    required: false
    type: string
  - name: --version-bump
    description: Force version bump level (micro|patch|minor|major)
    required: false
    type: string
examples:
  - command: gido code ship
    description: Ship all changes with full pipeline
  - command: gido code ship --spec user-auth --tier mvp
    description: Ship specific spec at MVP tier
  - command: gido code ship --dry-run
    description: Preview ship pipeline without executing
  - command: gido code ship --skip-tests
    description: Ship doc-only changes without running tests
related:
  - gido:code:create
  - gido:code:review
  - gido:code:fix
  - gido:check:gate
  - gido:analyze:gap
  - gido:verify
workflows:
  - name: "Ship Pipeline"
    steps:
      - gido:code:review
      - gido:check:gate --strict
      - gido:code:ship
---

# /gido:code:ship - Spec-Governed Ship Pipeline

## Overview

스펙 준수 검증부터 PR 생성까지의 전체 출하 파이프라인.
gstack의 `/ship`에서 영감받았으나, **GIDO는 스펙이 통제하고 자동화가 실행한다**.

> **Core Principle**: "Specs govern, automation executes."
> 코드가 스펙 범위를 벗어나면 출하 불가. 모든 자동화는 스펙 준수 하에 실행.

## When to Use

- **Use when:**
  - Feature branch의 구현이 완료되어 PR을 만들 때
  - "출하", "배포", "PR 만들어", "ship"이라고 말할 때
  - 코드 리뷰가 통과되어 merge 준비가 되었을 때
  - `gido code create` / `gido code fix` 완료 후
- **Don't use when:**
  - 아직 구현 중일 때 → `gido:code:create` 사용
  - 리뷰만 필요할 때 → `gido:code:review` 사용
  - 버그 수정만 필요할 때 → `gido:code:fix` 사용

## CLI Command

```bash
gido code ship [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `--spec` | string | no | 출하할 특정 스펙 (기본: 변경된 모든 스펙) |
| `--tier` | string | no | 출하 티어 임계값 |
| `--skip-review` | boolean | no | Pre-landing 리뷰 건너뛰기 (권장 안 함) |
| `--skip-tests` | boolean | no | 테스트 건너뛰기 (문서 전용 변경만) |
| `--dry-run` | boolean | no | 실행 없이 미리보기 |
| `--base` | string | no | 베이스 브랜치 수동 지정 |
| `--version-bump` | string | no | 버전 범프 수준 강제 지정 |

## Execution Flow

```
Step 0: 베이스 브랜치 감지
    ↓
Step 1: 스펙 준수 검사 ← GIDO UNIQUE
    ├── 변경 파일이 스펙 범위 내인지 검증
    ├── 미매핑 변경 → "이 변경의 스펙 ID는?" 질문
    └── 스펙 범위 벗어남 → BLOCK (사용자 확인)
    ↓
Step 2: 품질 게이트
    ├── gido ci gate --strict
    ├── gido check gate --strict
    ├── TRUST+ 점수 ≥ 0.7 확인
    └── 시크릿 하드코딩 검사
    ↓
Step 3: 베이스 브랜치 머지
    ├── git fetch origin <base> && git merge origin/<base>
    └── 충돌 시 STOP, 사용자에게 표시
    ↓
Step 4: 테스트 실행
    ├── 프로젝트 타입 자동 감지 (Cargo.toml / package.json / etc.)
    ├── 테스트 실패 시: in-branch vs pre-existing 분류
    ├── in-branch 실패 → STOP, 수정 필요
    └── pre-existing 실패 → 사용자에게 선택권
    ↓
Step 5: 테스트 커버리지 감사
    ├── 변경된 모든 코드 경로 추적
    ├── 기존 테스트와 매핑
    ├── 커버리지 기준: 80%+
    └── 회귀 테스트 자동 작성 (IRON LAW)
    ↓
Step 6: Pre-Landing 리뷰 (skip-review가 아니면)
    ├── SQL/데이터 안전성 1차 패스
    ├── 보안/인증 2차 패스
    └── AUTO-FIX 항목 자동 수정 후 재실행 필요 시 STOP
    ↓
Step 7: 버전 범프
    ├── VERSION 파일 읽기 (없으면 건너뛰기)
    ├── diff 크기로 자동 결정:
    │   < 50 lines → MICRO
    │   50-200 lines → PATCH
    │   200+ lines → 사용자 질문 (MINOR/MAJOR)
    └── Cargo.toml version 동기화 (Rust 프로젝트)
    ↓
Step 8: CHANGELOG 자동 생성
    ├── git log <base>..HEAD 에서 커밋 수집
    ├── 스펙 ID 기반 분류: Added / Changed / Fixed / Removed
    ├── 각 항목에 연결된 스펙 ID 표기
    └── 날짜 + 버전 헤더 삽입
    ↓
Step 9: 스펙 상태 업데이트 ← GIDO UNIQUE
    ├── 출하된 스펙의 frontmatter: status → implemented
    ├── 구현 티어별 완료 표시
    └── 매핑 파일 업데이트
    ↓
Step 10: 커밋 (bisectable chunks)
    ├── Infrastructure → Models → Controllers → VERSION + CHANGELOG
    ├── 각 커밋은 독립적으로 유효 (broken imports 금지)
    └── 최종 커밋에만 버전 태그
    ↓
Step 11: 검증 게이트 (IRON LAW)
    ├── Step 4 이후 코드가 변경되었으면 재테스트
    ├── "Should work now" → 실행하라. "확신한다" → 증거를 보여라.
    └── 실패 시 STOP, Step 4로 복귀
    ↓
Step 12: Push + PR 생성
    ├── git push -u origin <branch>
    ├── gh pr create (종합 바디 포함)
    └── PR 바디 구조:
        ## Summary (스펙 기반)
        ## Spec Coverage (매핑 결과)
        ## Quality Gate Results
        ## Test Results
        ## Test plan
```

## Step Details

### Step 0: Base Branch Detection

```bash
# PR이 이미 있으면 base 참조
BASE=$(gh pr view --json baseRefName -q .baseRefName 2>/dev/null)
# 없으면 repo default
BASE=${BASE:-$(gh repo view --json defaultBranchRef -q .defaultBranchRef.name 2>/dev/null)}
# 최종 폴백
BASE=${BASE:-main}
```

base 브랜치 위에 있으면 중단: "You're on the base branch. Ship from a feature branch."

### Step 1: Spec Compliance Check (GIDO Unique)

스펙 준수는 GIDO의 핵심 차별화다. 이 단계가 없으면 gstack과 같다.

1. `git diff <base>...HEAD --name-only` 로 변경 파일 수집
2. `gido analyze mapping` 으로 기존 스펙-코드 매핑 조회
3. 각 변경 파일을 매핑된 스펙에 대조:
   - **매핑된 스펙 내 변경**: PASS
   - **매핑되지 않은 새 파일**: 스펙 ID 질문
   - **스펙 범위 밖 변경**: BLOCK + 사용자 확인
4. 스펙의 티어가 목표 티어 내인지 확인

**출력 예시:**
```
📋 Spec Compliance Check
┌──────────────────┬───────────┬────────────────────┐
│ File             │ Spec      │ Status             │
├──────────────────┼───────────┼────────────────────┤
│ src/auth.rs      │ user-auth │ ✅ In scope        │
│ src/token.rs     │ user-auth │ ✅ In scope        │
│ src/logger.rs    │ ???       │ ⚠️  Unmapped       │
│ src/admin.rs     │ admin-ui  │ ❌ Exceeds tier    │
└──────────────────┴───────────┴────────────────────┘
```

### Step 4: Test Execution

프로젝트 타입 자동 감지:

| 감지 파일 | 테스트 명령 |
|-----------|------------|
| `Cargo.toml` | `cargo test 2>&1` |
| `package.json` | `npm test 2>&1` |
| `go.mod` | `go test ./... 2>&1` |
| `pyproject.toml` | `pytest 2>&1` |
| `Gemfile` | `bundle exec rake test 2>&1` |

**Test Failure Triage:**
1. 각 실패를 **in-branch** vs **pre-existing** 로 분류
2. In-branch: 반드시 수정. STOP.
3. Pre-existing:
   - solo 모드: A) 지금 수정 B) P0 TODO C) 건너뛰기
   - collaborative: A) 지금 수정 B) blame + issue C) P0 TODO D) 건너뛰기

### Step 5: Coverage Audit

**REGRESSION RULE (IRON LAW)**: 커버리지 감사에서 회귀(이전에 작동하던 코드가 diff로 깨진 것)를 발견하면, 회귀 테스트를 **즉시 작성**. 질문 없이. 건너뛰기 없이.

우선순위:
1. 에러 핸들러 (최우선)
2. 비즈니스 로직
3. API 엔드포인트
4. 순수 함수

### Step 8: CHANGELOG Format

```markdown
## [X.Y.Z] - 2026-04-11

### Added
- **[G-SFR-AUTH-001]** JWT 토큰 발급 로직 (#abc1234)

### Changed
- **[G-SFR-AUTH-003]** 토큰 만료 처리 개선 (#def5678)

### Fixed
- **[G-SFR-AUTH-005]** 리프레시 토큰 경쟁 상태 수정 (#ghi9012)
```

각 항목에 스펙 ID(`[G-SFR-XXX-NNN]`)를 포함한다. 이것이 GIDO CHANGELOG의 차별점이다.

### Step 10: Bisectable Commits

변경을 논리적 커밋으로 그룹화:

| 순서 | 내용 | 규칙 |
|------|------|------|
| 1 | Infrastructure (설정, 의존성) | 독립 실행 가능 |
| 2 | Models + 테스트 | 같은 커밋 |
| 3 | Services + 테스트 | 같은 커밋 |
| 4 | Controllers/Views + 테스트 | 같은 커밋 |
| 5 | VERSION + CHANGELOG + 스펙 상태 | 최종 커밋 |

- 50줄 미만 + 4파일 미만이면 단일 커밋 허용
- 각 커밋은 독립적으로 유효해야 함 (broken imports 금지)

### Step 12: PR Body Template

```markdown
## Summary
- **Spec**: user-auth (MVP tier)
- Changes: {스펙 기반 요약}

## Spec Coverage
| Spec ID | Requirement | Status |
|---------|------------|--------|
| G-SFR-AUTH-001 | JWT 발급 | ✅ Implemented |
| G-SFR-AUTH-003 | 만료 처리 | ✅ Implemented |

## Quality Gate
- TRUST Score: 0.82 (≥ 0.7 ✅)
- Test Coverage: 85% (≥ 80% ✅)
- Secrets: None found ✅
- Critical Violations: 0 ✅

## Test Results
- Cargo: 47 tests passed, 0 failed
- Coverage: 85.2%

## Test plan
- [ ] All unit tests pass
- [ ] Integration tests pass
- [ ] Manual smoke test on staging
```

## Important Rules

- **절대 테스트를 건너뛰지 않는다** (doc-only 변경 제외)
- **절대 force push 하지 않는다**
- **스펙 범위 밖 변경은 사용자 확인 없이 출하하지 않는다**
- **"아마 작동할 것"이라고 말하지 말고, 실행해서 보여라**
- **버전 범프 없이 CHANGELOG를 작성하지 않는다**
- **CHANGELOG 항목에 반드시 스펙 ID를 포함한다**
- **회귀 테스트는 질문 없이 즉시 작성한다** (IRON LAW)
- **검증 게이트 없이 push 하지 않는다** (IRON LAW)
- **스펙 status → implemented 업데이트는 출하 후 반드시 수행한다**

## Step Failure Handling

| Step | Failure | Action |
|------|---------|--------|
| Step 1 (Spec) | 범위 밖 변경 | BLOCK + 사용자 확인 |
| Step 2 (Quality) | 게이트 불통과 | BLOCK + 수정 가이드 |
| Step 3 (Merge) | 충돌 | STOP + 충돌 표시 |
| Step 4 (Tests) | in-branch 실패 | STOP + 수정 필요 |
| Step 5 (Coverage) | 회귀 발견 | 자동 테스트 작성 + 재실행 |
| Step 6 (Review) | AUTO-FIX 있음 | 수정 후 STOP + 재실행 필요 |
| Step 11 (Verify) | 코드 변경 후 실패 | STOP + Step 4로 복귀 |

## Related Commands

| Command | Purpose |
|---------|---------|
| `gido code create` | 스펙 → TDD 코드 생성 |
| `gido code review` | 코드 리뷰 |
| `gido code fix` | 품질 이슈 자동 수정 |
| `gido check gate --strict` | 품질 게이트 검사 |
| `gido analyze gap` | 갭 분석 |
| `gido analyze mapping` | 스펙-코드 매핑 |
| `gido ci gate` | CI 품질 게이트 |

## Workflow Context

```mermaid
graph LR
    A[gido:code:create] --> B[gido:code:review]
    B --> C{리뷰 통과?}
    C -->|Yes| D[gido:code:ship]
    C -->|No| E[gido:code:fix]
    E --> B
    D --> F[PR Created]
    D --> G[Spec → implemented]
    D --> H[CHANGELOG Updated]
```

## Tips

- **dry-run 먼저**: 처음 사용 시 `--dry-run`으로 파이프라인 미리보기
- **스펙 범위 확인**: ship 전에 `gido analyze mapping`으로 매핑 상태 확인
- **품질 게이트 미리 확인**: `gido check gate --strict`로 사전 검증
- **티어별 출하**: `--tier mvp`로 MVP 범위만 출하 가능
- **doc-only**: 문서만 변경 시 `--skip-tests`로 빠른 출하

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "You're on the base branch" | feature 브랜치에서 실행 |
| Spec compliance BLOCK | `gido analyze mapping`으로 매핑 확인 후 스펙 범위 조정 |
| Quality gate 실패 | `gido check gate --strict` 결과에서 실패 항목 확인 |
| 테스트 실패 | in-branch 실패인지 pre-existing인지 확인 후 적절히 대응 |
| merge 충돌 | 수동으로 충돌 해결 후 재실행 |
| `gh` 명령어 없음 | `gh auth login` 후 재시도 |
| VERSION 파일 없음 | VERSION 파일 없으면 버전 범프 단계 건너뜀 |
