---
name: gido:fde:brainstorm
description: FDE 프로토타입 브레인스토밍 - 서비스 분류 + UX/UI 전략 설계
category: fde
arguments:
  - name: concept
    description: "프로젝트/시스템 개요 (자연어, 예: '병원 예약관리 시스템')"
    required: true
    type: string
options:
  - name: --platform
    description: "desktop | mobile | both (기본: both)"
    required: false
    type: string
  - name: --screens
    description: "화면 수 제한 (기본 5-8)"
    required: false
    type: integer
  - name: --audience
    description: "시연 대상 (예: C-level, IT팀장, 현장실무자)"
    required: false
    type: string
  - name: --recipe
    description: "경험 레시피 (admin, landing, portfolio, kanban, map-dashboard, data-viz, presentation, monitor, interactive, explore). 하이브리드: landing+admin. 미지정시 자동 추천"
    required: false
    type: string
  - name: --sets
    description: "UI 세트 수 1~3 (기본: 1). 2 이상이면 세트마다 완전히 다른 디자인 방향을 적용"
    required: false
    type: integer
  - name: --style
    description: "디자인 스타일 (예: glassmorphism, material, corporate, minimal)"
    required: false
    type: string
  - name: --quick
    description: "빠른 모드. 질문/대안 제시 없이 자동 결정, 최종 Brief만 확인 (Gate 4만 유지)"
    required: false
    type: boolean
examples:
  - command: '/gido:fde:brainstorm "병원 예약관리 시스템"'
    description: 1세트 기본 brainstorm
  - command: '/gido:fde:brainstorm "금융 대시보드" --sets 2 --audience C-level'
    description: 2세트 - 완전히 다른 2가지 디자인 방향
  - command: '/gido:fde:brainstorm "물류 관제 시스템" --sets 3'
    description: 3개 트랙별 완전히 다른 UI
  - command: '/gido:fde:brainstorm "WMS 물류센터" --quick'
    description: 빠른 모드 - Gate 4만 유지
related:
  - gido:fde:generate
  - gido:fde:serve
  - gido:fde:export
workflows:
  - name: "FDE Creation Workflow"
    steps:
      - gido:fde:brainstorm
      - Review Design Brief
      - gido:fde:generate
      - gido:fde:serve
---

# /gido:fde:brainstorm - FDE 프로토타입 브레인스토밍

고객 현장 시연용 프레젠테이션급 UI 프로토타입을 설계합니다.
3단계 에이전트를 순차 호출하여 **분류 → 도메인 가이드 → 전략**을 수행합니다.

---

> 📎 [Reference](references/fde-brainstorm-reference.md)
