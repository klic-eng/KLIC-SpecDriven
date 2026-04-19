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
related:
  - gido:code:create
  - gido:code:review
  - gido:code:fix
  - gido:check:gate
  - gido:verify
workflows:
  - name: "Ship Pipeline"
    steps:
      - gido:code:review
      - gido:check:gate --strict
      - gido:code:ship
---

# /gido:code:ship

스펙 준수 검증부터 PR 생성까지의 전체 출하 파이프라인.

**MANUAL TRIGGER ONLY**: 사용자가 `/gido:code:ship`을 직접 입력했을 때만 실행.

## Quick Start

```bash
gido code ship              # 전체 파이프라인 실행
gido code ship --dry-run    # 미리보기
gido code ship --spec user-auth --tier mvp  # 특정 스펙만
```

## Pipeline Steps

```
Step 0:  베이스 브랜치 감지 (git/gh)
Step 1:  스펙 준수 검사 (GIDO 고유)
Step 2:  품질 게이트 (gido ci gate --strict)
Step 3:  베이스 브랜치 머지
Step 4:  테스트 실행 + 실패 분류
Step 5:  커버리지 감사 + 회귀 테스트
Step 6:  Pre-landing 리뷰
Step 7:  버전 범프 (VERSION + Cargo.toml)
Step 8:  CHANGELOG 자동 생성 (스펙 ID 포함)
Step 9:  스펙 상태 → implemented 업데이트
Step 9.5: Git Trailer 생성 (K-EVIDENCE 정렬)
Step 10: Bisectable 커밋 그룹핑
Step 11: 검증 게이트 (IRON LAW)
Step 12: Push + PR 생성
```

## Key Principles

- **Specs govern, automation executes** — 스펙 범위 밖 변경은 출하 불가
- **IRON LAW** — 회귀 테스트는 질문 없이 즉시 작성
- **Evidence over claims** — "작동한다"가 아니라 테스트 통과 로그를 보여라
- **Never force push** — 절대 force push 하지 않는다

## Step 9.5: Git Trailer 생성 (K-EVIDENCE 정렬)

커밋 전 구조화된 git 트레일러를 생성한다.

**필수 트레일러:**
- `Confidence`: high/medium/low (K-EVID-006: 확신 수준 ≤ 증거 강도)
- `Scope-risk`: narrow/medium/wide (K-EVID-007: 범위를 명시)

**선택 트레일러 (해당 시):**
- `Constraint`: 솔루션을 형성한 기술적 제약
- `Rejected`: 검토 후 기각된 접근법과 사유
- `Directive`: 의도적 베스트 프랙티스 이탈과 정당화
- `Not-tested`: 테스트되지 않은 항목 (K-EVID-002: "작동한다" 대신 실제 테스트 항목 명시)

**Confidence 자동 판단 기준:**

| 증거 | Confidence |
|------|-----------|
| 전체 테스트 통과, 커버리지 ≥ 90% | high |
| 전체 테스트 통과, 커버리지 ≥ 80% | medium |
| 일부 테스트 실패 또는 커버리지 < 80% | low |

**Scope-risk 자동 판단 기준:**

| 변경 패턴 | Scope-risk |
|----------|-----------|
| 단일 함수/모듈 수정 | narrow |
| 크로스 모듈 리팩토링 | medium |
| 아키텍처 수준 변경 | wide |

**리뷰에서 자동 수집:**
- code review에서 HIGH/CRITICAL 이슈가 지연된 경우 → `Not-tested`에 포함
- TODO/FIXME 주석에 기각된 접근법이 있는 경우 → `Rejected`에 포함
