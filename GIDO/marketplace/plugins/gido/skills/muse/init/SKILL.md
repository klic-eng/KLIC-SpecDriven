---
name: gido:muse:init
description: MUSE 메모리 디렉토리 초기화
cli_command: gido muse init [options]
category: muse
arguments: []
options:
  - name: --force
    description: Force reinitialize even if MUSE already exists
    required: false
    type: boolean
  - name: --template
    description: Template to use (default, minimal, full)
    required: false
    type: string
examples:
  - command: gido muse init
    description: Initialize MUSE memory system
  - command: gido muse init --force
    description: Force reinitialize
related:
  - gido:muse:read
  - gido:muse:list
  - gido:muse:write
workflows:
  - name: "MUSE Setup Workflow"
    steps:
      - gido:muse:init
      - Write initial entries
      - gido:muse:analyze
      - Build pattern knowledge
---

# MUSE 메모리 디렉토리 초기화

## Overview

Initialize the MUSE (Meta-cognitive Universal Self-improvement Engine) memory system. Creates the core Markdown files for storing learned patterns, instincts, skills, and knowledge.

**Core principle**: Start with organized memory. Proper structure enables effective pattern learning and knowledge retention.

## When to Use
- Setting up MUSE for the first time
- Reinitializing corrupted MUSE files
- Creating fresh MUSE structure

> 📎 [Muse Init (Reference)](references/muse-init-reference.md)

## Steps

> **CLI 미구현 안내**: `gido muse init`은 현재 Rust CLI에 구현되지 않은 변형이다.
> 이 스킬은 Claude Code가 Bash/Write 도구로 직접 수행한다.

1. `.gido/muse/` 디렉토리 존재 확인 — 없고 `--force`도 없으면 STOP
2. 디렉토리 + 핵심 파일 생성 (Bash + Write 직접 사용):
   - `mkdir -p .gido/muse/skills .gido/muse/templates`
   - `memory.md` — 학습 패턴 저장소 (빈 헤더만 작성)
3. 완료 확인: `gido muse list`로 파일 목록 출력 (이 명령은 CLI에 구현됨)

## Tips

- **Start with soul.md**: Define project identity before learning patterns
- **Initialize Early**: Set up MUSE at project start for maximum learning
- **Backups**: Use `--force` carefully, it overwrites existing files
- **Templates**: Use `--template minimal` for simple projects
- **Full Template**: Use `--template full` for comprehensive setup with examples

> 📎 [Troubleshooting](references/troubleshooting.md)


## Integration with Claude Code
- Pattern-aware code suggestions
- Consistent coding style
- Automated quality checks



> 📎 [Exit Codes](references/exit-codes.md)
