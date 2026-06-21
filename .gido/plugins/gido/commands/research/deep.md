---
name: gido:research:deep
description: DuMate 재귀 딥리서치 - 다관점 출처 grounding + 루브릭 검증. /gido:research:deep <topic>
category: research
arguments:
  - name: topic
    description: 연구 주제 (자연어)
    required: true
    type: string
examples:
  - command: /gido:research:deep "바이브코딩 수익화 현실"
    description: 다관점 재귀 딥리서치 실행
related:
  - gido:research:deep
---

# /gido:research:deep

`gido:research:deep` 스킬을 실행한다. 메인 스레드가 Phase 0-5(triage→plan→search→verify→review)를 직접 오케스트레이션.

**사용**: `/gido:research:deep <topic>` — 주제를 인자로 전달. 스킬 본문의 지시를 그대로 따른다.

자세한 파이프라인/규칙은 `skills/research/deep/SKILL.md` 참조.
