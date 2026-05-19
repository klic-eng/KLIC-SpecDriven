---
name: gido:brainstorm
description: 브레인스토밍
arguments:
  - name: topic
    description: 브레인스토밍 주제 (예: "사용자 인증 시스템")
    required: false
  - name: --alternatives
    description: 대안 개수 (기본 3)
    required: false
  - name: --with-diagrams
    description: 아키텍처 다이어그램 포함
    required: false
---

# /gido:brainstorm - 브레인스토밍

아이디어 탐색 및 설계 브레인스토밍을 수행합니다.

## Steps

1. Accept topic; generate 3+ alternative approaches with trade-off analysis
2. Evaluate each alternative against criteria (scalability, security, complexity)
3. Select best-fit approach with explicit rationale for the choice
4. Output structured result: problem definition, explored options, decision, next steps
5. Recommend `/gido:spec new` to formalize the chosen approach into a spec

> 📎 [Reference](references/brainstorm-reference.md)
