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
    description: "빠른 모드. 질문/대안 제시 없이 자동 결정하되, 문서화 모드를 포함한 최종 Brief만 확인 (Gate 4만 유지)"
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
      - Approve documentation mode
      - Review Design Brief
      - gido:fde:generate
      - gido:fde:serve
---

# FDE 프로토타입 브레인스토밍 - 서비스 분류 + UX/UI 전략 설계


## 실행 절차 (반드시 이 순서를 따른다)

### Step 1: fde-triage 에이전트로 트랙 분류

1. Read 도구로 `.claude/agents/gido/fde-triage.md` 파일을 읽는다
2. Agent 도구를 호출한다:

```
[에이전트 지시문]
{fde-triage.md 파일 전체 내용}

[작업 요청]
서비스 설명: {{concept}}
플랫폼: {{--platform | "both"}}
시연 대상: {{--audience | "의사결정권자"}}
경험 레시피: {{--recipe | "자동 추천"}}
UI 세트 수: {{--sets | 1}}

위 에이전트 지시문에 따라 이 서비스를 분류하고 프로젝트 성격을 정의해주세요.

세트 수가 2 이상이면:
- 각 세트에 적용할 트랙을 지정하되, 각 트랙은 서로 달라야 합니다.
- 각 세트의 "디자인 차별화 방향"을 구체적으로 명시해주세요.
  (레이아웃 구조, 내비게이션 방식, 정보 밀도, 톤앤매너가 어떻게 다른지)

출력 형식은 에이전트 지시문의 "출력 형식" 섹션을 정확히 따르세요.
```

3. **[Gate 1]** Agent 결과를 아래 표 형식으로 요약하여 사용자에게 보여주고 확인을 받는다 (`--quick` 시 스킵)

```markdown

고객 현장 시연용 프레젠테이션급 UI 프로토타입을 설계합니다.
3단계 에이전트를 순차 호출하여 **분류 → 도메인 가이드 → 전략**을 수행합니다.

---

> 📎 [Reference](references/fde-brainstorm-reference.md)
