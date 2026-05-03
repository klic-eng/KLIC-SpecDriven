---
name: gido:fde:serve
description: FDE 프로토타입 로컬 프리뷰 서버 - 브라우저에서 바로 확인
category: fde
arguments:
  - name: name
    description: 프로토타입 이름 (예: hospital-reservation)
    required: false
    type: string
options:
  - name: --variant
    description: "특정 Variant 프리뷰 (A, B, C). Multi-Set 프로토타입용"
    required: false
    type: string
  - name: --all
    description: "모든 Variant를 동시에 서빙 (각각 고정 포트)"
    required: false
    type: boolean
examples:
  - command: /gido:fde:serve hospital-reservation
    description: Serve single-set prototype on port 9010
  - command: /gido:fde:serve hospital-reservation --variant A
    description: Serve Variant A on port 9010
  - command: /gido:fde:serve hospital-reservation --all
    description: Serve all variants simultaneously (A=9010, B=9020, C=9030)
related:
  - gido:fde:list
  - gido:fde:generate
  - gido:fde:export
workflows:
  - name: "FDE Preview Workflow"
    steps:
      - gido:fde:list
      - gido:fde:serve
      - Review in browser
---

# /gido:fde:serve - FDE 프로토타입 프리뷰

생성된 프로토타입을 로컬 서버로 띄워 브라우저에서 즉시 확인합니다.

---

> 📎 [Reference](references/fde-serve-reference.md)
