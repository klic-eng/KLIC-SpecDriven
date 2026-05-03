---
name: gido:chobo:guide
description: 스펙 작성을 위한 PDCA 방법론 학습 시
cli_command: gido chobo guide [phase]
category: chobo
arguments:
  - name: phase
    description: Specific PDCA phase (plan|design|check|act|report)
    required: false
    type: string
  - name: --examples
    description: Show practical examples for each phase
    required: false
    type: boolean
examples:
  - command: gido chobo guide
    description: Show complete PDCA overview
  - command: gido chobo guide plan
    description: Get help with Plan phase
  - command: gido chobo guide design --examples
    description: Get design examples
related:
  - gido:chobo:new
  - gido:chobo:next
  - gido:chobo:validate
workflows:
  - name: "PDCA Learning Workflow"
    steps:
      - gido:chobo:new
      - gido:chobo:guide plan
      - Write requirements.md
      - gido:chobo:guide design
      - Write design.md
      - Continue through all phases
---

# /gido:chobo:guide - PDCA Methodology Guide

## Overview

PDCA (Plan-Do-Check-Act) 방법론에 대한 대화형 가이드입니다. 5개 파일 Chobo 구조를 사용하여 효과적인 스펙을 작성하는 방법을 배울 수 있습니다.

**핵심 원칙**: 실습으로 학습. 각 PDCA 단계별 단계별 가이드.

## When to Use
- 처음 Chobo 스펙을 시작할 때
- 특정 PDCA 단계에서 막혔을 때
- 예시와 모범 사례가 필요할 때

> 📎 [Guide (Reference)](references/guide-reference.md)

## Tips

- **Start with Plan**: Always begin with requirements.md (Plan phase)
- **Follow the Cycle**: Plan → Design → Check → Act → Report
- **Iterate**: PDCA is a cycle, you can always improve
- **Document Everything**: Use Report phase to capture learnings

> 📎 [Troubleshooting](references/troubleshooting.md)


> 📎 [Exit Codes](references/exit-codes.md)
