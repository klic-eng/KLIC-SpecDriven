---
name: gido:fde:export
description: FDE 프로토타입 ZIP 내보내기 - 고객 전달용 압축 파일 생성
category: fde
arguments:
  - name: name
    description: 프로토타입 이름 (예: hospital-reservation)
    required: false
    type: string
options:
  - name: --variant
    description: "특정 Variant만 내보내기 (A, B, C)"
    required: false
    type: string
  - name: --all
    description: "모든 Variant를 개별 ZIP으로 내보내기"
    required: false
    type: boolean
examples:
  - command: /gido:fde:export hospital-reservation
    description: Export entire prototype (including all variants)
  - command: /gido:fde:export hospital-reservation --variant A
    description: Export Variant A only
  - command: /gido:fde:export hospital-reservation --all
    description: Export each variant as separate ZIP
related:
  - gido:fde:list
  - gido:fde:generate
  - gido:fde:serve
workflows:
  - name: "FDE Delivery Workflow"
    steps:
      - gido:fde:list
      - gido:fde:export
      - Deliver ZIP to client
---

# /gido:fde:export - FDE 프로토타입 내보내기

프로토타입을 ZIP 파일로 압축하여 고객에게 전달할 수 있게 합니다.
`_vendor/` 공유 라이브러리도 함께 포함하여 오프라인 실행 가능한 패키지를 생성합니다.

---

> 📎 [Reference](references/fde-export-reference.md)
