---
name: gido:analyze:reverse
description: 기존 코드에서 스펙 역추출
cli_command: gido analyze reverse <action> [target]
category: analyze
arguments:
  - name: action
    description: Action to perform (scan, binary, review, approve, finalize, languages)
    required: false
    type: string
  - name: target
    description: Path or file to analyze
    required: false
    type: string
  - name: --name
    description: Spec name for generated output
    required: false
    type: string
  - name: --min-confidence
    description: Minimum confidence threshold (0.0-1.0)
    required: false
    type: number
examples:
  - command: gido analyze reverse scan src/ --name my-project
    description: Scan source code and generate spec
  - command: gido analyze reverse binary ./app --all --graph
    description: Analyze binary with decompilation graph
  - command: gido analyze reverse review my-project
    description: Review generated spec before approval
related:
  - gido:spec
  - gido:check:spec
  - gido:code:create
workflows:
  - name: "Reverse Engineering Workflow"
    steps:
      - gido:analyze:reverse scan
      - gido:analyze:reverse review
      - gido:analyze:reverse approve
      - gido:analyze:reverse finalize
---

# 기존 코드에서 스펙 역추출

## Overview

Reverse-engineer legacy codebases to extract EARS + RFC 2119 spec documents. Analyzes source code or binaries to generate structured requirements.

**Core principle**: Understand the past to document the future. Legacy code deserves specs too.

## When to Use
- Documenting legacy codebase
- Onboarding to existing projects
- Spec-driven adoption for legacy systems

> 📎 [Analyze Reverse (Reference)](references/analyze-reverse-reference.md)

## Steps

1. 대상 코드 파일 로드 및 구조 파싱 (함수, 클래스, 모듈)
2. 각 함수/클래스의 역할을 자연어로 추출
3. EARS + RFC 2119 형식으로 요구사항 초안 생성
4. 기존 스펙과 대조 — 중복 요구사항 식별
5. 결과:
   - `scan` 액션: 초안을 `.gido/specs/<name>/requirements.md`에 저장 (검토 전 자동 적용 아님)
   - `review` 액션: 신뢰도별 분류 표시 (read-only)
   - `approve` 액션: 사용자 확인 후 초안을 정식 스펙으로 승격
   - `finalize` 액션: 매핑 등록 + 스펙 상태 `approved`로 전환

**상태 변경**: `scan`/`approve`/`finalize`는 파일 생성/수정 발생. `review`는 read-only.

## Tips

- **High Confidence Target**: Aim for 80%+ confidence for auto-acceptance
- **Review Low Items**: Always review <60% confidence requirements
- **Document Decisions**: Add notes for manual modifications
- **Incremental**: Start with smaller modules for better accuracy
- **Preserve Context**: Keep original code structure in spec

> 📎 [Troubleshooting](references/troubleshooting.md)




> 📎 [Exit Codes](references/exit-codes.md)
