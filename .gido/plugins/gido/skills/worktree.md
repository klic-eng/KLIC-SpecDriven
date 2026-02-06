---
name: gido:worktree
description: Git worktree 격리 개발 환경 - 스펙 연동, 레지스트리 관리, 자동 정리
version: 1.0.0
user-invocable: false
tags: [git, worktree, isolation, parallel, spec]
---

# GIDO Worktree 스킬

Git worktree로 격리된 개발 환경을 생성하고 스펙과 연동합니다.

**핵심 원칙:** 간단한 레지스트리 + 스펙 연동 + 자동 정리

## 명령어 (4개)

| 명령어 | 설명 |
|--------|------|
| `gido dev worktree create <branch> [--spec <name>]` | 생성 + 레지스트리 등록 |
| `gido dev worktree list` | 목록 조회 |
| `gido dev worktree remove <branch>` | 삭제 + 레지스트리 정리 |
| `gido dev worktree clean --merged` | 병합된 워크트리 정리 |

## 레지스트리

위치: `.gido/config/worktrees.toml`

```toml
[worktrees.feat-auth]
path = ".gido/worktree/feat-auth"
branch = "feat/auth"
spec = "user-auth"
created_at = "2024-01-15T10:30:00"
status = "active"  # active | merged | stale

[worktrees.feat-pay]
path = ".gido/worktree/feat-pay"
branch = "feat/pay"
spec = "payment"
created_at = "2024-01-16T14:00:00"
status = "active"
```

## 워크플로우

### 1. 워크트리 생성

```bash
# 디렉토리 확인/생성
mkdir -p .gido/worktree

# .gitignore 검증
git check-ignore -q .gido/worktree 2>/dev/null || {
  echo ".gido/worktree/" >> .gitignore
  git add .gitignore && git commit -m "chore: add .gido/worktree to gitignore"
}

# 워크트리 생성
git worktree add .gido/worktree/feat-auth -b feat/auth

# 레지스트리에 등록 (worktrees.toml 자동 업데이트)
```

### 2. 프로젝트 설정 자동 감지

```bash
cd .gido/worktree/feat-auth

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

### 3. 테스트 베이스라인 검증

```bash
# 프로젝트에 맞는 테스트 실행
cargo test        # Rust
npm test          # Node.js
pytest            # Python
go test ./...     # Go
```

**테스트 실패 시:** 사용자에게 보고하고 진행 여부 확인

### 4. 스펙 연동 (선택)

```bash
# --spec 옵션으로 스펙 연결
gido dev worktree create feat-auth --spec user-auth

# 연결된 스펙으로 TDD 진행
cd .gido/worktree/feat-auth
gido dev tdd user-auth
```

### 5. 정리

```bash
# 단일 워크트리 삭제
gido dev worktree remove feat-auth

# 병합된 워크트리만 정리
gido dev worktree clean --merged
```

## 디렉토리

**고정 위치:** `.gido/worktree/`

- `.gido/` 내부에 통일
- 별도 설정 불필요
- `.gitignore`에 이미 포함

## 안전 검증

### .gitignore 확인 (필수)

```bash
git check-ignore -q .gido/worktree 2>/dev/null
```

**무시되지 않으면:**
1. `.gitignore`에 추가
2. 커밋
3. 워크트리 생성 진행

**이유:** 워크트리 내용이 실수로 커밋되는 것 방지

## 빠른 참조

| 상황 | 액션 |
|------|------|
| `.gido/worktree/` 없음 | 디렉토리 생성 |
| .gitignore에 없음 | 추가 후 커밋 |
| 테스트 실패 | 보고 + 진행 여부 확인 |

## 금지 사항

- .gitignore 검증 없이 워크트리 생성
- 테스트 베이스라인 검증 생략
- 실패한 테스트 무시하고 진행
- 레지스트리 업데이트 없이 수동 삭제

## 통합

**연동 스킬:**
- `gido:tdd` - 워크트리에서 TDD 진행
- `gido:review` - 워크트리 작업 리뷰
- `gido:spec` - 스펙 연결

**CLI 가이드:**
- `gido dev worktree` - CLI에서 가이드 명령어 출력
