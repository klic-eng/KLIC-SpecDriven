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

BRIEF에 명시된 레이아웃 구조, 컬러 팔레트, 내비게이션 패턴을
tokens.css와 layout.css에 정확히 반영해야 합니다.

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
