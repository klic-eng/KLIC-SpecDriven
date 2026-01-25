---
name: init
description: GIDO 프로젝트 초기화. .gido/ 디렉토리와 기본 설정 파일 생성.
disable-model-invocation: true
argument-hint: "[name] [--workflow <spec|quick|subagent|auto>] [--platform <claude|gemini|codex>]"
---

# GIDO Init - 프로젝트 초기화

새 GIDO 프로젝트를 초기화합니다.

## 사용법

```bash
/gido:init [name] [options]

# 옵션
--workflow, -w    워크플로우 선택 [spec, quick, subagent, auto]
--scope, -s       설치 범위 [project, global, both]
--platform, -p    플랫폼 선택 [claude, gemini, codex, auto]
--force           백업 후 덮어쓰기
--clean           기존 삭제 후 새로 설치
--deps            의존성 설치
--no-deps         의존성 설치 건너뛰기
--tools           도구 설치 [all, agent-browser, ...]
--no-tools        도구 설치 건너뛰기
--dev             개발 모드 (-dev 접미사)
--report          AI 위험평가 보고서 생성
```

## 워크플로우

| 워크플로우 | 설명 |
|-----------|------|
| `spec` (기본) | EARS + RFC 2119 명세 기반 개발 |
| `quick` | Get Shit Done 빠른 개발 |
| `subagent` | Superpowers 스킬 기반 개발 |
| `auto` | MoAI 멀티 에이전트 개발 |

## 플랫폼

| 플랫폼 | 설명 |
|--------|------|
| `claude` (기본) | Anthropic Claude Code |
| `gemini` | Google Gemini CLI |
| `codex` | OpenAI Codex |
| `auto` | 기존 폴더 자동 탐색 |

## 설치 범위

| 범위 | 설명 |
|------|------|
| `project` (기본) | 프로젝트 로컬 설치 (.gido-dev/) |
| `global` | 글로벌 설치 (~/.gido/) |
| `both` | 둘 다 설치 |

## 초기화 모드

| 모드 | 설명 |
|------|------|
| 기본 | 누락된 파일만 추가 (스마트 머지) |
| `--force` | 백업 후 덮어쓰기 |
| `--clean` | 기존 삭제 후 새로 설치 |

## 예시

```bash
# 기본 초기화 (현재 디렉토리)
/gido:init

# 새 프로젝트 생성
/gido:init my-app

# 특정 워크플로우
/gido:init my-app -w quick

# 여러 플랫폼
/gido:init my-app -p claude,gemini

# 개발 모드 + 위험평가 보고서
/gido:init my-app --dev --report

# 기존 설정 덮어쓰기
/gido:init . --force
```

## 생성되는 구조

```
.gido-dev/                    # 또는 .gido/
├── preferences.toml          # 사용자 설정
├── constitution.toml         # 절대 규칙
├── guidelines/               # 코딩 가이드라인
│   ├── _base.md
│   ├── typescript.md
│   ├── python.md
│   └── rust.md
├── main-modules/             # GIDO 코어 모듈
└── sub-modules/              # 외부 워크플로우
    └── workflow/
        ├── get-shit-done/
        ├── moai-adk/
        └── superpowers/

.claude/                      # Claude Code 설정
├── settings.json
├── rules/
├── skills/
└── hooks/
```

## CLI 동일 명령어

```bash
gido init my-app -w quick -p claude,gemini
```
