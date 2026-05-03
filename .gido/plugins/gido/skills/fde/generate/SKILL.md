---
name: gido:fde:generate
description: FDE 프로토타입 생성 - Design Brief를 기반으로 HTML/CSS/JS 목업 UI 생성
category: fde
arguments:
  - name: brief
    description: "Design Brief 내용 또는 '이전 brainstorm 결과 사용'"
    required: false
    type: string
options:
  - name: --name
    description: "프로토타입 이름 (kebab-case, 예: hospital-reservation)"
    required: false
    type: string
  - name: --variant
    description: "특정 Variant만 생성 (A, B, C). Multi-Set brainstorm 후 사용"
    required: false
    type: string
  - name: --all
    description: "모든 Variant를 순차 생성 (Multi-Set brainstorm 후 사용)"
    required: false
    type: boolean
  - name: --offline
    description: "폰트를 로컬 번들 (기본: CDN)"
    required: false
    type: boolean
examples:
  - command: /gido:fde:generate --name hospital-reservation
    description: 1세트 생성 (BRIEF.md 사용)
  - command: /gido:fde:generate --name hospital-reservation --variant A
    description: Variant A만 생성 (BRIEF-A.md 사용)
  - command: /gido:fde:generate --name hospital-reservation --all
    description: 모든 Variant 순차 생성
related:
  - gido:fde:brainstorm
  - gido:fde:serve
  - gido:fde:export
workflows:
  - name: "FDE Creation Workflow"
    steps:
      - gido:fde:brainstorm
      - gido:fde:generate
      - gido:fde:serve
      - gido:fde:export
---

# /gido:fde:generate - FDE 프로토타입 생성

Design Brief를 기반으로 `.gido/prototypes/<name>/`에 HTML/CSS/JS 프로토타입을 생성합니다.

---

> 📎 [Reference](references/fde-generate-reference.md)
