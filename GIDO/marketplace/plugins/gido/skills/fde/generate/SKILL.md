---
name: gido:fde:generate
description: FDE 프로토타입 생성 - Design Brief를 기반으로 HTML/CSS/JS 목업 UI 생성
category: fde
arguments:
  - name: brief
    description: "Design Brief 내용 또는 '이전 brainstorm 결과 사용'"
    required: false
    type: string
options:
  - name: --name
    description: "프로토타입 이름 (kebab-case, 예: hospital-reservation)"
    required: false
    type: string
  - name: --variant
    description: "특정 Variant만 생성 (A, B, C). Multi-Set brainstorm 후 사용"
    required: false
    type: string
  - name: --all
    description: "모든 Variant를 순차 생성 (Multi-Set brainstorm 후 사용)"
    required: false
    type: boolean
  - name: --offline
    description: "폰트를 로컬 번들 (기본: CDN)"
    required: false
    type: boolean
examples:
  - command: /gido:fde:generate --name hospital-reservation
    description: 1세트 생성 (BRIEF.md 사용)
  - command: /gido:fde:generate --name hospital-reservation --variant A
    description: Variant A만 생성 (BRIEF-A.md 사용)
  - command: /gido:fde:generate --name hospital-reservation --all
    description: 모든 Variant 순차 생성
related:
  - gido:fde:brainstorm
  - gido:fde:serve
  - gido:fde:export
workflows:
  - name: "FDE Creation Workflow"
    steps:
      - gido:fde:brainstorm
      - gido:fde:generate
      - gido:fde:serve
      - gido:fde:export
---

# /gido:fde:generate - FDE 프로토타입 생성

Design Brief를 기반으로 `.gido/prototypes/<name>/`에 HTML/CSS/JS 프로토타입을 생성합니다.

---

## 실행 절차 (반드시 이 순서를 따른다)

### Step 1: 입력 확인 + 생성 대상 결정

1. `--name`이 지정되었는지 확인
2. 생성 대상 결정:

| 옵션 | BRIEF 파일 패턴 | 출력 경로 |
|------|---------------|----------|
| (없음) | `*-BRIEF.md` (최신 날짜) | `.gido/prototypes/{{name}}/` |
| `--variant A` | `*-BRIEF-A.md` (최신 날짜) | `.gido/prototypes/{{name}}/variant-a/` |
| `--variant B` | `*-BRIEF-B.md` (최신 날짜) | `.gido/prototypes/{{name}}/variant-b/` |
| `--variant C` | `*-BRIEF-C.md` (최신 날짜) | `.gido/prototypes/{{name}}/variant-c/` |
| `--all` | `*-BRIEF-A.md`, `*-BRIEF-B.md`, (`*-BRIEF-C.md`) | 각 variant 디렉토리 |

**BRIEF 파일 탐색 규칙:**
- 파일명 형식: `YYYY-MM-DD-BRIEF.md` 또는 `YYYY-MM-DD-BRIEF-{A|B|C}.md`
- 같은 name 디렉토리에 여러 날짜의 BRIEF가 있으면 **가장 최신 날짜** 파일을 사용
- 하위 호환: 날짜 없는 `BRIEF.md`도 인식 (레거시 지원)

```bash
# BRIEF 파일 탐색 (최신 날짜 우선, 레거시 호환)
PROTO_DIR=".gido/prototypes/{{name}}"

# 1세트 (기본)
BRIEF=$(ls -1 "$PROTO_DIR"/????-??-??-BRIEF.md 2>/dev/null | sort -r | head -1)
[ -z "$BRIEF" ] && BRIEF="$PROTO_DIR/BRIEF.md"  # 레거시 폴백

# Variant A
BRIEF_A=$(ls -1 "$PROTO_DIR"/????-??-??-BRIEF-A.md 2>/dev/null | sort -r | head -1)
[ -z "$BRIEF_A" ] && BRIEF_A="$PROTO_DIR/BRIEF-A.md"  # 레거시 폴백

# Variant B
BRIEF_B=$(ls -1 "$PROTO_DIR"/????-??-??-BRIEF-B.md 2>/dev/null | sort -r | head -1)
[ -z "$BRIEF_B" ] && BRIEF_B="$PROTO_DIR/BRIEF-B.md"  # 레거시 폴백

# Variant C
BRIEF_C=$(ls -1 "$PROTO_DIR"/????-??-??-BRIEF-C.md 2>/dev/null | sort -r | head -1)
[ -z "$BRIEF_C" ] && BRIEF_C="$PROTO_DIR/BRIEF-C.md"  # 레거시 폴백
```

3. **승인 마커 검증**: BRIEF 파일의 첫 줄에 `<!-- APPROVED: ... -->` 마커가 있는지 확인한다.
   - 마커가 있으면 → 정상 진행
   - 마커가 없으면 → 사용자에게 경고: "이 BRIEF는 brainstorm 승인 과정을 거치지 않았습니다. 그래도 진행하시겠습니까?"
   - 사용자가 거부하면 → `/gido:fde:brainstorm`을 먼저 실행하라고 안내하고 중단

4. **비표준 팔레트 조합 검증**: BRIEF 파일에 `⚠️ 비표준 팔레트 조합` 주석이 있는지 확인한다.
   - 주석이 있으면 → 사용자에게 경고: "이 BRIEF는 비호환 팔레트-레이아웃 조합을 포함합니다. 가독성 문제가 발생할 수 있습니다. 그래도 진행하시겠습니까?"
   - 사용자가 승인하면 → 정상 진행
   - 사용자가 거부하면 → `/gido:fde:brainstorm`으로 팔레트를 변경하라고 안내하고 중단

5. 해당 BRIEF 파일이 없으면:
   - brief 인자가 있으면 인라인 설명 사용. 이때 반드시 경고를 표시한다:
     "경고: 인라인 brief는 brainstorm Gate 프로세스를 우회합니다. HARD-GATE 준수 책임은 사용자에게 있습니다. 그래도 진행하시겠습니까?"
   - 사용자가 거부하면 → `/gido:fde:brainstorm`을 먼저 실행하라고 안내하고 중단
   - 사용자가 승인하면 → 인라인 brief로 진행 (승인 없는 긴급/레거시 경로)
   - 없으면 `/gido:fde:brainstorm`을 먼저 실행하라고 안내하고 중단

### Step 1.5: _vendor/ 셋업 (필수)

_vendor/fde/ 프레임워크와 벤더 라이브러리를 셋업한다 (이미 있으면 스킵):

```bash
FDE_TEMPLATE="$HOME/.claude/plugins/cache/gido-marketplace/gido/0.3.0/templates/fde"

if [ ! -d ".gido/prototypes/_vendor/js" ]; then
  mkdir -p .gido/prototypes/_vendor/{js,css,fonts}
  cp "$FDE_TEMPLATE"/js/*.js .gido/prototypes/_vendor/js/
  cp "$FDE_TEMPLATE"/css/*.css .gido/prototypes/_vendor/css/
  cp -r "$FDE_TEMPLATE"/assets/fonts/* .gido/prototypes/_vendor/fonts/
fi

if [ ! -d ".gido/prototypes/_vendor/fde" ]; then
  mkdir -p .gido/prototypes/_vendor/fde/themes
  cp "$FDE_TEMPLATE"/fde/*.css .gido/prototypes/_vendor/fde/
  cp "$FDE_TEMPLATE"/fde/*.js .gido/prototypes/_vendor/fde/
  cp "$FDE_TEMPLATE"/fde/*.md .gido/prototypes/_vendor/fde/
  cp "$FDE_TEMPLATE"/fde/themes/*.css .gido/prototypes/_vendor/fde/themes/
fi
```

### Step 2: fde-designer 에이전트 호출

1. Read 도구로 `.claude/agents/gido/fde-designer.md` 파일을 읽는다
2. Read 도구로 해당 BRIEF 파일을 읽는다
3. Agent 도구를 호출한다. **variant당 1회 호출**한다:

```
[에이전트 지시문]
{fde-designer.md 파일 전체 내용}

[Design Brief]
{BRIEF 파일 내용}

[작업 요청]
출력 경로: {{위 표의 출력 경로}}
오프라인 모드: {{--offline | false}}

위 에이전트 지시문의 "출력 구조"와 "코드 원칙"에 따라
프로토타입 파일을 생성해주세요.

[디자인 번역 규칙]
- BRIEF의 우선순위는 `화면 목적/정보 위계 → 레이아웃 구조 → 내비게이션 패턴 → 디자인 토큰 → 장식 요소` 순서로 해석하세요
- 이 단계는 Brief에 결정된 위계를 코드 구조와 스타일 계층으로 번역하는 단계입니다
- 각 화면은 하나의 주 목적과 하나의 시선 중심점을 가져야 합니다. dashboard/monitoring처럼 다중 상태 신호가 필요한 경우에도 군집의 목적과 우선순위는 분명해야 하며, 모든 블록이 비슷한 무게로 경쟁하지 않게 하세요
- 랜딩/프레젠테이션 계열은 풀블리드 히어로, 강한 브랜드 시그널, 짧은 카피, 지배적인 visual anchor를 우선 구현하세요
- utility-app/dashboard 계열은 상태 가시성, 탐색 명확성, 작업 우선순위, 데이터 읽기 흐름을 우선 구현하세요
- 카드 사용은 기본값이 아닙니다. 인터랙션 컨테이너일 때만 카드화하고, dashboard/monitoring이 요구하는 밀도를 해치지 않는 범위에서만 사용하세요. 의미 없는 테두리/그림자/라운딩 남용을 피하세요
- 색상은 semantic role에 맞게 사용하세요. accent는 핵심 action과 상태 강조에만 집중시키고, 장식용 색 남발을 피하세요
- spacing rhythm과 typography hierarchy를 명확히 만드세요. headline, supporting copy, body, caption이 한눈에 구분되어야 합니다
- chart, KPI, table, stat block은 BRIEF의 시연 포인트를 강화할 때만 배치하세요. filler 위젯이나 장식용 데이터는 넣지 마세요
- 실제 제품/장소/업무 맥락이 느껴지는 visual anchor를 포함하세요. 추상 배경만 메인 아이디어로 사용하지 마세요
- 모바일과 데스크톱 모두에서 핵심 콘텐츠, CTA, 내비게이션이 겹치거나 밀리지 않도록 반응형 구조를 설계하세요
- 비주얼 중심 화면에는 2~3개의 의도적 motion을 포함할 수 있지만, 위계 강화 목적일 때만 사용하고 노이즈성 애니메이션은 피하세요

[모드별 기본 생성 전략]
- `brand-landing | product-story`: 첫 화면을 하나의 컴포지션으로 구성하세요. 브랜드/제품명을 가장 강한 신호로 두고, 풀블리드 히어로 또는 지배적인 visual plane을 우선 사용하세요. 첫 화면에는 브랜드, headline, 짧은 supporting copy, CTA 그룹, dominant image 정도만 두고, stat strip/배지/카드/메타데이터 행은 기본적으로 배제하세요
- `brand-landing | product-story`: 카피는 짧고 스캔 가능해야 하며, 섹션마다 하나의 역할만 부여하세요. 카드가 필요 없다면 카드화하지 말고, visual anchor와 motion은 존재감과 위계 강화를 위해서만 사용하세요
- `utility-app | dashboard`: 첫 화면은 hero 연출보다 업무 진입성과 상태 가시성을 우선하세요. 내비게이션, 현재 상태, 핵심 작업, 데이터 읽기 흐름이 즉시 파악되어야 합니다
- `utility-app | dashboard`: KPI/표/차트/패널은 실제 업무 흐름과 시연 포인트를 강화할 때만 사용하세요. 여러 신호가 병렬 배치될 수 있지만 군집 목적은 분명해야 하며, 마케팅 카피보다 유틸리티 카피를 우선하세요
- `utility-app | dashboard`: 카드는 인터랙션 또는 정보 군집을 위해서만 사용하세요. 밀도를 위해 병렬 배치가 필요하더라도 filler 위젯처럼 보이지 않게 목적과 우선순위를 명확히 하세요
- 모드가 불명확하면 C-level/대외 시연 중심은 `product-story`, 실무 작업 중심은 `utility-app`, 관제/모니터링/다중 상태 중심은 `dashboard`로 우선 해석하세요

BRIEF에 명시된 레이아웃 구조, 컬러 팔레트, 내비게이션 패턴, 정보 위계를
tokens.css, layout.css, components/pages/responsive 계층에 정확히 반영해야 합니다.

[3-Dial 설정]
아키텍트 설계 문서에 다이얼값이 있으면 해당 값을 따른다.
없으면 트랙 기본값을 사용한다:
- Public Standard: DV=3, MI=2, VD=4
- Efficiency Engine: DV=4, MI=3, VD=7
- High-Trust Domain: DV=5, MI=4, VD=6

[디자인 철학 — 영감 브랜드]
아키텍트 설계 문서에 "영감 브랜드: {{브랜드명}}"이 있으면,
fde-designer의 "Design Philosophy Application" 섹션에 있는 브랜드별 코드 번역 가이드를 따른다.
영감 브랜드가 없으면 기본 트랙 원칙만 따른다.
영감 브랜드의 철학을 반영하되 FDE 프레임워크(_vendor/fde/) 내에서 해석한다.

[Anti-Slop 규칙 — 항상 적용]
- 보라색-파란색 그라디언트 금지
- Inter / system-ui 폰트 금지 (Pretendard 또는 Noto Sans KR만 사용)
- 동일 크기 3컬럼 카드 그리드 과용 금지
- "Welcome to", "Discover", "Explore" 등 제네릭 카피 금지
- 모든 카드에 동일 border-radius + shadow 패턴 금지
- 제목 크기 계층: 같은 크기 제목이 화면에 2개 이상 나오지 않게

[퍼포먼스 가드레일]
- transform/opacity만으로 애니메이션 구성
- will-change: transform, opacity 필수 적용
- top/left/width/height 애니메이션 금지
- box-shadow 애니메이션 금지
- 스크롤 컨테이너 내 filter: blur() 과용 금지
- 모바일에서 MI 7+는 자동으로 4로 강등

생성 순서:
1. mkdir -p {{출력 경로}}/css {{출력 경로}}/js {{출력 경로}}/assets
2. css/reset.css -> css/tokens.css -> css/layout.css -> css/components.css -> css/pages.css -> css/responsive.css
3. js/data.js -> js/components.js -> js/interactions.js -> js/app.js
4. index.html (모든 화면을 섹션으로 포함하는 SPA)
5. assets/favicon.svg

모든 파일 생성 후 파일 목록을 보고해주세요.
```

**--all 모드**: 위 호출을 variant 수만큼 반복. 각 호출은 독립적이다 (CSS/JS 공유 안 함).

### Step 3: 완료 보고

**1세트:**
```
프로토타입 생성 완료!

경로: .gido/prototypes/{{name}}/
파일: {{생성된 파일 목록}}

열기:
  /gido:fde:serve {{name}}
  open .gido/prototypes/{{name}}/index.html
```

**Multi-Set (--variant 또는 --all):**
```
프로토타입 생성 완료! (Variant {{A|B|C|전체}})

Variant A: .gido/prototypes/{{name}}/variant-a/
  트랙: {{트랙}} | 레이아웃: {{요약}}

Variant B: .gido/prototypes/{{name}}/variant-b/
  트랙: {{트랙}} | 레이아웃: {{요약}}

열기:
  /gido:fde:serve {{name}} --variant A
  open .gido/prototypes/{{name}}/variant-a/index.html
```

---

## 수정 요청 처리

생성 후 사용자가 수정을 요청하면:
1. fde-designer 에이전트를 다시 호출하지 않는다
2. 직접 Read -> Edit 도구로 해당 파일을 수정한다
3. 수정 내용이 크면 (화면 추가, 레이아웃 변경 등) fde-designer를 재호출한다
