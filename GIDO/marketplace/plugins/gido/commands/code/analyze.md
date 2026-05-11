---
name: gido:code:analyze
description: 코드 구조·의존성·복잡도 분석
cli_command: gido code analyze <path> [options]
category: analysis
arguments:
  - name: path
    description: Code path to analyze
    required: true
    type: string
  - name: --format
    description: Output format (text, json, dot, svg)
    required: false
    type: string
  - name: --depth
    description: Analysis depth level
    required: false
    type: number
examples:
  - command: gido code analyze src/
    description: Analyze source code dependencies
  - command: gido code analyze lib/ --format dot
    description: Generate DOT graph for visualization
related:
  - gido:analyze:mapping
  - gido:analyze:gap
  - gido:analyze:impact
workflows:
  - name: "Code Analysis Workflow"
    steps:
      - gido code analyze <path>
      - Review dependency graph
      - Identify circular dependencies
      - gido code analyze <path> --format svg
---

# 코드 구조·의존성·복잡도 분석

## Overview

Analyze codebase dependency structures and relationships. Detects circular dependencies, visualizes module structures, and generates dependency graphs.

**Core principle**: Understand code structure. Visual analysis reveals architectural insights and code quality issues.

## When to Use
- Analyzing code dependencies
- Detecting circular dependencies
- Understanding module structure

> 📎 [Code Analyze (Reference)](references/code-analyze-reference.md)

## Steps

1. 대상 파일/디렉토리의 구조 분석 (모듈, 함수, 클래스 목록)
2. 의존성 그래프 생성 (import/use 관계)
3. 복잡도 측정 (순환 복잡도, 네스팅 깊이)
4. 출력 형식 (`--format` 미지정 시 stdout — 파일 생성 없음):
   ```
   ## Code Analysis: <path>
   - 구조: <모듈 수> 모듈, <함수 수> 함수
   - 복잡도: 평균 N, 최대 N (<파일:라인>)
   - 의존성: <주요 의존 모듈 목록>
   ```
5. **파일 생성 모드**: `--format dot|svg|json` 지정 시 동일 디렉토리에 결과 파일 저장 (멱등성 — 동일 입력 동일 출력)

## Tips

- **Visualize First**: Use `--format dot` or `--format svg` for visual insights
- **Check Circularity**: Circular dependencies indicate design issues
- **Group by Layer**: Understand architectural organization
- **JSON for Scripts**: Use `--format json` for programmatic analysis

> 📎 [Troubleshooting](references/troubleshooting.md)




> 📎 [Exit Codes](references/exit-codes.md)
