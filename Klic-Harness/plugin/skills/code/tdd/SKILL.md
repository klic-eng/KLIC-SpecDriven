---
name: code:tdd
description: TDD 사이클
cli_command: gido code tdd [feature]
claude_only: true
category: development
arguments:
  - name: feature
    description: Feature name to run TDD cycle for
    required: false
    type: string
  - name: --coverage
    description: Include coverage report
    required: false
    type: boolean
  - name: --watch
    description: Watch mode for file changes
    required: false
    type: boolean
examples:
  - command: gido tdd user-auth
    description: Run TDD cycle for user authentication
  - command: gido tdd --watch
    description: Start TDD watch mode
related:
  - gido:code:create
  - gido:code:review
  - superpowers:test-driven-development
workflows:
  - name: "TDD Development"
    steps:
      - gido:spec
      - gido:tdd
      - gido:code:review
      - gido:verify
---

# /gido:tdd - Test-Driven Development Cycle

## Overview

Execute the TDD (Test-Driven Development) cycle: RED (write failing test) → GREEN (make it pass) → REFACTOR (improve code).

**Core principle**: If you didn't watch the test fail, you don't know if it tests the right thing.

**Violating the letter of the rules is violating the spirit of the rules.**

## When to Use
- New features
- Bug fixes
- Refactoring

> 📎 [Reference](references/code-tdd-reference.md)

## Tips

- **One behavior per test**: "and" in name? Split it
- **Clear names**: `test_login_works` → `test_login_with_valid_credentials_returns_token`
- **Real code**: Avoid mocks when possible
- **종단반복만 허용**: 테스트 일괄 작성 금지. 한 번에 하나의 테스트 → 하나의 구현 반복 (K-TDD-003)
- **Watch it fail**: Never skip RED verification

