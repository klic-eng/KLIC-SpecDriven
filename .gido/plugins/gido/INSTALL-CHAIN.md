# GIDO Plugin — Install Chain 문서

## 전체 구조 개요

```
GIDO/marketplace/plugins/gido/      ← ① DEV SOURCE  (여기서만 편집)
        │
        │  bash GIDO/scripts/sync-plugin.sh
        ▼
.gido/plugins/gido/                 ← ② INSTALL MIRROR  (편집 금지)
        │
        │  bash .gido/plugins/gido/build-skills.sh
        ▼
.gido/plugins/gido/skills/          ← ③ BUILT SKILLS  (자동 생성, 편집 금지)
        │
        │  symlink (git-tracked)
        ▼
.claude/skills/gido/                ← ④ Claude Code가 읽는 위치
.claude/commands/gido/              ← ④ Claude Code가 읽는 위치
```

---

## Step별 상세 설명

### ① DEV SOURCE: `GIDO/marketplace/plugins/gido/`

**규칙: 모든 편집은 반드시 여기서만 한다.**

| 디렉토리/파일 | 역할 | 비고 |
|---|---|---|
| `commands/` | 스킬 원본 (flat `.md` 파일) | `name:` frontmatter 필수, `gido:` prefix 필요 |
| `commands/SKILL.md` | 루트 스킬 인덱스 | build-skills.sh가 **skip** — skills/에 복사 안 됨 |
| `.claude-plugin/agents/` | HADA 에이전트 정의 | model: sonnet, tools: 명시 |
| `.claude-plugin/commands/` | commands/ 와 동일 내용 | commands/ 심볼릭 동기화 |
| `.claude-plugin/skills/` | `.claude-plugin` 전용 스킬 빌드 | build-skills.sh 결과물 |
| `rules/` | 개발 헌법 규칙 | Claude Code CLAUDE.md에서 include |
| `hooks/` | 설치 후 자동 실행 훅 | postinstall.sh, statusline 등 |
| `build-skills.sh` | commands/ → skills/ 빌드 | 계층형 `skills/*/SKILL.md` 생성 |
| `BUILD.md` | 빌드 가이드 | — |

#### Commands `name:` 필드 규칙

```yaml
---
name: gido:spec:new          # ✅ 반드시 gido: 접두사 포함
description: ...
---
```

`name:` 필드 없으면 → Claude Code가 파일명을 name으로 사용.  
`gido:` prefix 없으면 → `/gido:spec:new` 호출 불가.

---

### ② INSTALL MIRROR: `.gido/plugins/gido/`

**규칙: 직접 편집 금지. sync 스크립트 결과물.**

DEV SOURCE의 완전한 복사본. git에 체크인되어 프로젝트에 포함됨.

#### 동기화 방법

```bash
# ① → ② 정방향 동기화 (일반)
bash GIDO/scripts/sync-plugin.sh

# 드리프트 확인만
bash GIDO/scripts/sync-plugin.sh --check
# 또는
bash GIDO/scripts/check-plugin-drift.sh

# 긴급 역동기화 (.gido에서 marketplace로 — 비상시만)
bash GIDO/scripts/sync-plugin.sh --reverse
```

#### 허용된 예외 상황

`.gido/`를 직접 편집해야 하는 경우(긴급 핫픽스):
1. `.gido/`에서 수정
2. `sync-plugin.sh --reverse`로 marketplace에 역전파
3. marketplace 커밋
4. 이후 `sync-plugin.sh`로 정방향 동기화 확인

---

### ③ BUILT SKILLS: `.gido/plugins/gido/skills/`

**규칙: 직접 편집 금지. `build-skills.sh` 결과물.**

`commands/*.md` → `skills/*/SKILL.md` 변환 규칙:

| 입력 | 출력 |
|---|---|
| `commands/spec/new.md` | `skills/spec/new/SKILL.md` |
| `commands/brainstorm.md` | `skills/brainstorm/SKILL.md` |
| `commands/SKILL.md` | **skip** (루트 인덱스는 복사 안 됨) |

```bash
# skills/ 재빌드
cd .gido/plugins/gido && bash build-skills.sh
```

빌드 시 자동 처리:
- `skills/*.md` (레거시 플랫 파일) → 삭제
- `skills/chobo/*.md` (레거시) → 삭제
- 각 command → `skills/<경로>/SKILL.md` 생성

---

### ④ Claude Code 읽기 위치: `.claude/`

```
.claude/skills/gido   → ../../.gido/plugins/gido/skills   (symlink)
.claude/commands/gido → ../../.gido/plugins/gido/commands  (symlink)
```

두 symlink는 git에 체크인. Claude Code가 세션 시작 시 이 경로에서 스킬/커맨드를 로드함.

---

## 스킬 이름 체계

| 위치 | `name:` 값 | Claude 호출 |
|---|---|---|
| `commands/spec/new.md` | `gido:spec:new` | `/gido:spec:new` |
| `commands/brainstorm.md` | `gido:brainstorm` | `/gido:brainstorm` |
| `commands/SKILL.md` | `gido` | `/gido` (루트 인덱스) |

**의도적으로 `gido:` prefix 없는 스킬들** (단독 호출용):

| 스킬 | 호출 |
|---|---|
| `tdd` | `/tdd` |
| `debug` | `/debug` |
| `verify` | `/verify` |
| `flow` | `/flow` |

---

## 개발 워크플로우

### 스킬 추가

```bash
# 1. DEV SOURCE에 command 파일 생성
cat > GIDO/marketplace/plugins/gido/commands/my-feature.md << 'EOF'
---
name: gido:my-feature
description: 내 새 기능
---
# /gido:my-feature
...
EOF

# 2. skills 재빌드 (DEV SOURCE)
cd GIDO/marketplace/plugins/gido && bash build-skills.sh

# 3. mirror 동기화
bash GIDO/scripts/sync-plugin.sh

# 4. 드리프트 확인
bash GIDO/scripts/check-plugin-drift.sh

# 5. 커밋
git add GIDO/marketplace/plugins/gido/ .gido/plugins/gido/
git commit -m "feat: add gido:my-feature skill"
```

### 스킬 수정

```bash
# 1. DEV SOURCE command 수정
vi GIDO/marketplace/plugins/gido/commands/spec/new.md

# 2. mirror 동기화 (skills 재빌드 포함)
bash GIDO/scripts/sync-plugin.sh

# 3. 커밋
git add GIDO/marketplace/plugins/gido/ .gido/plugins/gido/
git commit -m "feat: update gido:spec:new skill"
```

### 에이전트 수정

에이전트는 `build-skills.sh`에 포함되지 않음 — 직접 동기화:

```bash
# DEV SOURCE 수정
vi GIDO/marketplace/plugins/gido/.claude-plugin/agents/astra.md

# mirror 동기화
bash GIDO/scripts/sync-plugin.sh

# 커밋
git add GIDO/marketplace/plugins/gido/.claude-plugin/ .gido/plugins/gido/.claude-plugin/
git commit -m "feat: update astra agent"
```

---

## Pre-commit Hook

`.githook/pre-commit`이 `commands/` 변경 감지 시 자동으로:
1. `build-skills.sh` 실행
2. 변경된 `skills/` 파일을 commit에 포함

수동 설치:
```bash
bash .gido/plugins/gido/install-hooks.sh
```

---

## 트러블슈팅

### 스킬이 Claude Code에서 보이지 않을 때

```bash
# 1. 심볼릭 링크 확인
ls -la .claude/skills/gido .claude/commands/gido

# 2. skills/ 파일 존재 확인
find .gido/plugins/gido/skills -name "SKILL.md" | wc -l

# 3. name: 필드 확인
grep -rn "^name:" .gido/plugins/gido/skills/ | grep -v "gido:" | grep -v "^.*name: [a-z]"

# 4. 재빌드
cd .gido/plugins/gido && bash build-skills.sh
```

### Drift 발생 시

```bash
# 어디가 다른지 확인
bash GIDO/scripts/check-plugin-drift.sh 2>&1 | grep "^diff"

# marketplace가 최신이면 → 정방향 sync
bash GIDO/scripts/sync-plugin.sh

# .gido가 최신이면 → 역방향 sync 후 정방향 확인
bash GIDO/scripts/sync-plugin.sh --reverse
bash GIDO/scripts/check-plugin-drift.sh
```

### `skills/SKILL.md` 루트 파일이 생긴 경우

구버전 build-skills.sh가 실행된 증거. 신버전으로 재빌드:
```bash
# 신버전 build-skills.sh 확인
head -5 .gido/plugins/gido/build-skills.sh
# "shopt -s nullglob globstar" 라인이 있어야 함

# 재빌드
cd .gido/plugins/gido && bash build-skills.sh
# skills/SKILL.md 자동 삭제됨
```

---

## 파일 수 기준값 (정상 상태)

| 위치 | 파일 수 | 확인 방법 |
|---|---|---|
| `commands/` | 71 | `find commands -name "*.md" \| wc -l` |
| `skills/` | 93 | `find skills -name "SKILL.md" \| wc -l` |
| `agents/` | 24 | `find agents -name "*.md" \| wc -l` |

---

_최종 수정: 2026-04-19_
