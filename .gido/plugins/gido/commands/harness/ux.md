---
name: gido:harness:ux
description: GIDO harness UX - 스펙 기반 UI 구현 설계 또는 FDE 데모 프로토타입
cli_command: gido harness ux <brief>
category: harness
arguments:
  - name: brief
    description: UX 작업 요청 또는 스펙명
    required: true
    type: string
examples:
  - command: gido harness ux "hospital-reservation"
    description: Mode B — 스펙 기반 UI 구현 설계 → build 핸드오프
  - command: gido harness ux "병원 예약 시스템 고객 PT용 데모"
    description: Mode A — FDE HTML/CSS/JS 독립 프로토타입
related:
  - gido:harness:coord
  - gido:harness:build
  - gido:fde:brainstorm
---

# GIDO harness UX - 스펙 기반 UI 구현 설계 또는 FDE 데모 프로토타입

## 두 모드

| 모드 | 언제 | 기술 스택 | 출력 |
|------|------|---------|------|
| **A: FDE Prototype** | 고객 시연/데모 | HTML/CSS/JS 고정 | `.gido/prototypes/` |
| **B: Spec-Driven** | 스펙 기반 실제 구현 | 프로젝트 스택 따름 | build 핸드오프 |

**Mode B는 FDE 스킬을 사용하지 않는다.**
기술 스택은 스펙 또는 프로젝트 파일에서 읽어서 결정한다.
스펙에 기술 스택이 없으면 plan 트랙을 먼저 거친다.
