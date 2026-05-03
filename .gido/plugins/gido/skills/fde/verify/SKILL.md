---
name: gido:fde:verify
description: FDE 프로토타입 BRIEF 준수·가이드 위반 검증
category: fde
arguments:
  - name: target
    description: "프로토타입 이름 또는 variant 경로"
    required: false
    type: string
options:
  - name: --name
    description: "프로토타입 이름 (kebab-case, 예: hospital-reservation)"
    required: false
    type: string
  - name: --variant
    description: "특정 variant만 검증 (A, B, C)"
    required: false
    type: string
  - name: --strict
    description: "경고도 실패로 취급"
    required: false
    type: boolean
examples:
  - command: /gido:fde:verify --name korean-trade-investment-dashboard
    description: 최신 BRIEF와 variant-a 산출물을 기준으로 전체 검증
  - command: /gido:fde:verify --name korean-trade-investment-dashboard --variant A
    description: Variant A만 검증
related:
  - gido:fde:brainstorm
  - gido:fde:generate
  - gido:check:quality
  - gido:check:security
---

# /gido:fde:verify - FDE 프로토타입 검증

생성된 FDE 프로토타입이 **BRIEF 요구사항**, **fde-designer.md 규칙**, **오프라인 벤더 규칙**, **논리 일관성**을 충족하는지 검증합니다.

이 커맨드는 구현 후 빠진 화면/데이터/인터랙션/벤더가 없는지 확인하고,
필요하면 Context7 문서 기준으로 라이브러리 사용 방식까지 교차 점검합니다.

---

> 📎 [Reference](references/fde-verify-reference.md)
