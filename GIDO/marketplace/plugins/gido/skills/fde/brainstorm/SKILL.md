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

## HARD-GATE (구현 차단 규칙)

<HARD-GATE>
Design Brief가 **사용자 최종 승인**을 받기 전까지, 어떤 구현(코드 생성, 파일 생성, fde:generate 호출)도 절대 수행하지 않는다.
이 규칙은 프로젝트 복잡도와 무관하게 **모든 브레인스토밍에 예외 없이** 적용된다.
"간단한 프로젝트라서 바로 만들어도 되겠다"는 합리화를 금지한다.
</HARD-GATE>

## 요구사항 (EARS + RFC 2119)

🟢 **[G-SFR-FDE-001]** MVP
WHEN 사용자가 `/gido:fde:brainstorm` 커맨드를 실행하면,
시스템은 fde-triage → fde-domain-guide → fde-architect 에이전트를 순차 호출 **MUST** 한다.

🟢 **[G-SFR-FDE-002]** MVP
WHEN `--quick` 플래그가 지정된 경우,
시스템은 Gate 1~3을 스킵하고 Gate 4(최종 Brief 확인)만 **MUST** 유지한다.

🟢 **[G-SFR-FDE-003]** MVP
WHEN `--sets` 값이 2 이상인 경우,
시스템은 각 세트마다 완전히 다른 디자인 방향(레이아웃, 팔레트, 내비게이션)을 **MUST** 적용한다.

🔵 **[G-SFR-FDE-004]** Core
WHEN 팔레트와 레이아웃의 호환성이 비호환으로 판정되면,
시스템은 경고를 표시하고 대안을 **SHOULD** 제시한다.

🟢 **[G-SFR-FDE-005]** MVP
IF Gate 4에서 사용자가 Brief를 승인하지 않으면,
시스템은 사후 조정(팔레트/레이아웃/화면 변경)을 **MUST** 지원한다.

🔵 **[G-SFR-FDE-006]** Core
IF 에이전트 호출이 실패하면,
시스템은 오류 원인을 사용자에게 **MUST** 보고하고, 재시도 여부를 **SHOULD** 확인한다.

## 대화형 설계 원칙

### 질문은 한 번에 하나씩
- concept에서 파악 불가한 핵심 결정만 1개씩 순차 질문 (최대 4개)
- 객관식(a/b/c/d) 우선, `--recipe`/`--audience` 지정 시 건너뜀
- 질문 스킵은 사전 질의 생략이며, Gate(사후 확인)는 여전히 발동한다

### 섹션별 점진적 승인 (Gate-에이전트 바인딩)

Gate와 에이전트 호출의 정확한 매핑:

```
[사전 질문] Q1~Q4 (필요한 것만, --quick 시 전부 스킵)
    ↓
[Step 1] fde-triage 에이전트 호출
    ↓
[Gate 1] triage 결과 확인 (트랙 + 레시피 + 프로젝트 성격)
    → 사용자 승인 후 다음 단계 (--quick 시 스킵)
    ↓
[Step 1.5] fde-domain-guide 에이전트 호출 (Gate 없음 — 자동 진행)
    ↓
[Step 2] fde-architect 에이전트 호출 (triage + domain-guide 결과 모두 전달)
    ↓
[Gate 2] architect 결과 중 "레이아웃 + 화면 목록" 섹션만 추출하여 제시
    → 레이아웃 2-3개 대안 + 추천 → 사용자 선택
    → 사용자 승인 후 다음 단계 (--quick 시 스킵)
    ↓
[Gate 3] architect 결과 중 "디자인 토큰 + 팔레트" 섹션만 추출하여 제시
    → 팔레트 2-3개 대안 + 추천 → 사용자 선택
    → 사용자가 변경하면 해당 값만 교체 (architect 재호출 불필요)
    → 사용자 승인 후 다음 단계 (--quick 시 스킵)
    ↓
[Gate 4] 최종 Brief 전문 제시
    → 사용자 최종 승인 후에만 파일 저장
```

**Gate 2/3의 architect 결과 분할 규칙:**
- architect 에이전트는 레이아웃 + 디자인 토큰 + 화면 목록을 일괄 반환한다
- 오케스트레이터(brainstorm 커맨드)가 결과를 섹션별로 분할하여 Gate 2, Gate 3에 순차 제시한다
- Gate 3에서 사용자가 팔레트를 변경해도 architect를 재호출하지 않는다. 오케스트레이터가 Brief의 해당 값만 교체한다

### 팔레트-레이아웃 호환성 가드레일

팔레트 또는 레이아웃 교체 시(Gate 3, Gate 4 사후 조정) 양방향 호환성을 검증한다:

| 레이아웃 톤 | 해당 레이아웃 | 호환 팔레트 | 비호환 팔레트 |
|------------|------------|-----------|------------|
| 다크 관제형 | monitor 방안 C, Q4 "다크 관제형" | deep-navy, mono-slate, cool-indigo, vivid-purple | clean-mint, fresh-green, warm-sunset, sky-blue, solid-green |
| 밝은 클린형 | 의료/교육, Q4 "깔끔 전문가형" | sky-blue, fresh-green, clean-mint, solid-green, cool-indigo | deep-navy, mono-slate, vivid-purple, warm-sunset |
| 화려 임팩트형 | landing 히어로 중심, presentation | vivid-purple, warm-sunset, cool-indigo, deep-navy, sky-blue | mono-slate, solid-green, fresh-green, clean-mint |
| 중립/범용 | admin, data-viz, kanban, explore | 모든 팔레트 | — |

- 하이브리드 레시피: **앞에 오는 레시피가 주 레시피** (순서=우선순위). `--quick` 시 순서 기반 자동 결정. 모호하면 "중립/범용" 폴백
- 비호환 시 경고 + 대안 제시 → 강제 선택 허용 (Brief에 `⚠️ 비표준 팔레트 조합` 주석)
- **레이아웃 변경 시에도** 현재 팔레트와의 호환성 재검증 (양방향)
- `--quick` 검증 주체: 오케스트레이터가 architect 결과 수신 직후(Gate 4 제시 전) 호환성 자동 교정
- 자동 교정 우선순위: 프로젝트 분류 트랙(triage)의 추천 팔레트 중 호환인 것 → 원래 팔레트와 색조 유사 → 카탈로그 순서. 교정 시 사용자에게 고지
- `--quick` 자동 결정 시 비호환 조합은 절대 선택하지 않는다

### `--quick` 모드 (빠른 실행)
- 질문(Q1~Q4) 전부 스킵, 모든 결정을 LLM 자동 확정
- Gate 1~3 스킵, **Gate 4(최종 Brief 확인)만 유지**
- 사용자가 "빨리 만들어줘", "바로 진행" 등을 요청하면 `--quick`과 동일하게 동작
- 수정이 필요하면 Gate 4에서 사후 조정:

```
"팔레트 바꿔줘" → 호환성 가드레일 검증 후 값 교체 → Brief 재제시
"레이아웃 바꿔줘" → 2-3개 대안 제시 → 사용자 선택 → 현재 팔레트와 호환성 재검증 → Brief 재제시
"레시피 바꿔줘" → 재실행 안내 → 거부 시 현재 Brief 유지하고 Gate 4 계속
"화면 추가/삭제" → 화면 목록 직접 수정 → Brief 재제시
"이대로 OK" → Brief 저장
```

### 다중 접근법 + 사용자 선택
- 레이아웃/팔레트에서 2-3개 대안 제시 + 추천 + 사유 (`--quick` 시 자동 확정)
- 에이전트가 일방 결정하지 않고, 사용자가 선택

### YAGNI 원칙
- 시연 대상에게 불필요한 화면은 과감히 제거
- 제거 시 사용자에게 알림: "설정 화면은 C-level 대상이므로 제외했습니다. 포함하시겠습니까?"

---

## UI 세트 수 결정 (--sets)

| --sets | 동작 | 결과물 |
|--------|------|--------|
| 1 (기본) | 가장 적합한 트랙 1개로 설계 | BRIEF.md 1개 |
| 2 | 서로 **완전히 다른** 2가지 디자인 방향으로 설계 | BRIEF-A.md, BRIEF-B.md |
| 3 | 3개 트랙 각각 **완전히 다른** 디자인으로 설계 | BRIEF-A.md, BRIEF-B.md, BRIEF-C.md |

**핵심 규칙: 2세트 이상일 때 각 세트는 반드시 완전히 다른 디자인이어야 한다.**
- 다른 트랙 = 다른 레이아웃 구조 / 다른 컬러 팔레트 / 다른 내비게이션 패턴 / 다른 핵심 화면 구성
- "비슷한데 색만 다른" 수준은 실패다. 고객이 보고 "이건 완전히 다른 제품이네"라고 느껴야 성공이다.

---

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

4. 사용자가 수정을 요청하면 반영 후 재확인

### Step 1.5: fde-domain-guide 에이전트로 도메인 특화 가이드 생성

Gate 없음 — Gate 1 승인 직후 자동 진행한다. (`--quick` 포함 항상 실행)

1. Read 도구로 `.claude/agents/gido/fde-domain-guide.md` 파일을 읽는다
2. Agent 도구를 호출한다:

```
[에이전트 지시문]
{fde-domain-guide.md 파일 전체 내용}

[입력: fde-triage 분류 결과]
{Step 1의 분류 결과 전문}

[작업 요청]
서비스 설명: {{concept}}
시연 대상: {{--audience | "의사결정권자"}}

위 에이전트 지시문에 따라 도메인 특화 가이드를 작성해주세요.
특히 "서비스 에센스" 1줄을 반드시 포함하세요.

출력 형식은 에이전트 지시문의 "출력 형식" 섹션을 정확히 따르세요.
```

3. Agent 결과를 아래 표 형식으로 요약하여 사용자에게 보여준다 (확인 불필요, 바로 Step 2 진행)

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

### Step 2: fde-architect 에이전트로 UX/UI 전략 설계

1. Read 도구로 `.claude/agents/gido/fde-architect.md` 파일을 읽는다
2. **세트 수만큼** Agent 도구를 호출한다:

```
[에이전트 지시문]
{fde-architect.md 파일 전체 내용}

[입력: fde-triage 분류 결과]
{Step 1의 분류 결과 전문}

[입력: fde-domain-guide 도메인 가이드]
{Step 1.5의 도메인 가이드 전문}

[작업 요청]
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
- "도메인 용어 사전"의 용어를 화면명/컴포넌트명에 반영하세요
- "화면별 킬러 디테일"을 해당 화면 설계에 반드시 포함하세요
- "시연 포인트"를 인터랙션 목록에 우선 반영하세요

[프론트엔드 디자인 가드레일]
- 먼저 이 프로젝트가 `brand-landing | product-story | utility-app | dashboard` 중 어디에 가까운지 선언하고, 그 모드에 맞는 정보 밀도와 화면 리듬을 설계하세요
- 브랜드/프로모션 성격의 화면은 첫 뷰포트가 하나의 컴포지션으로 읽혀야 하며, 브랜드/제품명이 hero-level 신호여야 합니다
- 랜딩/프레젠테이션 계열은 풀블리드 히어로 또는 edge-to-edge visual plane을 기본값으로 사용하고, 히어로 안에 카드/통계 스트립/배지/플로팅 칩을 얹지 마세요
- 웹앱/대시보드 계열은 히어로 연출보다 유틸리티, 상태 가시성, 탐색 명확성, 작업 우선순위를 더 강하게 드러내세요
- 모든 화면은 `하나의 주 목적 + 하나의 핵심 headline + 하나의 주요 action`을 가져야 하며, dashboard/monitoring처럼 다중 상태 신호가 필요한 경우를 제외하고는 동급 위계의 박스를 과도하게 늘어놓지 마세요
- 실제 제품/장소/업무 맥락이 느껴지는 visual anchor를 각 핵심 화면에 1개씩 두세요. 추상 배경만으로 메인 비주얼을 대체하지 마세요
- 이 단계는 화면 목적, 모드, 정보 위계를 결정하는 단계입니다. 최종 Brief에는 최소한 `모드`, `핵심 headline`, `주요 action/CTA`, `정보 위계 요약`, `visual anchor`, `화면별 주 목적`이 남도록 설계하세요
- 카드 사용은 기본값이 아닙니다. 경계선/배경/라운딩을 제거해도 이해와 인터랙션이 유지되면 카드로 설계하지 마세요
- 첫 화면과 각 주요 화면에서 clutter를 줄이세요. pill cluster, 과도한 stat strip, 의미 없는 icon row, 경쟁하는 텍스트 블록을 기본적으로 배제하세요
- 색은 장식이 아니라 의미에 매핑하세요. 팔레트는 semantic role 중심으로 사용하고, 액센트 컬러 남용이나 보라색/다크모드 편향을 피하세요
- 모션은 장식이 아니라 존재감과 위계를 만드는 수단입니다. 시연 가치가 높은 화면에는 2~3개의 의도적 motion 아이디어를 포함하되, 노이즈성 애니메이션은 피하세요
- 세트가 2개 이상이면 레이아웃/내비게이션뿐 아니라 정보 밀도, 시선 흐름, 강조 방식, 시연 스토리텔링까지 명확히 다르게 설계하세요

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

**중요**: 2번째, 3번째 세트 설계 시 이전 세트의 핵심 결정사항(레이아웃, 컬러, 내비게이션)을 요약하여 프롬프트에 포함한다.

### Step 2.5: architect 결과 분할 제시 (Gate 2 + Gate 3)

architect 에이전트가 일괄 반환한 결과를 섹션별로 분할하여 순차 제시한다. (`--quick` 시 전부 스킵)

1. **[Gate 2]** architect 결과에서 **레이아웃 + 화면 목록** 섹션만 추출하여 사용자에게 제시
   - 레이아웃 대안이 없으면 오케스트레이터가 2-3개 대안을 직접 구성하여 비교표로 제시
   - 제시할 때 반드시 함께 확인한다: 첫 뷰포트가 하나의 컴포지션으로 읽히는지, 브랜드/핵심 작업이 첫 화면에서 충분히 강하게 보이는지, 화면별 목적이 겹치지 않는지, clutter가 과도하지 않은지
   - "이 레이아웃과 화면 구성으로 진행할까요?" → 사용자 선택/승인
   - 사용자가 다른 레이아웃을 선택하면 Brief의 해당 값만 교체 (architect 재호출 불필요)

2. **[Gate 3]** architect 결과에서 **디자인 토큰 + 팔레트** 섹션만 추출하여 사용자에게 제시
   - 팔레트 카탈로그에서 2-3개 추천을 비교표로 제시
   - "이 팔레트로 진행할까요?" → 사용자 선택/승인
   - 사용자가 다른 팔레트를 선택하면 Brief의 `팔레트:` 값만 교체 (architect 재호출 불필요)

### Step 3: Design Brief 저장 (Gate 4 승인 후에만)

**Gate 4에서 사용자 최종 승인을 받은 후에만 파일을 저장한다.**

**1세트 (--sets 1)**:
- Write `.gido/prototypes/{{name}}/YYYY-MM-DD-BRIEF.md`

**2~3세트 (--sets 2 or 3)**:
- Write `.gido/prototypes/{{name}}/YYYY-MM-DD-BRIEF-A.md`
- Write `.gido/prototypes/{{name}}/YYYY-MM-DD-BRIEF-B.md`
- Write `.gido/prototypes/{{name}}/YYYY-MM-DD-BRIEF-C.md` (3세트 시)

- `YYYY-MM-DD`는 브레인스토밍 실행일. 재실행 시 날짜가 달라져 이전 Brief 보존됨
- {{name}}은 concept에서 kebab-case 자동 생성

**BRIEF 파일 규칙:**
- 인코딩: 반드시 UTF-8
- 팔레트 명시: `팔레트: {{한글명}} ({{palette-id}})` 형태로 반드시 포함
- **승인 마커**: 파일 최상단에 `<!-- APPROVED: YYYY-MM-DDTHH:MM:SS -->` 삽입 (Gate 4 통과 증거)

<HARD-GATE>
이 파일의 모든 절차를 완료하고 Gate 4 승인을 받기 전까지, 어떤 구현도 수행하지 않는다.
</HARD-GATE>

---

## 최종 출력

**1세트:**
```markdown
---

## Design Brief 저장 완료

> **에센스**: {{서비스 에센스 1줄}}

| 항목 | 내용 |
|------|------|
| 경로 | `.gido/prototypes/{{name}}/YYYY-MM-DD-BRIEF.md` |
| 트랙 | {{주 트랙}} |
| 팔레트 | {{한글명}} ({{palette-id}}) |
| 레시피 | {{recipe}} |
| 화면 수 | {{n}}개 |
| 도메인 | {{산업군}} / {{기관 유형}} |

다음 단계: `/gido:fde:generate --name {{name}}`
```

**2~3세트:**
```markdown
---

## Design Brief 저장 완료 ({{sets}}세트)

> **에센스**: {{서비스 에센스 1줄}}

| Variant | 경로 | 트랙 | 팔레트 | 레이아웃 | 톤 |
|---------|------|------|--------|---------|-----|
| A | `YYYY-MM-DD-BRIEF-A.md` | {{트랙A}} | {{팔레트A}} | {{레이아웃A}} | {{톤A}} |
| B | `YYYY-MM-DD-BRIEF-B.md` | {{트랙B}} | {{팔레트B}} | {{레이아웃B}} | {{톤B}} |
| C | `YYYY-MM-DD-BRIEF-C.md` | {{트랙C}} | {{팔레트C}} | {{레이아웃C}} | {{톤C}} |

다음 단계: `/gido:fde:generate --name {{name}}`
```
