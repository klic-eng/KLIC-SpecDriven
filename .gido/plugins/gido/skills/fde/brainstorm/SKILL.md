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

고객 현장 시연용 프레젠테이션급 UI 프로토타입을 설계합니다.
3단계 에이전트를 순차 호출하여 **분류 → 도메인 가이드 → 전략**을 수행합니다.

## 실행 절차 (반드시 이 순서를 따른다)

```
[Step 1] fde-triage
    ↓
[Gate 1] 트랙 분류 확인 (--quick: 스킵)
    ↓
[Step 1.5] fde-domain-guide (Gate 없음 — 항상 자동 진행)
    ↓
[Step 2] fde-architect (세트 수만큼 호출)
    ↓
[Gate 2] 레이아웃 + 화면 목록 (--quick: 스킵)
    ↓
[Gate 3] 팔레트 선택 (--quick: 스킵)
    ↓
[Gate 3.5] 문서화 모드 결정 (--quick: 스킵)
    ↓
[Gate 4] 최종 Brief 확인 → 파일 저장
```

---

### Step 1: fde-triage 에이전트로 트랙 분류

`Agent(subagent_type: gido:fde-triage)` 호출:

```
서비스 설명: {{concept}}
플랫폼: {{--platform | "both"}}
시연 대상: {{--audience | "의사결정권자"}}
경험 레시피: {{--recipe | "자동 추천"}}
UI 세트 수: {{--sets | 1}}

이 서비스를 분류하고 프로젝트 성격을 정의해주세요.

세트 수가 2 이상이면:
- 각 세트에 적용할 트랙을 지정하되, 각 트랙은 서로 달라야 합니다.
- 각 세트의 "디자인 차별화 방향"을 구체적으로 명시해주세요.
  (레이아웃 구조, 내비게이션 방식, 정보 밀도, 톤앤매너가 어떻게 다른지)
```

**[Gate 1]** triage 결과를 아래 표 형식으로 요약하여 사용자에게 보여주고 확인을 받는다 (`--quick` 시 스킵)

```markdown
## Step 1/3 — 트랙 분류

| 항목 | 결과 |
|------|------|
| 서비스 | {{concept}} |
| 주 트랙 | {{주 트랙}} |
| 보조 트랙 | {{보조 트랙 또는 "-"}} |
| 판단 근거 | {{1-2줄 요약}} |

| 설계 원칙 | 금기 |
|-----------|------|
| {{원칙1}} | {{금기1}} |
| {{원칙2}} | {{금기2}} |

이 분류가 맞습니까?
```

사용자가 수정을 요청하면 반영 후 재확인한다.

---

### Step 1.5: fde-domain-guide 에이전트로 도메인 특화 가이드 생성

Gate 없음 — Gate 1 승인 직후 자동 진행한다. (`--quick` 포함 항상 실행)

`Agent(subagent_type: gido:fde-domain-guide)` 호출:

```
[입력: fde-triage 분류 결과]
{Step 1의 분류 결과 전문}

서비스 설명: {{concept}}
시연 대상: {{--audience | "의사결정권자"}}

도메인 특화 가이드를 작성해주세요.
특히 "서비스 에센스" 1줄을 반드시 포함하세요.
```

결과를 아래 형식으로 요약하여 사용자에게 보여준다 (확인 불필요, 바로 Step 2 진행):

```markdown
## Step 2/3 — 도메인 가이드

> **에센스**: {{서비스 에센스 1줄}}

| 항목 | 내용 |
|------|------|
| 산업군 | {{산업군}} |
| 주 사용자 | {{직군}} |
| 사용 환경 | {{디바이스 + 상황}} |

**킬러 디테일** / **도메인 용어** / **시연 포인트** — 요약 3줄
```

---

### Step 2: fde-architect 에이전트로 UX/UI 전략 설계

**세트 수만큼** `Agent(subagent_type: gido:fde-architect)` 호출:

```
[입력: fde-triage 분류 결과]
{Step 1의 분류 결과 전문}

[입력: fde-domain-guide 도메인 가이드]
{Step 1.5의 도메인 가이드 전문}

서비스: {{concept}}
플랫폼: {{--platform | "both"}}
화면 수 제한: {{--screens | "5-8"}}
시연 대상: {{--audience | "의사결정권자"}}
경험 레시피: {{--recipe 또는 triage에서 추천된 레시피}}

현재 설계할 세트: Variant {{A|B|C}}
이 세트에 적용할 트랙: {{해당 트랙명}}
디자인 차별화 방향: {{triage에서 지정한 차별화 방향}}

[다른 세트와의 차별화 필수 규칙]
- 레이아웃 구조 / 컬러 팔레트 / 내비게이션 패턴 / 화면 정보 배치가 달라야 합니다
- "색만 바꾼 복사본"은 절대 허용하지 않습니다

{{--sets >= 2일 때, 이미 완료된 다른 세트 요약을 여기에 포함}}

[도메인 가이드 반영 필수]
- "서비스 에센스" 1줄을 UX 전략의 첫 줄에 그대로 인용하세요
- 도메인 용어를 화면명/컴포넌트명에 반영하세요
- 화면별 킬러 디테일을 해당 화면 설계에 반드시 포함하세요
- 시연 포인트를 인터랙션 목록에 우선 반영하세요
```

**중요**: 2번째, 3번째 세트 설계 시 이전 세트의 핵심 결정사항(레이아웃, 컬러, 내비게이션)을 요약하여 프롬프트에 포함한다.

---

### Step 2.5: architect 결과 분할 제시 (Gate 2 + Gate 3 + Gate 3.5)

architect 에이전트가 일괄 반환한 결과를 섹션별로 분할하여 순차 제시한다. (`--quick` 시 전부 스킵)

**[Gate 2]** architect 결과에서 **레이아웃 + 화면 목록** 섹션만 추출하여 사용자에게 제시
- 레이아웃 대안이 없으면 오케스트레이터가 2-3개 대안을 직접 구성하여 비교표로 제시
- 첫 뷰포트가 하나의 컴포지션으로 읽히는지, 화면별 목적이 겹치지 않는지 함께 확인
- "이 레이아웃과 화면 구성으로 진행할까요?" → 사용자 선택/승인
- 사용자가 다른 레이아웃을 선택하면 Brief의 해당 값만 교체 (architect 재호출 불필요)

**[Gate 3]** architect 결과 섹션 7에서 **7-1 팔레트만** 사용자 선택 대상으로 제시
- 팔레트 카탈로그에서 2-3개 추천을 비교표로 제시
- "이 팔레트로 진행할까요?" → 사용자 선택/승인
- 사용자가 다른 팔레트를 선택하면 Brief의 `7-1. 팔레트:` 값만 교체 (architect 재호출 불필요)
- 7-2 시맨틱 토큰 / 7-3 구조 토큰은 사용자 선택 없이 architect 결과 그대로 BRIEF에 자동 포함

**[Gate 3.5]** **문서화 모드** 결정 (multi-set이어도 전역 1회만)
- `embedded`(BRIEF 내부 포함) vs `separate`(`GIDO-DESIGN.md` + `GIDO-CSS-GUIDE.md` 별도 문서) 중 1개 선택
- `separate` 선택 시 Brief에 `참조 문서: GIDO-DESIGN.md, GIDO-CSS-GUIDE.md` 명시
- `--quick` 시 스킵 (Gate 4에서 자동 추천값 명시)

---

### Step 3: Design Brief 저장 (Gate 4 승인 후에만)

**[Gate 4]** 최종 Brief 전문 제시 → **사용자 최종 승인 후에만** 파일 저장

**1세트 (`--sets 1`)**:
- Write `.gido/prototypes/{{name}}/YYYY-MM-DD-BRIEF.md`

**2~3세트 (`--sets 2` or `3`)**:
- Write `.gido/prototypes/{{name}}/YYYY-MM-DD-BRIEF-A.md`
- Write `.gido/prototypes/{{name}}/YYYY-MM-DD-BRIEF-B.md`
- Write `.gido/prototypes/{{name}}/YYYY-MM-DD-BRIEF-C.md` (3세트 시)

- `YYYY-MM-DD`는 브레인스토밍 실행일. 재실행 시 날짜가 달라져 이전 Brief 보존됨
- `{{name}}`은 concept에서 kebab-case 자동 생성

**BRIEF 파일 규칙:**
- 인코딩: 반드시 UTF-8
- 팔레트 명시: `팔레트: {{한글명}} ({{palette-id}})` 형태로 반드시 포함 (섹션 7-1)
- 문서화 모드 명시: `문서화 모드: embedded|separate`
- `separate`면 참조 문서 명시: `참조 문서: GIDO-DESIGN.md, GIDO-CSS-GUIDE.md`
- **승인 마커**: 파일 최상단에 `<!-- APPROVED: YYYY-MM-DDTHH:MM:SS -->` 삽입 (Gate 4 통과 증거)

<HARD-GATE>
이 파일의 모든 절차를 완료하고 Gate 4 승인을 받기 전까지, 어떤 구현도 수행하지 않는다.
</HARD-GATE>

> 📎 [Reference](references/fde-brainstorm-reference.md)
