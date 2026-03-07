---
name: fde:brainstorm
description: FDE 프로토타입 브레인스토밍 - 서비스 분류 + 도메인 특화 가이드 + UX/UI 전략 설계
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
  - name: --sets
    description: "UI 세트 수 1~3 (기본: 1). 2 이상이면 세트마다 완전히 다른 디자인 방향을 적용"
    required: false
    type: integer
examples:
  - command: '/gido:fde:brainstorm "병원 예약관리 시스템"'
    description: 1세트 기본 brainstorm
  - command: '/gido:fde:brainstorm "금융 대시보드" --sets 2 --audience C-level'
    description: 2세트 - 완전히 다른 2가지 디자인 방향
  - command: '/gido:fde:brainstorm "물류 관제 시스템" --sets 3'
    description: 3세트 - 3개 트랙별 완전히 다른 UI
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
2단계 에이전트를 순차 호출하여 **분류 -> 전략**을 수행합니다.

---

## UI 세트 수 결정 (--sets)

| --sets | 동작 | 결과물 |
|--------|------|--------|
| 1 (기본) | 가장 적합한 트랙 1개로 설계 | BRIEF.md 1개 |
| 2 | 서로 **완전히 다른** 2가지 디자인 방향으로 설계 | BRIEF-A.md, BRIEF-B.md |
| 3 | 3개 트랙 각각 **완전히 다른** 디자인으로 설계 | BRIEF-A.md, BRIEF-B.md, BRIEF-C.md |

**핵심 규칙: 2세트 이상일 때 각 세트는 반드시 완전히 다른 디자인이어야 한다.**
- 다른 트랙 = 다른 레이아웃 구조
- 다른 트랙 = 다른 컬러 팔레트
- 다른 트랙 = 다른 내비게이션 패턴
- 다른 트랙 = 다른 핵심 화면 구성
- "비슷한데 색만 다른" 수준은 실패다. 고객이 보고 "이건 완전히 다른 제품이네"라고 느껴야 성공이다.

---

## 실행 절차 (반드시 이 순서를 따른다)

### Step 1: fde-triage 에이전트로 트랙 분류

1. Read 도구로 `.claude/agents/gido/fde-triage.md` 파일을 읽는다
2. Agent 도구를 호출한다. 프롬프트는 다음 구조로 구성한다:

```
[에이전트 지시문]
{fde-triage.md 파일 전체 내용}

[작업 요청]
서비스 설명: {{concept}}
플랫폼: {{--platform | "both"}}
시연 대상: {{--audience | "의사결정권자"}}
UI 세트 수: {{--sets | 1}}

위 에이전트 지시문에 따라 이 서비스를 분류하고 프로젝트 성격을 정의해주세요.

세트 수가 2 이상이면:
- 각 세트에 적용할 트랙을 지정하되, 각 트랙은 서로 달라야 합니다.
- 각 세트의 "디자인 차별화 방향"을 구체적으로 명시해주세요.
  (레이아웃 구조, 내비게이션 방식, 정보 밀도, 톤앤매너가 어떻게 다른지)

출력 형식은 에이전트 지시문의 "출력 형식" 섹션을 정확히 따르세요.
```

3. Agent 결과를 사용자에게 보여주고 확인을 받는다: "이 분류가 맞습니까?"
4. 사용자가 수정을 요청하면 반영 후 재확인

### Step 2: fde-architect 에이전트로 UX/UI 전략 설계

1. Read 도구로 `.claude/agents/gido/fde-architect.md` 파일을 읽는다
2. **세트 수만큼** Agent 도구를 호출한다. 각 호출의 프롬프트:

```
[에이전트 지시문]
{fde-architect.md 파일 전체 내용}

[입력: fde-triage 분류 결과]
{Step 1의 분류 결과 전문}

[작업 요청]
서비스: {{concept}}
플랫폼: {{--platform | "both"}}
화면 수 제한: {{--screens | "5-8"}}
시연 대상: {{--audience | "의사결정권자"}}

현재 설계할 세트: Variant {{A|B|C}}
이 세트에 적용할 트랙: {{해당 트랙명}}
디자인 차별화 방향: {{triage에서 지정한 차별화 방향}}

[다른 세트와의 차별화 필수 규칙]
- 이 세트는 다른 세트와 완전히 다른 디자인이어야 합니다.
- 레이아웃 구조가 달라야 합니다 (예: 사이드바 vs 탑바 vs 풀스크린)
- 컬러 팔레트가 달라야 합니다 (동일 계열 색상 금지)
- 내비게이션 패턴이 달라야 합니다
- 핵심 화면의 정보 배치가 달라야 합니다
- "색만 바꾼 복사본"은 절대 허용하지 않습니다

{{--sets >= 2일 때, 이미 완료된 다른 세트 요약을 여기에 포함}}

위 에이전트 지시문에 따라 UX 전략, UI 구조, 컴포넌트 체계를 설계해주세요.
출력 형식은 에이전트 지시문의 "출력 형식" 섹션을 정확히 따르세요.

[팔레트 카탈로그 - 반드시 _vendor/fde/themes/ 중 1개 선택]
| palette-id | 한글명 | 주 색상 | 추천 트랙 |
|-----------|-------|--------|---------|
| sky-blue | 스카이블루 | #0EA5E9 | Efficiency Engine |
| fresh-green | 프레시그린 | #16A34A | Public Standard |
| warm-sunset | 웜선셋 | #EA580C | High-Trust Domain |
| cool-indigo | 쿨인디고 | #4F46E5 | Efficiency Engine |
| vivid-purple | 비비드퍼플 | #7C3AED | High-Trust Domain |
| mono-slate | 모노슬레이트 | #475569 | Efficiency Engine |
| clean-mint | 클린민트 | #0D9488 | Public Standard |
| deep-navy | 딥네이비 | #1E293B | Efficiency Engine |
| solid-green | 솔리드그린 | #15803D | Public Standard |

팔레트는 트랙과 무관하게 자유롭게 선택할 수 있습니다.
출력 형식의 "디자인 토큰" 섹션에 `팔레트: {{한글명}} ({{palette-id}})` 형태로 반드시 명시하세요.
```

**중요**: 2번째, 3번째 세트 설계 시 이전 세트의 핵심 결정사항(레이아웃, 컬러, 내비게이션)을 요약하여 프롬프트에 포함한다. 에이전트가 "이미 나온 것과 겹치지 않게" 판단할 수 있어야 한다.

### Step 3: Design Brief 저장

**1세트 (--sets 1)**:
- Write `.gido/prototypes/{{name}}/BRIEF.md`

**2~3세트 (--sets 2 or 3)**:
- Write `.gido/prototypes/{{name}}/BRIEF-A.md`
- Write `.gido/prototypes/{{name}}/BRIEF-B.md`
- Write `.gido/prototypes/{{name}}/BRIEF-C.md` (3세트 시)

{{name}}은 concept에서 kebab-case로 자동 생성 (예: "병원 예약관리" -> "hospital-reservation")

**BRIEF 파일 규칙:**
- 인코딩: 반드시 UTF-8
- 팔레트 명시: `팔레트: {{한글명}} ({{palette-id}})` 형태로 반드시 포함
- 팔레트는 트랙과 무관하게 자유롭게 선택 가능

---

## 최종 출력

사용자에게 다음을 보여준다:

**1세트:**
```
FDE Design Brief 저장 완료!

경로: .gido/prototypes/{{name}}/BRIEF.md
트랙: {{주 트랙}}
화면 수: {{n}}개

다음 단계:
  /gido:fde:generate --name {{name}}
```

**2~3세트:**
```
FDE Design Brief 저장 완료! ({{sets}}세트)

Variant A: .gido/prototypes/{{name}}/BRIEF-A.md
  트랙: {{트랙A}} | 레이아웃: {{요약}} | 톤: {{요약}}

Variant B: .gido/prototypes/{{name}}/BRIEF-B.md
  트랙: {{트랙B}} | 레이아웃: {{요약}} | 톤: {{요약}}

Variant C: .gido/prototypes/{{name}}/BRIEF-C.md  (3세트 시)
  트랙: {{트랙C}} | 레이아웃: {{요약}} | 톤: {{요약}}

다음 단계:
  /gido:fde:generate --name {{name}}
```
