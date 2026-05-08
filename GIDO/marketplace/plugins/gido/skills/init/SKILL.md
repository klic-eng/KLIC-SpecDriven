---
name: gido:init
description: GIDO 프로젝트 초기화 - 설치 유형 선택 후 전체 환경 구성
cli_command: gido init [path] [options]
category: project
arguments:
  - name: path
    description: Path to initialize (default: current directory)
    required: false
    type: string
  - name: --name
    description: Project name
    required: false
    type: string
  - name: --global
    description: Global installation (~/.gido/)
    required: false
    type: boolean
  - name: --platform
    description: Platform target (claude, gemini, codex, all)
    required: false
    type: string
  - name: --template
    description: Project template (default, minimal, full)
    required: false
    type: string
examples:
  - command: gido init .
    description: Initialize current directory (project)
  - command: gido init --global
    description: Global installation (~/.gido/)
  - command: gido init . --platform claude
    description: Initialize for Claude Code
related:
  - gido:spec
  - gido:project:status
  - gido:help
workflows:
  - name: "Init Workflow"
    steps:
      - gido:init
      - gido:spec new
      - gido:project:plan
      - gido:code:create
---

# GIDO 프로젝트 초기화 - 설치 유형 선택 후 전체 환경 구성

## Execution (실행 지시사항)

이 스킬이 호출되면 반드시 아래 단계를 순서대로 수행한다.

---

### Step 1: 설치 유형 결정

사용자가 `--global` 또는 `--project` 인수를 명시하지 않은 경우, **반드시 먼저 묻는다**:

> **GIDO를 어디에 설치할까요?**
>
> 1. **프로젝트 설치** (`gido init . --platform claude`)
>    - 현재 디렉토리에 `.gido/` 생성
>    - 팀 공유 가능, git으로 관리
>    - 권장: 신규 프로젝트 시작 시
>
> 2. **글로벌 설치** (`gido init --global --platform claude`)
>    - `~/.gido/` 에 전역 설정 생성
>    - 모든 프로젝트에서 공통 사용
>    - 권장: 개인 설정 한 번만 구성 시

사용자가 선택할 때까지 다음 단계로 넘어가지 않는다.

---

### Step 2: gido 설치 실행

선택에 따라 Bash로 실행한다:

**프로젝트 설치 선택 시:**
```bash
gido init . --platform claude
```

**글로벌 설치 선택 시:**
```bash
gido init --global --platform claude
```

실행 결과(stdout/stderr)를 사용자에게 그대로 보여준다.

---

### Step 3: 설치 완료 후 스킬 목록 안내

설치 성공 후 아래 내용을 출력한다:

```
✅ GIDO 초기화 완료!

🛠  사용 가능한 주요 스킬:
  /gido:spec:new       - 새 스펙 생성
  /gido:spec:list      - 스펙 목록 조회
  /gido:code:create    - 스펙→코드 생성 (TDD)
  /gido:code:review    - 코드 리뷰
  /gido:check:quality  - 코드 품질 검사
  /gido:check:security - 보안 취약점 검사
  /gido:analyze:gap    - 갭 분석
  /gido:harness:coord  - AI 에이전트 오케스트레이션
  /gido:fde:brainstorm - FDE 브레인스토밍
  /gido:sponte:run     - 자율 실험 루프

📖 전체 스킬 목록: /gido:tools:list
🚀 다음 단계: /gido:spec:new <스펙명>
```

---

## When to Use
- 새 프로젝트 시작
- 스펙 주도 개발 환경 구성
- GIDO 워크스페이스 초기화

> 📎 [Init Reference](references/init-reference.md) | [Troubleshooting](references/troubleshooting.md) | [Exit Codes](references/exit-codes.md)
