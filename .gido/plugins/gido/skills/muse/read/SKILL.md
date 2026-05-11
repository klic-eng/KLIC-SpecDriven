---
name: gido:muse:read
description: MUSE 메모리 파일 내용 읽기
cli_command: gido muse read --type <type>
category: muse
arguments:
  - name: --type
    description: File type to read (soul, memory, heartbeat, instincts)
    required: true
    type: string
  - name: --format
    description: Output format (text, markdown, json)
    required: false
    type: string
examples:
  - command: gido muse read --type soul
    description: Read project soul
  - command: gido muse read --type memory --format json
    description: Read memory as JSON
related:
  - gido:muse:list
  - gido:muse:write
  - gido:muse:append
workflows:
  - name: "MUSE Read Workflow"
    steps:
      - gido:muse:list
      - gido:muse:read
      - Review content
      - gido:muse:append or gido:muse:write
---

# MUSE 메모리 파일 내용 읽기

## Overview

Read and display MUSE memory files. Access project soul, learned memory, activity heartbeat, or instinct patterns.

**Core principle**: Access learned knowledge. Read memory to understand what has been learned.

## When to Use
- Reviewing project identity and vision
- Checking learned patterns and knowledge
- Viewing activity history

> 📎 [Muse Read (Reference)](references/muse-read-reference.md)

## Steps

> **CLI 미구현 안내**: `gido muse read`는 현재 Rust CLI에 구현되지 않은 변형이다.
> 이 스킬은 Claude Code가 Read 도구로 직접 수행한다.

1. `--type` 값으로 대상 파일 결정 (`soul` → `soul.md`, `memory` → `memory.md`, 기타 동일)
2. Read 도구로 `.gido/muse/<file>` 직접 읽기
3. `--format json` 지정 시 섹션 단위 JSON 변환, 기본은 마크다운 그대로 출력

## 출력 형식
파일 내용을 마크다운으로 그대로 출력. `--format json` 시 섹션별 JSON 변환.

## Tips

- **JSON Format**: `--format json` 지정 시 섹션 단위로 JSON 변환
- **Regular Reviews**: Read memory weekly to refresh on learned patterns
- **대용량 파일 처리**: instincts.jsonl 같은 대용량은 Read 도구의 `offset/limit` 파라미터 활용

> 📎 [Troubleshooting](references/troubleshooting.md)




> 📎 [Exit Codes](references/exit-codes.md)
