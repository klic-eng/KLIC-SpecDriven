---
name: gido:project:worktree
description: Git worktree 격리 작업 공간 관리
cli_command: gido project worktree <action> [options]
category: project
arguments:
  - name: action
    description: Action (create, list, switch, finish, prune)
    required: true
    type: string
    choices: [create, list, switch, finish, prune]
  - name: --spec
    description: Spec ID to create worktree for
    required: false
    type: string
  - name: --branch
    description: Branch name (auto-generated from spec if omitted)
    required: false
    type: string
  - name: --base
    description: Base branch (default: main/master)
    required: false
    type: string
options:
  - name: --spec
    description: Spec ID to create worktree for
    type: string
  - name: --branch
    description: Branch name (auto-generated from spec if omitted)
    type: string
  - name: --base
    description: Base branch for worktree creation
    type: string
    default: main
  - name: --location
    description: Worktree directory location
    type: string
    default: .worktrees/
  - name: --no-setup
    description: Skip dependency installation
    type: boolean
    default: false
  - name: --no-verify
    description: Skip baseline test verification
    type: boolean
    default: false
  - name: --force
    description: Force operation (skip confirmation prompts)
    type: boolean
    default: false
examples:
  - command: gido project worktree create --spec AUTH-001
    description: Create worktree for AUTH-001 spec
  - command: gido project worktree list
    description: List all worktrees
  - command: gido project worktree finish --spec AUTH-001
    description: Finish work on AUTH-001 and cleanup
related:
  - gido:project:plan
  - gido:project:implement
  - gido:tdd
  - gido:verify
  - gido:check:gate
workflows:
  - name: "Worktree Development"
    steps:
      - gido:project:worktree create
      - gido:tdd
      - gido:verify
      - gido:project:worktree finish
---

# /gido:project:worktree - 격리 작업 공간 관리

## 요구사항 (EARS + RFC 2119)

🟢 **[G-SFR-WTREE-001]** MVP
WHEN 사용자가 `gido project worktree create --spec <SPEC-ID>` 커맨드를 실행하면,
시스템은 해당 스펙에 대응하는 Git worktree를 **MUST** 생성하고, `.gitignore`에 worktree 경로가 포함되어 있는지 **MUST** 검증한다.

🟢 **[G-SFR-WTREE-002]** MVP
WHEN worktree 생성이 완료되면,
시스템은 `.gido/` 디렉토리에 대한 심볼릭 링크를 **MUST** 설정하고, 프로젝트 의존성을 자동으로 **SHALL** 설치한다.

🟢 **[G-SFR-WTREE-003]** MVP
WHEN 사용자가 `gido project worktree finish --spec <SPEC-ID>` 커맨드를 실행하면,
시스템은 품질 게이트(`gido check gate`)를 **MUST** 통과시킨 후에만 머지/PR 옵션을 제시 **SHALL** 한다.

🔵 **[G-SFR-WTREE-004]** Core
IF `--branch` 옵션이 생략된 경우,
시스템은 `feature/{SPEC-ID}-{brief-description}` 형식으로 브랜치 이름을 자동 생성 **MUST** 한다.
IF `--branch` 옵션이 명시된 경우, 사용자 지정 이름을 **MUST** 사용한다.

🔵 **[G-SFR-WTREE-005]** Core
WHEN 사용자가 `gido project worktree list` 커맨드를 실행하면,
시스템은 모든 활성 worktree의 스펙 ID, 브랜치명, 위치, 상태, 테스트 결과를 테이블 형식으로 **MUST** 출력한다.

🟢 **[G-SFR-WTREE-006]** MVP
WHEN 기준 테스트가 실패한 상태에서 worktree 생성을 시도하면,
시스템은 사용자에게 경고를 **MUST** 표시하고, 명시적 확인 없이 자동으로 진행하는 것을 **절대 금지(MUST NOT)** 한다.

🔵 **[G-SFR-WTREE-007]** Core
WHEN 사용자가 `worktree finish` 옵션 4(폐기)를 선택하면,
시스템은 삭제 대상 브랜치와 커밋 목록을 **MUST** 표시하고, 스펙 ID 입력 확인 없이 강제 삭제를 **MUST NOT** 수행한다.
`--force` 플래그 없이는 확인 절차를 **절대 건너뛰어서는 안 된다(NEVER)**.

### 금지 사항 (Prohibitions)

- `--no-verify` 플래그를 사용하더라도 `.gitignore` 검증은 **반드시(MUST)** 수행한다.
- 스펙 ID 없이 worktree를 생성하는 것은 **SHOULD NOT** — 스펙 기반 개발 원칙 위반.
- 공유 데이터(`.gido/`) 심볼릭 링크 없이 worktree를 사용하는 것을 **금지(MUST NOT)** 한다.
- `finish` 액션에서 품질 게이트 실패 시 머지를 **절대 허용하지 않는다(MUST NOT)**.

## Overview

Git worktree로 격리된 작업 공간을 생성하고 관리합니다. 여러 기능을 동시에 병렬 개발할 수 있으며, 각 작업은 독립적인 디렉토리에서 진행됩니다.

**핵심 원칙**: 체계적 디렉토리 선택 + 안전 검증 + 품질 게이트 = 신뢰할 수 있는 격리

**시작 시 발표**: "gido:project:worktree 스킬을 사용하여 격리 작업 공간을 설정합니다."

## When to Use

**사용 시기:**
- 새 스펙 구현 시작
- 여러 기능 병렬 개발
- 실험적 기능 개발
- 메인 브랜치 보호
- 코드 리뷰 준비

**사용하지 않을 때:**
- 간단한 버그 수정 (브랜치만으로 충분)
- 설정 파일 변경
- 문서 업데이트

## CLI Command

```bash
gido project worktree <action> [options]
```

## Actions

| Action | Description |
|--------|-------------|
| `create` | 새 worktree 생성 |
| `list` | 모든 worktree 목록 |
| `switch` | worktree 간 전환 |
| `finish` | 작업 완료 및 정리 |
| `prune` | 고아 worktree 정리 |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--spec` | string | 스펙 ID (AUTH-001 등) | - |
| `--branch` | string | 브랜치 이름 | 자동 생성 |
| `--base` | string | 기준 브랜치 | main/master |
| `--location` | string | worktree 위치 | .worktrees/ |
| `--no-setup` | flag | 의존성 설치 건너뛰기 | false |
| `--no-verify` | flag | 기준 테스트 검증 건너뛰기 | false |

## Architecture

### 디렉토리 구조

```
project-root/
├── .worktrees/              # 기본 worktree 위치 (숨김)
│   ├── AUTH-001/            # 스펙별 worktree
│   │   ├── .gido/           # 심볼릭 링크 (공유)
│   │   └── src/
│   ├── USER-002/
│   └── API-003/
├── .gido/                   # 공유되는 GIDO 데이터
└── src/                     # 메인 워킹 디렉토리
```

### 데이터 공유 전략

| 항목 | 공유 방식 | 이유 |
|------|-----------|------|
| `.gido/specs/` | 심볼릭 링크 | 모든 worktree가 동일한 스펙 참조 |
| `.gido/config/` | 심볼릭 링크 | 헌법 규칙 일관성 |
| `.gido/muse/` | 심볼릭 링크 | MUSE 학습 데이터 공유 |
| `target/`, `node_modules/` | 독립 | 빌드 산출물은 격리 |

### Step 1: 안전 검증 및 디렉토리 준비

worktree 생성 전 `.gitignore` 검증, 기준 브랜치 존재 확인, 디스크 공간 확인을 수행한다.
- `--no-verify` 플래그가 지정되어도 `.gitignore` 검증은 **MUST** 수행
- `--force` 플래그 없이는 기준 테스트 실패 시 사용자 확인을 **MUST** 요청

[Gate: .gitignore에 worktree 경로 미포함 시 자동 추가 후 커밋]

### Step 2: Worktree 생성 및 심볼릭 링크 설정

Git worktree를 생성하고 `.gido/` 심볼릭 링크를 설정한다.
- `--branch` 생략 시 `feature/{SPEC-ID}-{description}` 형식으로 자동 생성 **MUST**
- 심볼릭 링크 실패 시 복사 방식 대안을 **SHOULD** 제안

[Gate: worktree 생성 실패 시 부분 정리 후 에러 반환]

### Step 3: 의존성 설치 및 기준 테스트 검증

프로젝트 유형을 자동 감지하여 의존성을 설치하고 기준 테스트를 실행한다.
- `--no-setup` 플래그로 의존성 설치를 건너뛸 수 있다
- 기준 테스트 실패 시 사용자에게 3가지 옵션(조사/무시/취소)을 **MUST** 제시

[Gate: 기준 테스트 실패 + 사용자 미확인 시 자동 진행 금지]

## Action: create

### 1단계: 디렉토리 위치 결정

우선순위:
1. **기존 디렉토리 확인**
   ```bash
   ls -d .worktrees 2>/dev/null || ls -d worktrees 2>/dev/null
   ```

2. **CLAUDE.md 확인**
   ```bash
   grep -i "worktree" CLAUDE.md
   ```

3. **사용자 질문** (둘 다 없을 때)

### 2단계: 안전 검증

**프로젝트 로컬 디렉토리 (.worktrees/)**

```bash
# .gitignore 확인
git check-ignore -q .worktrees
```

**무시되지 않으면:**
```bash
echo ".worktrees/" >> .gitignore
git add .gitignore
git commit -m "chore: Add worktrees to gitignore"
```

**왜 중요한가:** worktree 내용이 실수로 커밋되는 것을 방지

### 3단계: 브랜치 이름 생성

**자동 생성 규칙:**
```
feature/{SPEC-ID}-{brief-description}
```

**예시:**
- `--spec AUTH-001` → `feature/AUTH-001-user-authentication`
- `--spec API-003 --branch hotfix/login` → `hotfix/login`

### 4단계: Worktree 생성

```bash
# 기준 브랜치 확인
git fetch origin
BASE_BRANCH=$(git symbolic-ref refs/remotes/origin/HEAD | sed 's@^refs/remotes/origin/@@')

# Worktree 생성
git worktree add .worktrees/AUTH-001 -b feature/AUTH-001-auth $BASE_BRANCH

# 심볼릭 링크 생성 (공유 데이터)
cd .worktrees/AUTH-001
ln -s ../../.gido .gido
```

### 5단계: 의존성 설치 (자동 감지)

```bash
# Rust
[ -f Cargo.toml ] && cargo build

# Node.js
[ -f package.json ] && npm install

# Python
[ -f requirements.txt ] && pip install -r requirements.txt
[ -f pyproject.toml ] && poetry install

# Go
[ -f go.mod ] && go mod download
```

### 6단계: 기준 테스트 검증

```bash
# 테스트 실행
cargo test || npm test || pytest
```

**테스트 실패 시:**
```
⚠️ 기준 테스트 실패 (3개 실패)

이 상태로 진행하면 기존 버그와 새 버그를 구분할 수 없습니다.

1. 실패 원인 조사
2. 무시하고 진행
3. 취소

선택:
```

### 7단계: 결과 보고

```
✅ Worktree 생성 완료

위치: /project/.worktrees/AUTH-001
브랜치: feature/AUTH-001-user-authentication
기준: main (abc1234)

테스트: 127개 통과, 0개 실패
의존성: 설치 완료

다음 단계:
  cd .worktrees/AUTH-001
  gido tdd AUTH-001
```

## Action: list

```bash
gido project worktree list
```

**출력:**
```
## Worktree 목록

| 스펙 | 브랜치 | 위치 | 상태 | 테스트 |
|------|--------|------|------|--------|
| AUTH-001 | feature/AUTH-001 | .worktrees/AUTH-001 | 🔄 진행중 | ✅ 24/24 |
| USER-002 | feature/USER-002 | .worktrees/USER-002 | ⏸️ 대기 | ✅ 18/18 |
| API-003 | feature/API-003 | .worktrees/API-003 | ✅ 완료 | ✅ 32/32 |

총 3개 worktree, 1개 완료 대기중
```

## Action: switch

```bash
gido project worktree switch AUTH-001
```

```bash
# 현재 worktree 확인
CURRENT=$(git worktree list | grep $(pwd))

# 대상 worktree로 이동
cd .worktrees/AUTH-001

# 상태 확인
git status
```

## Action: finish

### 1단계: 테스트 검증

```bash
# 품질 게이트 실행
gido check gate --tier mvp
```

**실패 시:**
```
❌ 품질 게이트 실패

- 커버리지: 72% (필요: 80%)
- 린트: 3개 경고

완료하려면 먼저 이슈를 해결해야 합니다.
```

### 2단계: 옵션 제시

```
구현 완료. 어떻게 진행할까요?

1. main에 로컬 머지
2. PR 생성 후 리모트 푸시
3. 브랜치 유지 (나중에 처리)
4. 작업 폐기

선택:
```

### 3단계: 선택 실행

#### 옵션 1: 로컬 머지

```bash
# 기준 브랜치로 이동
git checkout main
git pull origin main

# 머지
git merge feature/AUTH-001 --no-ff

# 머지 후 테스트
cargo test

# 성공 시 브랜치 삭제
git branch -d feature/AUTH-001
```

#### 옵션 2: PR 생성

```bash
# 푸시
git push -u origin feature/AUTH-001

# PR 생성
gh pr create --title "feat: User authentication (AUTH-001)" --body "$(cat <<'EOF'
## Summary
- JWT 기반 인증 구현
- 로그인/로그아웃 API
- 비밀번호 해시 검증

## Test Plan
- [ ] `cargo test` 통과
- [ ] `gido check gate --tier mvp` 통과
- [ ] 수동 로그인 테스트

🤖 Generated with GIDO
EOF
)"
```

#### 옵션 3: 유지

```
브랜치 feature/AUTH-001 유지됨
Worktree 위치: .worktrees/AUTH-001
```

#### 옵션 4: 폐기

```
⚠️ 주의: 다음이 영구 삭제됩니다:

- 브랜치: feature/AUTH-001
- 커밋: 5개
  - abc1234: feat: Add login API
  - def5678: test: Add auth tests
  - ...

계속하려면 'AUTH-001'을 입력하세요:
```

### 4단계: Worktree 정리

```bash
# 옵션 1, 2, 4에 대해
git worktree remove .worktrees/AUTH-001

# 옵션 3은 유지
```

## Action: prune

고아 worktree 정리:

```bash
# 고아 worktree 확인
git worktree list

# 삭제된 브랜치의 worktree 정리
git worktree prune

# 수동 삭제
git worktree remove .worktrees/old-feature
```

## Quality Gate Integration

Worktree 생성/완료 시 자동으로 품질 게이트 연동:

```yaml
# .gido/config/worktree.yaml
worktree:
  auto_verify_baseline: true    # 생성 시 기준 테스트 검증
  require_gate_pass: true       # 완료 시 게이트 통과 필수
  auto_link_spec: true          # 스펙과 자동 연결

  cleanup:
    on_merge: true              # 머지 후 자동 정리
    on_pr: false                # PR 생성 시 유지
    on_discard: true            # 폐기 시 정리
```

## Safety Rules

### Red Flags

**절대 하지 말 것:**
- .gitignore 확인 없이 worktree 생성
- 기준 테스트 실패 상태로 진행
- 폐기 확인 없이 강제 삭제
- 공유 데이터 심볼릭 링크 누락

**항상 해야 할 것:**
- 디렉토리 우선순위 따르기
- .gitignore 검증
- 의존성 자동 설치
- 기준 테스트 검증
- 품질 게이트 통과 확인

## Integration

### 워크플로우 통합

```
gido:spec              # 스펙 작성
    ↓
gido:project:worktree  # 격리 공간 생성 ← HERE
    ↓
gido:tdd               # TDD 개발
    ↓
gido:verify            # 검증
    ↓
gido:project:worktree finish  # 완료 및 정리 ← HERE
```

### Constitution Rules

| Rule | Severity | Description |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | 스펙 없는 기능 worktree 금지 |
| **K-TDD-001** | CRITICAL | worktree에서도 TDD 필수 |
| **K-VERIFY-001** | CRITICAL | 완료 전 검증 필수 |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | 성공 | 진행 |
| 1 | .gitignore 미설정 | gitignore 추가 |
| 2 | 기준 테스트 실패 | 테스트 수정 후 재시도 |
| 3 | 스펙 없음 | 스펙 먼저 생성 |
| 4 | 브랜치 충돌 | 브랜치 이름 변경 |
| 5 | 의존성 설치 실패 | 수동 설치 필요 |
| 6 | 품질 게이트 실패 | 이슈 수정 후 재시도 |

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Directory already exists" | `git worktree prune` 후 재시도 |
| "Branch already exists" | `--branch` 옵션으로 다른 이름 지정 |
| "Tests failing" | 기준 테스트 실패 - 수정 필요 |
| ".gido not found" | 심볼릭 링크 재생성 |
| "Cannot remove worktree" | 브랜치 확인 후 `git worktree remove --force` |

## Edge Cases

| 상황 | 기대 동작 | 관련 요구사항 |
|------|-----------|---------------|
| 동일 스펙으로 worktree 중복 생성 시도 | 기존 worktree 경로를 안내하고 생성 거부 **MUST** | G-SFR-WTREE-001 |
| `--base` 브랜치가 리모트에 존재하지 않을 때 | 에러 메시지 출력 후 `main`/`master` 폴백 **SHOULD** 제안 | G-SFR-WTREE-004 |
| 디스크 공간 부족 시 worktree 생성 | 최소 공간 검증 후 부족 시 경고 **MUST** | G-SFR-WTREE-001 |
| 심볼릭 링크 생성 실패 (Windows/WSL 권한) | 폴백으로 복사 방식 제안 **SHOULD**, 실패 사유 출력 **MUST** | G-SFR-WTREE-002 |
| `finish` 시 uncommitted 변경사항 존재 | stash/commit 옵션 제시 **MUST**, 변경사항 무시 진행 **MUST NOT** | G-SFR-WTREE-003 |
| `prune` 시 활성 작업 중인 worktree 감지 | 활성 worktree는 prune 대상에서 제외 **MUST** | G-SFR-WTREE-007 |
| `--spec` 없이 `create` 실행 | 경고 출력 후 `--branch` 필수 요구 **SHOULD** | G-SFR-WTREE-004 |
| 의존성 설치 세트가 비어있는 경우 | 빌드 파일 미감지 시 "No build system detected" 경고 출력 후 건너뜀 | G-SFR-WTREE-002 |
| `finish` 중 스펙 변경 요청 감지 | 대안으로 "변경 사항을 커밋 후 재실행" 안내 **SHOULD** | G-SFR-WTREE-003 |
| `--force`와 `--no-verify` 동시 사용 | 모든 확인 절차를 건너뛰되 `.gitignore` 검증은 **MUST** 수행 | G-SFR-WTREE-006 |

## 최종 출력

모든 액션 완료 후 시스템은 다음 형식으로 결과를 출력 **MUST** 한다:

### create 완료 시
```
✅ Worktree 생성 완료

[요약]
  스펙:     {SPEC-ID}
  위치:     {worktree-path}
  브랜치:   {branch-name}
  기준:     {base-branch} ({commit-hash})
  테스트:   {pass-count}개 통과, {fail-count}개 실패
  의존성:   {설치 완료 | 건너뜀 (--no-setup)}

[다음 단계]
  cd {worktree-path}
  gido tdd {SPEC-ID}
```

### finish 완료 시
```
✅ Worktree 완료 처리됨

[요약]
  스펙:     {SPEC-ID}
  액션:     {머지 완료 | PR 생성 | 유지 | 폐기}
  브랜치:   {branch-name} → {삭제됨 | 유지됨}
  품질:     게이트 통과 ✅

[정리]
  Worktree: {제거됨 | 유지됨}
```

### list 출력 시
```
## Worktree 목록 ({count}개)

| # | 스펙 | 브랜치 | 위치 | 상태 | 테스트 |
|---|------|--------|------|------|--------|
| 1 | {ID} | {branch} | {path} | {상태} | {결과} |

마지막 갱신: {timestamp}
```

## 에이전트 연동 (Agent Invocation)

`gido project worktree`는 내부적으로 다음 에이전트를 호출한다:

| 액션 | 호출 대상 | 목적 |
|------|-----------|------|
| create | `gido:check:gate` 에이전트 호출 | 기준 테스트 검증 |
| finish | `gido:check:gate` Agent 도구 | 품질 게이트 통과 확인 |
| finish | `gido:code:review` 에이전트 호출 | 머지 전 코드 리뷰 |

### Agent 도구 상세

- **에이전트 호출 시점**: `create` 액션의 6단계에서 기준 테스트 에이전트를 호출하며, `finish` 액션의 1단계에서 품질 게이트 Agent 도구를 호출한다.
- **에이전트 호출 실패 처리**: `create` 시 Agent 도구 실패는 경고로 처리하지만, `finish` 시 에이전트 호출 실패는 머지를 **MUST NOT** 허용한다.

## Tips

- **스펙 기반 이름**: `--spec` 사용으로 일관된 이름 생성
- **병렬 개발**: 여러 worktree로 동시에 여러 기능 개발
- **실험 격리**: 위험한 변경은 worktree에서 안전하게 실험
- **정기 정리**: `prune`으로 고아 worktree 정리
- **품질 우선**: `finish` 전 항상 품질 게이트 실행
