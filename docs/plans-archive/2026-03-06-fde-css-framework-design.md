# FDE CSS Framework Design

> Date: 2026-03-06
> Status: Approved (Rev.5 - cascade wording fix, z-index decision log, rev history update)
> Author: User + Claude Opus 4.6

## 1. Overview

FDE(Frontend Design Engine) 프로토타입 생성 시 매번 반복 작성하던 CSS(reset, tokens, typography, utilities, components)를 공용 프레임워크로 사전 구축한다.

### Goals

- 에이전트 CSS 작성량 ~800줄 -> ~200줄 (layout.css + pages.css만)
- 라이트/다크 모드 기본 제공 (수동 토글)
- 풍부한 컴포넌트로 고객 시연 품질 극대화
- 프로토타입 간 일관된 디자인 시스템
- 벤더 라이브러리(Tabulator, Flatpickr 등)도 테마에 연동

### Non-Goals

- 기존 4개 프로토타입(subscription, klic-chat, busan-edu, lims) 마이그레이션 하지 않음
- Tailwind CSS 전체 재구현이 아닌 Tailwind-lite 수준

---

## 2. Architecture: Modular 방식

역할별 파일 분리. 에이전트는 고정 link 블록을 복붙하고, 프로토타입 고유 CSS만 작성.

### 2.1 CSS Cascade Layers (CRITICAL)

**프레임워크 CSS는 `@layer`로 cascade 우선순위를 명시적으로 제어한다.**
이를 통해 specificity 전쟁, 다크모드 오버라이드 실패를 근본적으로 방지한다.

```css
/* reset.css 최상단에 layer 순서 선언 */
@layer reset, tokens, typography, utilities, components, animations, theme, custom;
```

각 파일은 해당 layer 안에서 작성:
- `reset.css`: `@layer reset { ... }`
- `tokens.css`: `@layer tokens { ... }`
- `typography.css`: `@layer typography { ... }`
- `utilities.css`: `@layer utilities { ... }`
- `components.css`: `@layer components { ... }`
- `animations.css`: `@layer animations { ... }`
- `themes/*.css`: `@layer theme { ... }`
- 에이전트의 `layout.css`, `pages.css`: `@layer custom { ... }`

**vendor-overrides.css는 의도적으로 @layer 밖에 둔다 (unlayered).**
CSS 사양상 unlayered CSS는 모든 @layer보다 높은 우선순위를 가진다.
vendor CSS(Tabulator, Flatpickr 등)도 unlayered이므로, vendor-overrides.css를 @layer 안에 넣으면
vendor CSS를 덮을 수 없다. 따라서 vendor-overrides.css는 unlayered로 두고,
HTML 로드 순서(vendor CSS 뒤)로 우선순위를 확보한다.

**효과:**
- `custom` layer가 모든 @layer 중 최우선 → 에이전트의 pages.css가 components.css를 안전하게 오버라이드 (단, unlayered CSS인 vendor-overrides.css는 모든 @layer보다 상위)
- `theme` layer가 `components` 위 → 다크모드 변수가 복합 선택자에도 승리
- `vendor-overrides`가 unlayered + source order → 벤더 원본을 확실히 덮음
- `!important` 사용 불필요

**브라우저 호환성:** Can I Use 96%+ (2023~ 모든 주요 브라우저 지원)

**주의: unlayered vs layered 우선순위 규칙**
CSS 사양에서 unlayered 스타일은 모든 `@layer` 스타일보다 우선순위가 높다.
따라서 vendor CSS(unlayered)를 덮으려면 vendor-overrides.css도 반드시 unlayered여야 한다.
에이전트의 layout.css/pages.css는 `@layer custom` 안에 있으므로 vendor-overrides보다 낮지만,
에이전트는 vendor 라이브러리 스타일을 직접 오버라이드할 필요가 없으므로 문제없다.

**탈출구:** 만약 에이전트가 vendor 컴포넌트의 레이아웃 속성(row 높이, 셀 패딩 등)을 프로토타입별로 조정해야 하면,
layout.css의 `@layer custom` 안에서 `:root { --tabulator-row-height: 48px; }` 등으로 CSS 변수를 재정의하는 방식으로 우회한다. CSS 변수도 cascade 영향을 받으므로 `@layer custom`의 `:root` 정의는 `@layer theme`의 `:root` 정의보다 우선한다 (custom이 theme보다 나중에 선언된 layer이므로 cascade 우선순위가 높다). 단, unlayered CSS(vendor-overrides.css)에서 같은 변수를 `:root`로 재정의하면 모든 @layer보다 우선하므로, vendor-overrides.css에서는 변수를 정의하지 않고 `var()`로 참조만 해야 한다.
색상은 이미 테마 변수로 제어되므로 추가 오버라이드 불필요. 정말 불가피한 경우에만 pages.css에서 해당 선택자에 `!important` 사용을 허용한다.

**CSS에서 _vendor 직접 참조 금지:** layout.css, pages.css에서 `url()` 또는 `@import`로 `_vendor/` 파일을 직접 참조하지 않는다. _vendor 참조는 HTML `<link>`로만 한다 (CSS 파일은 `css/` 하위에 있으므로 상대경로 깊이가 달라 오류 유발).

### 2.2 File Structure

```
.gido/prototypes/_vendor/fde/
  reset.css              # @layer 순서 선언 + 브라우저 초기화 (~60줄)
  tokens.css             # 공통 토큰: spacing, radius, shadow, z-index, transition (~100줄)
  typography.css         # 폰트 스케일, heading, 텍스트 유틸리티 (~80줄)
  utilities.css          # Tailwind-lite 유틸리티 (~400줄)
  components.css         # Full 컴포넌트 세트 (~1800줄)
  animations.css         # 진입/반복/퇴장/호버 애니메이션 (~150줄)
  vendor-overrides.css   # Tabulator/Flatpickr/SweetAlert2/Tom Select/Notyf/ApexCharts/Driver.js (~300줄, unlayered)
  themes/
    sky-blue.css           # 차분한 하늘
    fresh-green.css        # 산뜻한 초록
    warm-sunset.css        # 따뜻한 노을
    cool-indigo.css        # 시원한 인디고
    vivid-purple.css       # 선명한 보라
    mono-slate.css         # 깔끔한 모노톤
    clean-mint.css         # 깨끗한 민트
    deep-navy.css          # 진중한 네이비
    solid-green.css        # 견고한 딥그린
  dark-mode.js           # 토글 버튼 삽입 + localStorage (~30줄)
```

총 예상: ~3200줄 CSS + ~30줄 JS + ~10줄 인라인 스크립트

### 2.3 Theme File Internal Structure

각 테마 파일은 라이트/다크 모드를 모두 포함 (~35개 변수 x 2):

```css
@layer theme {
  /* :root = 라이트 모드 */
  :root {
    /* Primary */
    --color-primary: #...;
    --color-primary-hover: #...;
    --color-primary-light: #...;
    --color-primary-dark: #...;
    --color-secondary: #...;
    --color-accent: #...;

    /* Surface */
    --color-surface: #...;
    --color-surface-elevated: #...;
    --color-surface-sunken: #...;
    --color-background: #...;

    /* Text */
    --color-text: #...;
    --color-text-secondary: #...;
    --color-text-muted: #...;
    --color-text-inverse: #...;

    /* Border */
    --color-border: #...;
    --color-border-strong: #...;
    --color-divider: #...;

    /* Status */
    --color-success: #...;
    --color-warning: #...;
    --color-error: #...;
    --color-info: #...;
    --color-success-bg: #...;
    --color-warning-bg: #...;
    --color-error-bg: #...;
    --color-info-bg: #...;

    /* Interactive (Rev.2 추가) */
    --color-link: #...;
    --color-link-hover: #...;
    --color-focus-ring: #...;
    --color-placeholder: #...;
    --color-disabled: #...;
    --color-disabled-bg: #...;

    /* Overlay & Misc (Rev.2 추가) */
    --color-overlay: rgba(0, 0, 0, 0.5);
    --color-skeleton: #...;
    --color-tooltip-bg: #...;
    --color-tooltip-text: #...;
  }

  /* [data-theme="dark"] = 다크 모드 */
  [data-theme="dark"] {
    /* 동일 35개 변수명, 다크 값 */
  }
}
```

**Rev.2 변경: 25개 -> 35개 변수.** link, focus-ring, disabled, placeholder, overlay, skeleton, tooltip 추가. 에이전트의 하드코딩 유도를 방지.

### 2.4 Palette-Track Independence

컬러 팔레트와 트랙(레이아웃 패턴)은 완전 독립:

| 결정 주체 | 역할 |
|-----------|------|
| 팔레트 (테마 CSS) | 색상, 라이트/다크 값 |
| 트랙 (에이전트 layout.css) | 레이아웃 구조, 내비게이션, 인터랙션 패턴 |

자유 조합 가능:
- "견고한 딥그린 + Efficiency Engine" = solid-green + 사이드바 데이터 밀집 레이아웃
- "진중한 네이비 + Public Standard" = deep-navy + 접근성 우선 큰 터치 타깃

---

## 3. Palette Catalog (9종)

| ID | 한글명 | 톤 | 어울리는 분위기 |
|----|--------|-----|----------------|
| sky-blue | 차분한 하늘 | 블루 | 신뢰, 공공, 교육 |
| fresh-green | 산뜻한 초록 | 틸/그린 | 건강, 환경, 친환경 |
| warm-sunset | 따뜻한 노을 | 오렌지/앰버 | 복지, 커뮤니티, 돌봄 |
| cool-indigo | 시원한 인디고 | 인디고/슬레이트 | SaaS, IT, 전문적 |
| vivid-purple | 선명한 보라 | 퍼플/마젠타 | 크리에이티브, 마케팅 |
| mono-slate | 깔끔한 모노톤 | 그레이/블랙 | 미니멀, 컨설팅, 법률 |
| clean-mint | 깨끗한 민트 | 화이트/민트 | 의료, 연구, 청결 |
| deep-navy | 진중한 네이비 | 다크네이비/시안 | 관제, 모니터링, 집중 |
| solid-green | 견고한 딥그린 | 딥그린/골드 | 금융, 보안, 안정 |

---

## 4. Component List (~120 classes)

### Buttons
btn, btn--primary, btn--secondary, btn--danger, btn--success, btn--ghost,
btn--sm, btn--lg, btn--block, btn--icon, btn-group

### Cards
card, card__header, card__body, card__footer,
card--bordered, card--flat, card--interactive,
stat-card, stat-card__value, stat-card__label, stat-card__trend, stat-card__icon

### Badges & Chips
badge, badge--success/warning/error/info, badge--dot, badge--outline,
chip, chip__remove

### Forms
form-group, form-label, form-input, form-select, form-textarea,
form-checkbox, form-radio, form-switch, form-error, form-hint,
form-input--sm/--lg, input-group, input-group__prepend/__append, search-box

### Tables
table, table--striped, table--hover, table--bordered, table--compact,
table__sort, table__checkbox, table__actions, table__empty

### Navigation
sidebar, sidebar--collapsed, sidebar__logo, sidebar__nav, sidebar__item,
sidebar__item--active, sidebar__item--has-sub, sidebar__sub, sidebar__footer,
topbar, topbar__title, topbar__actions,
breadcrumb, tab, tab__item, tab__item--active, tab--pills,
bottom-nav, bottom-nav__item

### Overlays & Feedback
modal, modal__backdrop, modal__content, modal__header/__body/__footer,
modal--sm/--lg/--fullscreen,
dropdown, dropdown__menu, dropdown__item, dropdown__divider,
alert, alert--success/warning/error/info, alert__dismiss, toast

### Data Display
timeline, timeline__item, timeline__dot, timeline__content,
progress, progress__bar, progress--sm,
stepper, stepper__step, stepper__step--active/--completed,
avatar, avatar--sm/--lg/--xl, avatar-group,
status-dot, empty-state,
skeleton, skeleton--text/--circle/--card

### Layout Helpers
page, page__header, page__content,
kanban, kanban__column, kanban__card,
split-panel, list-item, list-item__leading/__content/__trailing,
divider, toolbar, theme-toggle

---

## 5. Utilities (Tailwind-lite, ~400 lines)

### Categories
- Display & Position: hidden, block, flex, grid, relative, absolute, fixed, sticky, z-*
- Flexbox & Grid: items-*, justify-*, self-*, gap-*, col-span-*, grid-cols-*
- Spacing: p-0~12, px/py/pt/pr/pb/pl, m-0~12, mx-auto, mx/my/mt/mr/mb/ml
- Width & Height: w-full/auto/screen, h-full/auto/screen, min-h-screen, max-w-sm/md/lg/xl
- Typography: text-xs~3xl, font-normal/medium/semibold/bold, text-left/center/right, truncate, line-clamp-*
- Color (semantic): text-primary/secondary/muted/success/warning/error/info, bg-surface/elevated/sunken/primary/*
- Border & Radius: border, border-t/b/l/r, rounded-none/sm/md/lg/xl/full
- Shadow: shadow-none/sm/md/lg/xl
- Transition: transition, transition-fast/slow, transition-colors/transform/shadow
- Cursor & Interaction: cursor-pointer/default/not-allowed, select-none, opacity-*
- Hover: hover\:shadow-lg, hover\:bg-elevated
- Responsive: md\: (768px+), lg\: (1024px+)
- Accessibility: sr-only, focus-ring, not-sr-only

---

## 6. Animations (~150 lines)

**`@keyframes` 선언은 `@layer` 밖에 위치시켜 global scope를 확보한다.** `.animate-*` 클래스만 `@layer animations` 안에 포함.

### Entry
fadeIn, fadeInUp, fadeInDown, fadeInLeft, fadeInRight, slideUp, slideDown, scaleIn, zoomIn

### Looping
pulse, spin, bounce, shimmer, ping, blink

### Exit
fadeOut, slideOutDown, scaleOut

### Stagger
.stagger > *:nth-child(n) with incremental delay (0.06s steps, up to 10)

### Hover Effects
hover-lift, hover-glow, hover-scale

### ~~Transition Presets~~ (→ utilities.css로 이동)
transition-colors, transition-transform, transition-shadow, transition-all은 **Section 5 (Utilities)**에서 정의한다. animations.css에는 포함하지 않는다.

---

## 7. Vendor Overrides (~300 lines)

CSS 변수(var(--color-*))로 벤더 라이브러리 테마를 통합. 다크모드 전환 시 자동 적용.

**원칙: 모든 커스텀 가능 속성은 `var()`로 작성한다.**
vendor-overrides.css는 unlayered이므로 `@layer custom`(pages.css)보다 항상 우선한다.
에이전트가 프로토타입별로 vendor 속성을 조정할 수 있도록, 레이아웃/간격/크기 속성도 CSS 변수를 사용한다:
```css
/* GOOD: 에이전트가 layout.css에서 --tabulator-row-height를 재정의 가능 */
.tabulator-row { height: var(--tabulator-row-height, 36px); }

/* BAD: 에이전트가 이 값을 프로토타입별로 변경할 방법이 없음 */
.tabulator-row { height: 36px; }
```
하드코딩이 불가피한 속성(border-radius 등 시각적 일관성 필수)만 예외.
vendor가 인라인 스타일을 주입하는 경우(예: ApexCharts tooltip)에 한해 `!important` 사용을 예외적으로 허용하되, 반드시 인라인 주석으로 사유를 명시한다.

### Covered Libraries
- Tabulator: header, row, selected, hover, footer, pagination
- Flatpickr: calendar, selected day, hover, months, navigation
- SweetAlert2: popup, confirm/cancel buttons, backdrop
- Tom Select: control, dropdown, active item, input focus
- Notyf: toast border-radius, font
- ApexCharts: tooltip, font-family, legend, gridline
- Driver.js: popover background/color

### Vendor Version Pinning

vendor-overrides.css 상단에 대상 버전을 주석으로 명시:
```css
/* Vendor Override Targets:
   Tabulator 6.x, Flatpickr 4.x, SweetAlert2 11.x,
   Tom Select 2.x, Notyf 3.x, ApexCharts 4.x, Driver.js 1.3.x
   벤더 메이저 업데이트 시 이 파일의 선택자 검증 필요 */
```

### Limitation: 인라인 스타일

ApexCharts SVG fill, Tabulator formatter 등 JS에서 인라인 스타일로 주입하는 색상은 CSS 오버라이드 불가. 이 경우 에이전트가 JS에서 `var(--color-*)` 값을 읽어 라이브러리 옵션에 전달해야 한다:
```javascript
// 예: ApexCharts 색상을 CSS 변수에서 읽기
var style = getComputedStyle(document.documentElement);
var primaryColor = style.getPropertyValue('--color-primary').trim();
```

---

## 8. Dark Mode

### Strategy
- 수동 토글만 (prefers-color-scheme 사용 안 함)
- **FOUC 방지**: `<head>` 내 인라인 blocking script로 `data-theme` 즉시 적용
- dark-mode.js는 토글 버튼 삽입만 담당 (body 끝에서 로드)
- localStorage에 'fde-theme' 키로 사용자 선택 저장 (의도적으로 모든 프로토타입 간 공유 — 동일 origin에서 다크모드 선호가 전파됨)
- 라이트 모드 전환 시 `removeAttribute('data-theme')` + `removeItem` 사용 (속성 잔류 방지)
- 테마 파일 내 `@layer theme` 블록의 `[data-theme="dark"]`에서 모든 컬러 변수 재정의
- vendor-overrides.css도 var() 참조이므로 자동 전환

### FOUC Prevention (Rev.2 추가)

```html
<head>
  <!-- ... CSS links ... -->

  <!-- FOUC 방지: blocking script로 즉시 테마 적용 -->
  <script>
    (function(){var t=localStorage.getItem('fde-theme');if(t==='dark')document.documentElement.setAttribute('data-theme','dark')})();
  </script>
</head>
```

이 스크립트는 CSS 파싱 직후, DOM 렌더링 전에 실행되어 라이트→다크 번쩍임을 방지.
dark-mode.js(body 끝)는 토글 버튼 삽입과 클릭 핸들러만 담당.

---

## 9. Integration: Skill & Agent Changes

### 9.1 fde-designer.md Changes

**Add section: "FDE CSS Framework Rules"**
- 모든 프로토타입은 _vendor/fde/ 프레임워크 사용 필수
- 에이전트가 reset, tokens, typography, utilities, components 직접 작성 금지
- HTML head 고정 link 블록 (복붙 템플릿) 제공
- 프로토타입 고유 CSS는 layout.css, pages.css만 작성
- layout.css와 pages.css는 `@layer custom { ... }` 안에 작성
- dark-mode.js를 body 닫기 전에 포함

**Change: Output structure**
- Before: css/ (reset, tokens, layout, components, pages, responsive) = 6 files
- After: css/ (layout, pages) = 2 files

**Remove (Rev.2 구체화):**
> 아래 줄번호는 참고용이며 실제 편집 시에는 사용하지 않는다. 구현 계획(impl.md) Task 12는 content-pattern 기반으로 편집한다.

- ~152줄: CSS 목록 테이블에서 `basic.css`, `main.css`, `sub.css` 행 삭제
- ~166줄: "HTML에서 _vendor 참조 방법" 섹션의 두 가지 경로 규칙 삭제 → 프레임워크 link 블록으로 대체
- ~214줄: `{{vendor}}` 치환 규칙에서 `../_vendor` 경로 삭제 → `../../_vendor`만 유지
- ~256줄: 1세트 출력 구조에서 루트 직접 생성 제거 → variant-a/로 변경
- ~278줄: "단일 Variant 출력 구조"에서 `(variant 디렉토리 또는 루트)/` → `variant-a/`로 변경
- ~284줄: css/ 하위 6개 파일 목록 → layout.css, pages.css 2개로 변경
- ~310줄: "코드 원칙 > CSS" 섹션 전체 교체

### 9.2 fde:generate Skill Changes

**Step 1: 세트 수 결정 로직 (Rev.2 수정)**
- --name 없으면 물어본다
- **BRIEF 파일 자동 감지**: BRIEF-A.md/BRIEF-B.md/BRIEF-C.md 존재 여부로 세트 수 자동 판단
- BRIEF 파일이 없으면 세트 수를 대화형으로 물어본다
- 1세트도 항상 variant-a/에 생성
- 경로는 항상 ../../_vendor/로 통일

```
BRIEF 파일 감지 로직:
1. BRIEF-A.md 있으면 → Multi-Set (B, C 존재 여부로 2/3세트 판단)
2. BRIEF.md만 있으면 → 1세트
3. 둘 다 없으면 → 대화형으로 세트 수 질문
```

| Sets | BRIEF Files | Output Path |
|------|------------|-------------|
| 1 | BRIEF.md | .gido/prototypes/{name}/variant-a/ |
| 2 | BRIEF-A.md, BRIEF-B.md | variant-a/, variant-b/ |
| 3 | BRIEF-A/B/C.md | variant-a/, variant-b/, variant-c/ |

**Step 2: Agent prompt additions**
- FDE 프레임워크 사용 규칙 포함
- @layer custom 규칙 포함
- 생성 순서: layout.css -> pages.css -> JS files -> index.html

**Remove (Rev.2 구체화):**
- 60~66줄: 기존 출력 경로 테이블에서 루트 직접 생성 행 삭제
- 95~102줄: 기존 생성 순서(reset.css, tokens.css 포함) 삭제 → 프레임워크 기반 순서로 교체
- --variant, --all 옵션: 제거하고 대화형 세트 수 질문으로 통일

### 9.3 fde:brainstorm Skill Changes

**fde-architect prompt additions:**
- 팔레트 카탈로그 (9종, 한글명 + 설명) 제공
- BRIEF에 "팔레트: 한글명 (palette-id)" 항목 포함 필수
- Multi-Set 시 각 세트는 서로 다른 팔레트 사용

### 9.4 fde-architect.md Changes (Rev.2 추가)

**변경 필요:**
- 출력 형식에 "팔레트: {{한글명}} ({{palette-id}})" 항목 추가
- 디자인 토큰 섹션에서 개별 색상 값(color-primary 등) 직접 지정 제거 → 팔레트 ID 참조로 대체
- "트랙과 무관하게 팔레트 자유 선택" 원칙 명시

### 9.5 BRIEF File Rules

- UTF-8 인코딩 (BOM 없이)
- 팔레트 기록 형식:
  ```
  ## 디자인
  - 트랙: Efficiency Engine
  - 팔레트: 견고한 딥그린 (solid-green)
  - 선정 사유: 금융 SaaS라 안정감 있는 그린 톤이 적합
  ```

---

## 10. HTML Template (Agent Copy-Paste Block)

```html
<!DOCTYPE html>
<html lang="ko">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{{page}} - {{project}}</title>

  <!-- Fonts (offline) -->
  <link rel="stylesheet" href="../../_vendor/fonts/Pretendard/fonts.css">
  <link rel="stylesheet" href="../../_vendor/fonts/RemixIcon/remixicon.css">

  <!-- FDE Framework (immutable, @layer ordered) -->
  <link rel="stylesheet" href="../../_vendor/fde/reset.css">
  <link rel="stylesheet" href="../../_vendor/fde/tokens.css">
  <link rel="stylesheet" href="../../_vendor/fde/typography.css">
  <link rel="stylesheet" href="../../_vendor/fde/utilities.css">
  <link rel="stylesheet" href="../../_vendor/fde/components.css">
  <link rel="stylesheet" href="../../_vendor/fde/animations.css">

  <!-- Vendor CSS (as needed) - MUST come before vendor-overrides -->
  <!-- <link rel="stylesheet" href="../../_vendor/css/tabulator-modern.min.css"> -->
  <!-- <link rel="stylesheet" href="../../_vendor/css/flatpickr.min.css"> -->

  <!-- Vendor Overrides (AFTER vendor CSS) -->
  <link rel="stylesheet" href="../../_vendor/fde/vendor-overrides.css">

  <!-- Theme (1 from catalog) -->
  <link rel="stylesheet" href="../../_vendor/fde/themes/{{palette-id}}.css">

  <!-- Prototype-specific CSS (@layer custom) -->
  <link rel="stylesheet" href="./css/layout.css">
  <link rel="stylesheet" href="./css/pages.css">

  <!-- FOUC Prevention: blocking script -->
  <script>
    (function(){var t=localStorage.getItem('fde-theme');if(t==='dark')document.documentElement.setAttribute('data-theme','dark')})();
  </script>
</head>
<body>
  <!-- content -->

  <!-- Vendor JS (as needed) -->
  <script src="../../_vendor/js/jquery.min.js"></script>

  <!-- Prototype JS -->
  <script src="./js/data.js"></script>
  <script src="./js/components.js"></script>
  <script src="./js/interactions.js"></script>
  <script src="./js/app.js"></script>

  <!-- Dark Mode Toggle Button -->
  <script src="../../_vendor/fde/dark-mode.js"></script>
</body>
</html>
```

**Rev.2 변경점:**
1. 벤더 CSS → vendor-overrides.css 순서로 수정 (C3 fix)
2. `<head>` 내 FOUC 방지 인라인 스크립트 추가 (C2 fix)
3. dark-mode.js는 토글 버튼만 담당으로 역할 분리

---

## 11. Naming Convention

BEM-lite: `.component`, `.component--variant`, `.component__element`

```css
.btn                  /* base */
.btn--primary         /* variant */
.btn--sm, .btn--lg    /* size */
.btn__icon            /* child element */
```

**BEM 필수 규칙:** variant 클래스는 반드시 base 클래스와 함께 사용한다:
```html
<!-- GOOD -->
<button class="btn btn--primary">Submit</button>

<!-- BAD: base 없이 variant만 사용하면 reset.css의 border:none이 적용됨 -->
<button class="btn--primary">Submit</button>
```

**충돌 방지 (Rev.2 추가):**
- FDE 컴포넌트와 벤더 클래스명이 겹치는 경우 (예: `.dropdown` vs Tom Select `.dropdown`), vendor-overrides.css에서 벤더 선택자를 `.ts-wrapper .dropdown`처럼 더 구체적으로 지정하여 분리한다.

---

## 12. Decisions Log

| # | Decision | Rationale |
|---|----------|-----------|
| D1 | Modular file structure (B) | Maintainable per-file, theme swap = 1 line |
| D2 | Full component set | Sales weapon - impress clients |
| D3 | 9 palette presets, track-independent | Free combination of color + layout |
| D4 | Manual dark mode toggle only | Demo control - toggle on demand |
| D5 | No migration of existing prototypes | Forward-only, existing ones stay as-is |
| D6 | Always variant-a/ structure | Path unification (../../_vendor/) |
| D7 | Generate auto-detects set count from BRIEF | Prevents brainstorm/generate conflict |
| D8 | Vendor overrides via CSS variables | Dark mode auto-applies to vendor libs |
| D9 | Korean palette names in BRIEF | UTF-8, readable for stakeholders |
| D10 | Palette separated from track | Free combination now possible |
| D11 | CSS @layer for cascade control (Rev.2) | Prevents specificity wars, !important escalation |
| D12 | FOUC prevention via head inline script (Rev.2) | No light-mode flash on dark-mode reload |
| D13 | Theme variables expanded to ~35 (Rev.2) | Prevents agent hardcoding for link, disabled, tooltip etc |
| D14 | Vendor CSS load order: vendor -> overrides (Rev.2) | Ensures overrides actually apply |
| D15 | vendor-overrides.css is unlayered (Rev.3) | Unlayered CSS > all @layer; vendor CSS is unlayered so overrides must be too |
| D16 | components.css Task 5/6 sentinel split (Rev.4) | Task 5 writes valid CSS with sentinel comment + closing `}`. Task 6 replaces sentinel block with Part 2 + sentinel + `}`. Prevents LLM auto-close risk |
| D17 | vendor-overrides must use var() for customizable props (Rev.4) | Enables agents to override vendor layout via :root variable redefinition in layout.css |
| D18 | @keyframes outside @layer (Rev.4) | Keyframes are global; inside @layer may limit scope. .animate-* classes stay in @layer animations |
| D19 | test.html palette switcher dropdown (Rev.4) | Enables verification of all 9 palettes without HTML editing |
| D20 | CSS에서 _vendor 직접 참조 금지 (Rev.4) | CSS 파일은 css/ 하위에 있어 상대경로 깊이 불일치. HTML link만 사용 |
| D21 | Transition presets in utilities only, not animations (Rev.4) | Prevents duplicate class definitions across @layer utilities and @layer animations |
| D22 | dark-mode.js fallback z-index hardcoded to 900 (Rev.5) | Intentionally above --z-toast (800) to keep toggle always accessible above notification layer |
