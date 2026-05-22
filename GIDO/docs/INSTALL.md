# GIDO 설치 가이드

## 목차

1. [사전 요구사항](#1-사전-요구사항)
2. [소스 빌드 및 설치](#2-소스-빌드-및-설치)
3. [gido project init — 프로젝트 초기화](#3-gido-project-init---프로젝트-초기화)
4. [설치 scope별 생성 경로](#4-설치-scope별-생성-경로)
5. [Claude Code 플러그인 연동](#5-claude-code-플러그인-연동)
6. [설치 검증](#6-설치-검증)
7. [플랫폼별 주의사항](#7-플랫폼별-주의사항)
8. [업그레이드](#8-업그레이드)
9. [제거](#9-제거)
10. [KLIC Statusline 설정](#10-klic-statusline-설정-선택사항)

---

## 1. 사전 요구사항

| 항목 | 최소 버전 | 설치 |
|------|----------|------|
| **Rust** | stable (1.75+) | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| **Bun** | 1.0+ | `curl -fsSL https://bun.sh/install \| bash` |
| **Claude Code CLI** | 최신 | `bun install -g @anthropic-ai/claude-code` |
| **Git** | 2.30+ | OS 패키지 매니저 또는 [git-scm.com](https://git-scm.com) |

> Claude Code CLI는 `/gido:*` 슬래시 커맨드와 플러그인을 사용하기 위해 필요합니다.  
> CLI 바이너리(`gido`)만 사용하는 경우 Claude Code 없이도 동작합니다.

---

## 2. 소스 빌드 및 설치

### 저장소 클론

```bash
git clone <repo-url> KLIC-SpecDriven
cd KLIC-SpecDriven/GIDO
```

### 빠른 설치 (권장)

```bash
# 릴리스 빌드 + 전역 설치 (웹 프론트엔드 포함)
./scripts/build-and-install.sh --release
```

이 스크립트가 자동으로 수행하는 작업:
1. `web/` 프론트엔드 빌드 (`bun install && bun run build`)
2. Rust CLI 릴리스 빌드 (`cargo build --release`)
3. `~/.cargo/bin/gido`에 설치 (`cargo install --path . --force`)
4. `~/.gido/bin/gido`가 있으면 동기화

### 수동 빌드

```bash
# 개발 빌드 (빠름)
cargo build

# 릴리스 빌드 (최적화)
cargo build --release

# 웹 대시보드 변경 시 전체 빌드 (필수)
cd web && bun install && bun run build
cd .. && cargo build --release
```

### PATH 확인

```bash
# cargo install 후 PATH에 포함되어 있는지 확인
which gido          # → ~/.cargo/bin/gido 또는 ~/.gido/bin/gido
gido --version
```

`gido: command not found` 오류 시:
```bash
# ~/.cargo/bin을 PATH에 추가
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc   # zsh
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc  # bash
source ~/.zshrc   # 즉시 반영
```

---

## 3. gido project init — 프로젝트 초기화

CLI 설치 후 프로젝트 또는 사용자 환경을 초기화해야 GIDO 기능이 활성화됩니다.

### Scope 선택

| Scope | 대상 | 명령어 |
|-------|------|--------|
| **project** | 현재 프로젝트에만 적용 | `gido project init --scope project` |
| **global** | 모든 프로젝트에서 공유 | `gido project init --scope global` |
| **both** | global 설치 + 프로젝트 symlink | `gido project init --scope both` |

### Project Scope (프로젝트별 설치)

```bash
cd your-project
gido project init my-feature --scope project
```

`.gido/`와 `.claude/` 디렉토리가 현재 프로젝트 루트에 생성됩니다.

### Global Scope (사용자 전역 설치)

```bash
gido project init --scope global
```

`~/.gido/`와 `~/.claude/`에 설치되며, 모든 프로젝트에서 공유됩니다.  
`~/.bashrc` / `~/.zshrc`에 `PATH` 항목이 자동 추가됩니다.

### Both Scope (권장 — 개인 개발 환경)

```bash
cd your-project
gido project init --scope both
```

Global 설치 후, 프로젝트 루트에 `.gido → ~/.gido` symlink를 생성합니다.  
한 번 global 설치 후 모든 신규 프로젝트에서는 `--scope both`로 연결만 하면 됩니다.

---

## 4. 설치 scope별 생성 경로

### Project Scope

```
PROJECT_ROOT/
│
├── .gido/
│   ├── plugins/gido/
│   │   ├── commands/           # 슬래시 커맨드 정의 (*.md)
│   │   ├── skills/             # 스킬 파일 (SKILL.md)
│   │   ├── agents/             # 에이전트 정의
│   │   ├── templates/          # 스펙/코드 템플릿
│   │   ├── rules/              # 헌법 규칙
│   │   └── hooks/              # 이벤트 훅 스크립트
│   ├── specs/                  # 프로젝트 스펙 저장소
│   ├── config/
│   │   └── constitution.toml   # GIDO 개발 헌법
│   ├── data/                   # 품질 추이, HADA 리뷰 데이터
│   └── artifacts/
│       └── glossary.md
│
├── .claude/
│   ├── commands/gido  ──symlink──▶  ../../.gido/plugins/gido/commands
│   ├── skills/gido    ──symlink──▶  ../../.gido/plugins/gido/skills
│   ├── agents/gido    ──symlink──▶  ../../.gido/plugins/gido/agents
│   └── rules/gido     ──symlink──▶  ../../.gido/plugins/gido/rules
│
└── .git/hooks/
    ├── pre-commit  ──symlink──▶  .gido/hooks/git/pre-commit.sh
    └── pre-push    ──symlink──▶  .gido/hooks/git/pre-push.sh
```

> `.gemini/`, `.codex/` 플랫폼 선택 시 동일 구조로 생성됩니다.

### Global Scope

```
~/
│
├── .gido/
│   ├── plugins/gido/           # Project scope와 동일 구조
│   ├── specs/
│   ├── config/constitution.toml
│   ├── data/
│   ├── artifacts/glossary.md
│   └── bin/
│       └── gido                # 바이너리 복사 (chmod 755)
│
├── .claude/
│   ├── commands/gido  ──symlink──▶  ~/.gido/plugins/gido/commands
│   ├── skills/gido    ──symlink──▶  ~/.gido/plugins/gido/skills
│   ├── agents/gido    ──symlink──▶  ~/.gido/plugins/gido/agents
│   └── rules/gido     ──symlink──▶  ~/.gido/plugins/gido/rules
│
├── .bashrc / .zshrc            # PATH 자동 추가 (# Added by GIDO 마커)
└── .config/fish/config.fish    # Fish 셸 지원
```

### Both Scope

```
PROJECT_ROOT/
├── .gido    ──symlink──▶  ~/.gido
└── .claude  ──symlink──▶  ~/.claude   (존재 시만)

~/ (Global Scope와 동일)
```

### 런타임 생성 경로

`gido` 명령 실행 중 자동으로 생성되는 경로들:

```
.gido/
├── specs/{spec-name}/
│   ├── requirements.md     ← gido spec new
│   ├── design.md
│   ├── tasks.md
│   └── acceptance.md
├── data/
│   ├── trends/             ← gido check quality 이력
│   └── hada/reviews/       ← HADA 리뷰 결과
├── muse/
│   ├── memory.md           ← gido muse init
│   └── observations.jsonl
├── sponte/                 ← gido sponte setup
├── prototypes/             ← gido fde brainstorm / generate
├── harness/
│   └── seals.json          ← gido harness seal
└── web.pid                 ← gido web start
```

---

## 5. Claude Code 플러그인 연동

`gido project init` 실행 시 Claude Code 플러그인이 자동 연동됩니다.  
연동 후 Claude Code 세션에서 `/gido:*` 슬래시 커맨드를 즉시 사용할 수 있습니다.

### 자동 연동 확인

```bash
# Claude Code에서 확인
/gido             # GIDO 루트 인덱스가 뜨면 연동 성공
/gido:spec:new    # 스펙 생성 커맨드 동작 확인
```

### 수동 플러그인 동기화

플러그인 파일을 직접 수정한 경우:

```bash
# 개발 원본 → 설치 미러 동기화
bash GIDO/scripts/sync-plugin.sh

# 드리프트 검증
bash GIDO/scripts/check-plugin-drift.sh
```

### 플러그인 구조 (개발자용)

```
GIDO/marketplace/plugins/gido/    ← 개발 원본 (여기서만 편집)
        ↓ sync-plugin.sh
.gido/plugins/gido/               ← 설치 미러 (자동 동기화)
        ↓
~/.claude/plugins/cache/gido-*/   ← Claude Code 캐시
```

---

## 6. 설치 검증

```bash
# CLI 버전 확인
gido --version

# 스펙 목록 (기본 동작)
gido

# 웹 대시보드 시작
gido web start
# → http://localhost:5555 에서 확인

# Claude Code에서 플러그인 확인
/gido:help
```

### 빠른 기능 테스트

```bash
# 새 스펙 생성
gido spec new hello-world

# 스펙 목록 확인
gido util list specs

# 품질 게이트 확인 (현재 디렉토리)
gido check gate
```

---

## 10. KLIC Statusline 설정 (선택사항)

KLIC Leaderboard와 Claude Code Rate Limit을 statusline에 표시하려면:

### 자동 설치 (권장)

```bash
# 프로젝트 루트에서 실행
cd KLIC-SpecDriven
ln -sf "$(pwd)/scripts/klic-statusline.sh" ~/.claude/klic-statusline.sh
```

### 수동 설치

```bash
# 스크립트 복사
cp scripts/klic-statusline.sh ~/.claude/klic-statusline.sh
chmod +x ~/.claude/klic-statusline.sh
```

### Claude Code 설정 확인

`~/.claude/settings.json`에 다음 설정이 있는지 확인:

```json
{
  "statusLine": {
    "type": "command",
    "command": "~/.claude/klic-statusline.sh"
  }
}
```

### 표시되는 정보

- **Model**: 현재 Claude 모델 (예: Sonnet 4.6)
- **Context**: 컨텍스트 윈도우 사용량 (진행바)
- **Rate Limits**: 5시간/7일 사용량 (진행바 + 리셋 예정시간)
- **Project**: 프로젝트 이름 + Git 브랜치
- **Agent**: 실행 중인 에이전트 이름
- **Session**: 세션 지속 시간

### Rate Limit 데이터

statusline 스크립트는 Rate Limit 데이터를 `~/.claude/rate-limits.json`에 자동 저장합니다.  
다른 도구에서 이 파일을 참조하여 사용량을 추적할 수 있습니다.

---

## 7. 플랫폼별 주의사항

### macOS

- `sed -i ''` 문법 사용 (BSD sed) — Linux의 `sed -i` 와 다름
- Homebrew 설치 Rust 사용 시 `rustup`과 충돌 가능 → `rustup` 권장
- Apple Silicon (M1/M2/M3): `cargo build --release` 시 `aarch64-apple-darwin` 타겟 자동 사용

### Linux

- `~/.cargo/bin`이 PATH에 없는 경우 수동 추가 필요
- `libssl-dev` 또는 `openssl-devel` 패키지 필요 (reqwest TLS)

  ```bash
  # Ubuntu/Debian
  sudo apt install libssl-dev pkg-config

  # Fedora/RHEL
  sudo dnf install openssl-devel
  ```

### Windows (WSL2 권장)

WSL2 + Ubuntu 환경에서 사용을 권장합니다.

- `/mnt/d/` 등 Windows 경로의 파일은 CRLF 줄바꿈 주의
- Native Windows 빌드 시 `cargo build --release` 가능하나 셸 스크립트 미지원

---

## 8. 업그레이드

```bash
cd KLIC-SpecDriven/GIDO

# 최신 소스 받기
git pull

# 재빌드 + 설치
./scripts/build-and-install.sh --release

# 플러그인 동기화
bash scripts/sync-plugin.sh
```

---

## 9. 제거

```bash
# CLI 바이너리 제거
cargo uninstall gido

# Global 설치 디렉토리 제거
rm -rf ~/.gido

# .bashrc / .zshrc에서 PATH 항목 제거
# "# Added by GIDO" ~ "# End GIDO" 블록 삭제

# 프로젝트별 .gido/, .claude/ 제거 (필요 시)
rm -rf .gido .claude
```
