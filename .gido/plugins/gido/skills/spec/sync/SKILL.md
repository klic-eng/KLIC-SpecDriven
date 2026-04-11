---
name: gido:spec:sync
description: 출하 후 스펙/문서 동기화 — 코드 변경을 스펙에 반영하고 문서 업데이트
cli_command: gido spec sync [options]
category: spec
arguments:
  - name: --spec
    description: Target spec to sync (default: all changed)
    required: false
    type: string
  - name: --docs
    description: Also sync project docs (README, ARCHITECTURE, etc.)
    required: false
    type: boolean
  - name: --changelog-polish
    description: Polish CHANGELOG voice
    required: false
    type: boolean
  - name: --todos
    description: Sync TODOS.md
    required: false
    type: boolean
  - name: --dry-run
    description: Preview without making changes
    required: false
    type: boolean
  - name: --auto
    description: Auto-apply safe changes, ask only for risky ones
    required: false
    type: boolean
examples:
  - command: gido spec sync
    description: Sync all changed specs with code
  - command: gido spec sync --docs --changelog-polish --todos
    description: Full post-ship sync including docs
  - command: gido spec sync --spec user-auth --dry-run
    description: Preview sync for specific spec
  - command: gido spec sync --auto
    description: Auto-apply safe changes
related:
  - gido:code:ship
  - gido:analyze:gap
  - gido:analyze:sync
  - gido:analyze:diff
workflows:
  - name: "Post-Ship Sync"
    steps:
      - gido:code:ship
      - gido:spec:sync --docs --changelog-polish --todos --auto
---

# /gido:spec:sync - Post-Ship Spec & Doc Synchronization

## Overview

코드 출하 후 **스펙과 문서를 실제 코드 상태와 동기화**.
gstack의 `/document-release`에서 영감받았으나, GIDO는 **스펙 중심** 동기화가 핵심 차별점.

> **Core Principle**: "코드가 진실이다. 스펙과 문서는 코드를 따라야 한다."
> 반대 방향(문서→코드)이 아니다. 출하된 코드를 기준으로 스펙과 문서를 업데이트.

## When to Use

- **Use when:**
  - `gido:code:ship` 완료 후 자동 실행
  - 코드 변경이 스펙에 반영되지 않았을 때
  - "문서 업데이트해"라고 말할 때
  - PR 머지 후 문서 정리
- **Don't use when:**
  - 아직 출하 전 → `gido:code:ship` 사용
  - 스펙을 먼저 수정해야 할 때 → `gido spec edit` 사용

## CLI Command

```bash
gido spec sync [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `--spec` | string | no | 동기화할 특정 스펙 |
| `--docs` | boolean | no | 프로젝트 문서도 동기화 |
| `--changelog-polish` | boolean | no | CHANGELOG 어조 다듬기 |
| `--todos` | boolean | no | TODOS.md 동기화 |
| `--dry-run` | boolean | no | 변경 없이 미리보기 |
| `--auto` | boolean | no | 안전한 변경 자동 적용 |

## Execution Flow

```
Step 0: Pre-flight
    ├── 베이스 브랜치 감지
    ├── git diff <base>...HEAD --stat 수집
    └── 변경된 파일 목록 수집
    ↓
Step 1: 스펙-코드 동기화 ← GIDO UNIQUE
    ├── 각 변경 파일을 매핑된 스펙에 대조
    ├── 스펙 requirements.md의 요구사항이 코드에 반영되었는지 검증
    ├── 새 요구사항 발견 → 스펙에 추가 제안
    ├── 제거된 기능 → 스펙에서 제거 제안
    └── 스펙 frontmatter 업데이트 (status, version, tier)
    ↓
Step 2: 매핑 업데이트
    ├── .gido/mappings/requirements.toml 동기화
    ├── 새 파일 → 스펙에 매핑 제안
    ├── 삭제된 파일 → 매핑에서 제거
    └── 함수 스캔 업데이트
    ↓
Step 3: 프로젝트 문서 감사 (--docs 시)
    ├── README.md: 기능, 설치, 예시가 최신인지
    ├── ARCHITECTURE.md: 다이어그램, 설계 결정이 정확한지
    ├── CONTRIBUTING.md: 새 기여자가 따라할 수 있는지
    ├── CLAUDE.md: 프로젝트 구조가 파일 트리와 일치하는지
    └── 각 파일을 diff와 교차 검증
    ↓
Step 4: 자동 업데이트 적용 (--auto 시)
    ├── 안전한 변경 (자동):
    │   ├── 사실적 정보 수정 (버전, 경로, 카운트)
    │   ├── 테이블/리스트에 항목 추가
    │   ├── 만료된 참조 업데이트
    │   └── 스펙 ID 보충
    └── 위험한 변경 (질문):
        ├── 서술/철학 변경
        ├── 섹션 제거
        ├── 대규모 재작성
        └── 보안 모델 설명 수정
    ↓
Step 5: CHANGELOG 어조 다듬기 (--changelog-polish 시)
    ├── 전체 CHANGELOG 읽기
    ├── 기존 항목의 어조만 수정 (절대 삭제/재생성 금지)
    ├── "사용자가 할 수 있는 것"을 앞에 배치
    ├── 구현 세부사항은 "### For contributors"로 분리
    └── 판매 테스트: "사용자가 '좋네, 써봐야겠다'라고 할 것인가?"
    ↓
Step 6: TODOS 동기화 (--todos 시)
    ├── 완료된 TODO 항목 감지 (diff와 교차)
    ├── TODO/FIXME/HACK/XXX 주석 스캔 → 새 TODO 제안
    ├── 보수적으로 판단 (확실한 완료만 이동)
    └── 완료 항목을 ## Completed로 이동
    ↓
Step 7: 교차 문서 일관성 검사
    ├── README 기능 ↔ CLAUDE.md 설명 일치
    ├── CHANGELOG 버전 ↔ VERSION 파일 일치
    ├── 스펙 상태 ↔ 매핑 데이터 일치
    └── 발견 가능성: 모든 문서가 README 또는 CLAUDE.md에서 도달 가능한지
    ↓
Step 8: 결과 출력
    ├── 변경된 파일 목록
    ├── 변경 내용 요약
    └── health 상태 테이블
```

## Step 1 Details: Spec-Code Sync (GIDO Unique)

스펙 동기화는 GIDO만의 핵심 기능이다.

### Sync Types

| 타입 | 트리거 | 액션 |
|------|--------|------|
| **Requirement Implemented** | 코드에 스펙 ID 구현 발견 | 스펙 상태 → ✅ |
| **New Requirement** | 코드에 새 기능, 매핑 없음 | 스펙에 요구사항 추가 제안 |
| **Requirement Changed** | 코드 동작이 스펙과 다름 | 스펙 수정 제안 |
| **Requirement Removed** | 코드에서 기능 제거됨 | 스펙에서 제거 제안 |
| **Tier Progress** | 하위 티어 완료 | 다음 티어 활성화 |

### Sync Output Example

```
📋 Spec-Code Sync Report

## user-auth
┌──────────────────┬──────────┬──────────────────────────┐
│ Requirement      │ Status   │ Action                   │
├──────────────────┼──────────┼──────────────────────────┤
│ G-SFR-AUTH-001   │ ✅ Synced│ Already implemented      │
│ G-SFR-AUTH-002   │ 📝 New   │ Add to spec (found code) │
│ G-SFR-AUTH-003   │ ⚠️ Drift │ Spec says X, code does Y │
│ G-SFR-AUTH-004   │ ❌ Gone  │ Code removed, update?    │
└──────────────────┴──────────┴──────────────────────────┘

Sync rate: 92% (12/13 requirements aligned)
```

### Data Sources

- **Code scanning**: `gido analyze gap` 결과
- **Mapping data**: `.gido/mappings/requirements.toml`
- **Spec files**: `.gido/specs/*/requirements.md`
- **Git diff**: `git diff <base>...HEAD`

## Step 3 Details: Doc Audit Heuristics

| 파일 | 검증 항목 | 보수성 |
|------|-----------|--------|
| README.md | 기능 목록, 설치 명령, 예시 | 낮음 (사실적) |
| ARCHITECTURE.md | 다이어그램, 설계 결정 | **높음** (철학 변경 위험) |
| CONTRIBUTING.md | 설정 단계가 작동하는지 | 중간 |
| CLAUDE.md | 구조가 파일 트리와 일치 | 낮음 |
| CHANGELOG.md | 버전, 날짜, 스펙 ID | **절대 재생성 금지** |

## Step 5: CHANGELOG Rules (CRITICAL)

이 규칙은 실제 프로덕션 사고에서 비롯되었다:

1. **절대 CHANGELOG 항목을 덮어쓰지 않는다** (CRITICAL)
2. 기존 항목 내에서만 **어조 수정** 가능
3. 절대 삭제, 재정렬, 재생성 금지
4. 항목이 잘못된 것 같으면 → 질문, **자동 수정 금지**
5. 반드시 `Edit` 도구 사용 (`old_string` 정확 매치)
6. `Write` 도구는 CHANGELOG.md에 **절대 사용 금지**

## Step 8: Health Summary Output

```
📄 Documentation Health
┌──────────────────┬──────────────┬──────────────────────┐
│ File             │ Status       │ Details              │
├──────────────────┼──────────────┼──────────────────────┤
│ requirements.md  │ Updated      │ 2 requirements added │
│ requirements.toml│ Synced       │ 3 mappings updated   │
│ README.md        │ Current      │ No changes needed    │
│ CHANGELOG.md     │ Polished     │ Voice updated        │
│ TODOS.md         │ Updated      │ 1 completed, 2 new   │
│ VERSION          │ Current      │ Already bumped       │
└──────────────────┴──────────────┴──────────────────────┘
```

Status values: Updated, Current, Voice polished, Not bumped, Already bumped, Skipped

## Important Rules

- **읽기 먼저, 수정 나중** — 반드시 파일을 먼저 읽고 수정
- **CHANGELOG 절대 덮어쓰기 금지** (CRITICAL)
- **VERSION 자동 범프 금지** — 반드시 질문
- **스펙 동기화는 보수적으로** — 확실한 것만 자동, 나머지는 질문
- 변경 내용을 명시적으로 — "무엇이 변경되었는지" 표시
- 발견 가능성 중요 — 모든 문서가 README 또는 CLAUDE.md에서 도달 가능해야 함
- 어조: 친근하고 사용자 중심, 모호하지 않게

## Related Commands

| Command | Purpose |
|---------|---------|
| `gido code ship` | 출하 파이프라인 |
| `gido analyze gap` | 갭 분석 |
| `gido analyze sync` | 동기화 상태 분석 |
| `gido analyze diff` | 스펙 변경 diff |
| `gido analyze mapping` | 매핑 관리 |

## Workflow Context

```mermaid
graph LR
    A[gido:code:ship] --> B[gido:spec:sync --auto]
    B --> C{변경 있음?}
    C -->|Yes| D[Commit & Push]
    C -->|No| E[All synced]
    D --> F[PR body update]
```

## Tips

- **--auto로 대부분 처리**: 안전한 변경은 자동, 위험한 것만 질문
- **ship 다음에 바로 실행**: `gido spec sync --docs --auto`
- **CHANGELOG 다듬기**: `--changelog-polish`로 어조만 정리
- **dry-run으로 미리보기**: 변경 전에 `--dry-run`으로 확인
- **특정 스펙만**: `--spec user-auth`로 특정 스펙만 동기화
