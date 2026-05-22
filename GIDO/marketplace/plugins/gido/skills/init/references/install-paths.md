# GIDO 설치 경로-파일 관계도

`gido project init` 실행 시 scope별로 생성/링크되는 경로와 파일의 전체 지도.

---

## Scope 개요

| Scope | 명령어 | 핵심 설치 위치 |
|-------|--------|---------------|
| `project` | `gido project init --scope project` | `PROJECT_ROOT/.gido/` |
| `global` | `gido project init --scope global` | `~/.gido/` + `~/.claude/` |
| `both` | `gido project init --scope both` | global 설치 + 프로젝트 symlink |

---

## 1. Project Scope

```
PROJECT_ROOT/
│
├── .gido/                                  ← create_gido_dev_structure_at()
│   ├── plugins/
│   │   └── gido/                           ← extract_gido_plugin() — 바이너리 임베드 추출
│   │       ├── commands/                   # 슬래시 커맨드 소스 (*.md)
│   │       ├── skills/                     # build-skills.sh 생성 SKILL.md
│   │       ├── agents/                     # 에이전트 정의 (*.md)
│   │       ├── templates/                  # 스펙/코드 생성 템플릿
│   │       ├── rules/                      # 헌법 규칙 (*.md)
│   │       └── hooks/
│   │           ├── statusline-command.sh
│   │           ├── hooks.json
│   │           └── postinstall.sh
│   ├── specs/                              # 프로젝트 스펙 저장소
│   ├── config/                             ← copy_config_files()
│   │   └── constitution.toml               # GIDO 개발 헌법
│   ├── data/                               # 품질 추이, HADA 리뷰 데이터
│   ├── artifacts/
│   │   └── glossary.md                     ← 자동 생성 (없을 때만)
│   └── templates/                          ← install_gido_core() — plugins/gido/templates 병합
│
├── .claude/                                ← create_specific_platform_structures_with_dev()
│   ├── commands/
│   │   └── gido  ──symlink──▶  ../../.gido/plugins/gido/commands
│   ├── skills/
│   │   └── gido  ──symlink──▶  ../../.gido/plugins/gido/skills
│   ├── agents/
│   │   └── gido  ──symlink──▶  ../../.gido/plugins/gido/agents
│   ├── rules/
│   │   └── gido  ──symlink──▶  ../../.gido/plugins/gido/rules
│   └── hooks/
│
└── .git/
    └── hooks/                              ← setup_unified_skill_links()
        ├── pre-commit  ──symlink──▶  ../../.gido/hooks/git/pre-commit.sh
        └── pre-push    ──symlink──▶  ../../.gido/hooks/git/pre-push.sh
```

> `.gemini/`, `.codex/` 도 플랫폼 선택 시 동일 구조로 생성됨.
> Git hooks는 `.gido/hooks/git/` 파일이 실제 존재할 때만 symlink 생성.

---

## 2. Global Scope (유저 설치)

```
~/ (HOME)
│
├── .gido/                                  ← create_gido_dev_structure_at(~/.gido)
│   ├── plugins/
│   │   └── gido/                           ← extract_gido_plugin() — 바이너리 임베드 추출
│   │       ├── commands/
│   │       ├── skills/
│   │       ├── agents/
│   │       ├── templates/
│   │       ├── rules/
│   │       └── hooks/
│   ├── specs/
│   ├── config/
│   │   └── constitution.toml
│   ├── data/
│   ├── artifacts/
│   │   └── glossary.md
│   ├── bin/
│   │   └── gido                            ← install_gido_binary() — 현재 실행파일 복사 (chmod 755)
│   └── templates/
│
├── .claude/                                ← create_specific_platform_structures_with_dev()
│   ├── commands/
│   │   └── gido  ──symlink──▶  ../../.gido/plugins/gido/commands
│   ├── skills/
│   │   └── gido  ──symlink──▶  ../../.gido/plugins/gido/skills
│   ├── agents/
│   │   └── gido  ──symlink──▶  ../../.gido/plugins/gido/agents
│   ├── rules/
│   │   └── gido  ──symlink──▶  ../../.gido/plugins/gido/rules
│   ├── hooks/
│   └── statusline-command.sh               ← install_statusline() (선택, Claude 플랫폼만)
│       + settings.json 에 statusLine 항목 추가
│
├── .bashrc            ← setup_path_auto() — export PATH="$HOME/.gido/bin:$PATH" 추가
├── .zshrc             ← (동일, 셸 자동 감지)
└── .config/fish/config.fish  ← set -gx PATH ~/.gido/bin $PATH
```

> `# Added by GIDO` 마커로 중복 추가 방지.
> PowerShell 환경: `~/Documents/WindowsPowerShell/Microsoft.PowerShell_profile.ps1`

---

## 3. Both Scope

Global 설치를 먼저 수행한 후, 프로젝트 디렉토리에 symlink만 추가한다.

```
PROJECT_ROOT/
├── .gido     ──symlink──▶  ~/.gido         ← init.rs Both scope
└── .claude   ──symlink──▶  ~/.claude       ← ~/.claude 존재 시만

~/ (HOME)
├── .gido/    (Global Scope와 동일)
└── .claude/  (Global Scope와 동일)
```

> Both scope 사용 시 `.gido/`는 실제 파일이 아니라 symlink.
> 프로젝트 내 `.git/hooks/` symlink는 Both scope에서도 project-local로 생성.

---

## 설치 단계 순서

```
1. .gido/ 디렉토리 골격 생성          create_gido_dev_structure_at()
   └── plugins/gido/{commands,skills,agents,templates,rules,hooks}/
       specs/, config/, data/, artifacts/

2. 플랫폼 디렉토리 생성               create_specific_platform_structures_with_dev()
   └── .claude/{skills,agents,commands,rules,hooks}/

3. GIDO 플러그인 추출 (임베드)         extract_gido_plugin()
   └── .gido/plugins/gido/ 전체 파일 추출

4. GIDO 코어 심볼릭 링크 생성         install_gido_core()
   ├── .claude/commands/gido  → .gido/plugins/gido/commands
   ├── .claude/skills/gido    → .gido/plugins/gido/skills
   ├── .claude/agents/gido    → .gido/plugins/gido/agents
   ├── .claude/rules/gido     → .gido/plugins/gido/rules
   └── .gido/templates/       ← plugins/gido/templates 병합

5. 설정 파일 복사                      copy_config_files()
   └── .gido/config/constitution.toml

6. [Global/Both 전용] 바이너리 설치   install_gido_binary()
   └── ~/.gido/bin/gido + PATH 추가

7. [Global/Both 전용] Statusline 설치 install_statusline() (선택)
   └── ~/.claude/statusline-command.sh
```

---

## 런타임 추가 생성 파일

초기 설치 후 실제 사용 중 생성되는 파일들.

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
