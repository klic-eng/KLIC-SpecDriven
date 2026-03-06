# FDE CSS Framework Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a shared CSS framework at `_vendor/fde/` that provides reset, tokens, typography, utilities, ~120 components, animations, vendor overrides, 9 color palettes (light+dark), and dark mode toggle for all FDE prototypes.

**Architecture:** Modular CSS files under `.gido/prototypes/_vendor/fde/`. Each theme file contains `:root` (light) + `[data-theme="dark"]` (dark) color variables. All components/utilities reference `var(--color-*)` only. Palettes are track-independent. **All framework files use CSS `@layer` except vendor-overrides.css (intentionally unlayered).**

**Tech Stack:** Pure CSS (no preprocessor), CSS `@layer`, vanilla JS for dark-mode toggle, BEM-lite naming

**Design Doc:** `docs/plans/2026-03-06-fde-css-framework-design.md` (Rev.4)

---

## Task 1: Create directory structure + reset.css

**Files:**
- Create: `.gido/prototypes/_vendor/fde/reset.css`
- Create: `.gido/prototypes/_vendor/fde/themes/` (directory)

**Step 1: Create directories**

```bash
mkdir -p .gido/prototypes/_vendor/fde/themes
```

**Step 2: Write reset.css (~60 lines)**

reset.css는 두 가지 역할을 한다:
1. **@layer 순서 선언** (모든 프레임워크 파일의 cascade 우선순위 결정)
2. 브라우저 초기화

**CRITICAL:** layer 순서에 `vendor-overrides`는 포함하지 않는다. vendor-overrides.css는 의도적으로 unlayered (CSS 사양상 unlayered > all @layer).

```css
/* FDE Framework - Reset
   Browser normalization + @layer order declaration.
   Do not modify per-prototype. */

/* CRITICAL: Layer order declaration - determines cascade priority.
   vendor-overrides.css is intentionally unlayered (unlayered CSS > all @layer). */
@layer reset, tokens, typography, utilities, components, animations, theme, custom;

@layer reset {
  *, *::before, *::after {
    box-sizing: border-box;
    margin: 0;
    padding: 0;
  }

  html {
    font-size: 16px;
    -webkit-text-size-adjust: 100%;
    -webkit-tap-highlight-color: transparent;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    scroll-behavior: smooth;
  }

  body {
    font-family: var(--font-family);
    font-size: var(--font-size-sm);
    font-weight: var(--font-weight-regular);
    line-height: 1.5;
    color: var(--color-text);
    background-color: var(--color-background);
    min-height: 100vh;
  }

  a { color: var(--color-link); text-decoration: none; }
  button { font-family: inherit; cursor: pointer; border: none; background: none; color: inherit; }
  input, select, textarea { font-family: inherit; font-size: inherit; line-height: inherit; color: inherit; outline: none; }
  table { border-collapse: collapse; width: 100%; }
  ul, ol { list-style: none; }
  img { max-width: 100%; height: auto; display: block; }
  fieldset { border: none; }
  ::selection { background-color: var(--color-primary); color: var(--color-text-inverse); }

  ::-webkit-scrollbar { width: 8px; height: 8px; }
  ::-webkit-scrollbar-track { background: var(--color-surface-sunken); }
  ::-webkit-scrollbar-thumb { background: var(--color-border-strong); border-radius: 4px; }
  ::-webkit-scrollbar-thumb:hover { background: var(--color-text-muted); }
}
```

**Step 3: Verify file exists**

```bash
head -5 .gido/prototypes/_vendor/fde/reset.css
```
Expected: `/* FDE Framework - Reset`

**Step 4: Commit**

```bash
git add .gido/prototypes/_vendor/fde/
git commit -m "feat(fde): add framework directory and reset.css with @layer declaration"
```

---

## Task 2: Create tokens.css (non-color design tokens)

**Files:**
- Create: `.gido/prototypes/_vendor/fde/tokens.css`

**Step 1: Write tokens.css (~100 lines)**

Contains spacing scale (4px grid: 0-12), border-radius, shadows, z-index, transitions, breakpoints, font scale, font weights. All non-color tokens. Color tokens live in theme files. **Wrapped in `@layer tokens`.**

```css
/* FDE Framework - Design Tokens
   Non-color tokens shared across all themes. */

@layer tokens {
  :root {
    /* Font Family */
    --font-family: 'Pretendard Variable', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;

    /* Font Size Scale */
    --font-size-xs: 0.75rem;    /* 12px */
    --font-size-sm: 0.875rem;   /* 14px */
    --font-size-base: 1rem;     /* 16px */
    --font-size-lg: 1.125rem;   /* 18px */
    --font-size-xl: 1.25rem;    /* 20px */
    --font-size-2xl: 1.5rem;    /* 24px */
    --font-size-3xl: 1.875rem;  /* 30px */

    /* Font Weight */
    --font-weight-regular: 400;
    --font-weight-medium: 500;
    --font-weight-semibold: 600;
    --font-weight-bold: 700;

    /* Spacing (4px grid) */
    --space-0: 0;
    --space-1: 0.25rem;   /* 4px */
    --space-2: 0.5rem;    /* 8px */
    --space-3: 0.75rem;   /* 12px */
    --space-4: 1rem;      /* 16px */
    --space-5: 1.25rem;   /* 20px */
    --space-6: 1.5rem;    /* 24px */
    --space-8: 2rem;      /* 32px */
    --space-10: 2.5rem;   /* 40px */
    --space-12: 3rem;     /* 48px */

    /* Border Radius */
    --radius-none: 0;
    --radius-sm: 0.25rem;    /* 4px */
    --radius-md: 0.5rem;     /* 8px */
    --radius-lg: 0.75rem;    /* 12px */
    --radius-xl: 1rem;       /* 16px */
    --radius-full: 9999px;

    /* Shadow */
    --shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.05);
    --shadow-md: 0 4px 6px rgba(0, 0, 0, 0.07);
    --shadow-lg: 0 10px 15px rgba(0, 0, 0, 0.1);
    --shadow-xl: 0 20px 25px rgba(0, 0, 0, 0.15);

    /* Z-Index */
    --z-dropdown: 100;
    --z-sticky: 200;
    --z-fixed: 300;
    --z-modal-backdrop: 400;
    --z-modal: 500;
    --z-popover: 600;
    --z-tooltip: 700;
    --z-toast: 800;

    /* Transition */
    --transition-fast: 150ms ease;
    --transition-base: 200ms ease;
    --transition-slow: 300ms ease;

    /* Layout */
    --sidebar-width: 240px;
    --sidebar-collapsed: 64px;
    --topbar-height: 56px;
    --bottom-nav-height: 60px;

    /* Breakpoints (for reference in media queries) */
    /* sm: 640px, md: 768px, lg: 1024px, xl: 1280px */
  }

  /* Dark mode shadow adjustment */
  [data-theme="dark"] {
    --shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.2);
    --shadow-md: 0 4px 6px rgba(0, 0, 0, 0.3);
    --shadow-lg: 0 10px 15px rgba(0, 0, 0, 0.4);
    --shadow-xl: 0 20px 25px rgba(0, 0, 0, 0.5);
  }
}
```

**Step 2: Verify**

```bash
grep -c '\-\-' .gido/prototypes/_vendor/fde/tokens.css
```
Expected: ~40+ variable declarations

**Step 3: Commit**

```bash
git add .gido/prototypes/_vendor/fde/tokens.css
git commit -m "feat(fde): add design tokens (spacing, radius, shadow, z-index)"
```

---

## Task 3: Create typography.css

**Files:**
- Create: `.gido/prototypes/_vendor/fde/typography.css`

**Step 1: Write typography.css (~80 lines)**

Headings h1-h6, paragraph, strong, small, link styles, code/pre. **Wrapped in `@layer typography`.**

```css
/* FDE Framework - Typography */

@layer typography {
  h1, h2, h3, h4, h5, h6 {
    font-weight: var(--font-weight-bold);
    line-height: 1.25;
    color: var(--color-text);
  }

  h1 { font-size: var(--font-size-3xl); }
  h2 { font-size: var(--font-size-2xl); }
  h3 { font-size: var(--font-size-xl); }
  h4 { font-size: var(--font-size-lg); }
  h5 { font-size: var(--font-size-base); }
  h6 { font-size: var(--font-size-sm); }

  p { line-height: 1.6; }

  strong { font-weight: var(--font-weight-semibold); }
  small { font-size: var(--font-size-xs); }

  a:hover { color: var(--color-link-hover); }

  code {
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-size: 0.875em;
    padding: 0.125em 0.375em;
    background: var(--color-surface-sunken);
    border-radius: var(--radius-sm);
    color: var(--color-primary);
  }

  pre {
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-size: var(--font-size-sm);
    padding: var(--space-4);
    background: var(--color-surface-sunken);
    border-radius: var(--radius-lg);
    overflow-x: auto;
    line-height: 1.6;
  }

  /* Focus Visible */
  :focus-visible {
    outline: 2px solid var(--color-focus-ring);
    outline-offset: 2px;
  }
}
```

**Step 2: Commit**

```bash
git add .gido/prototypes/_vendor/fde/typography.css
git commit -m "feat(fde): add typography styles"
```

---

## Task 4: Create utilities.css

**Files:**
- Create: `.gido/prototypes/_vendor/fde/utilities.css`

**Step 1: Write utilities.css (~400 lines)**

Full Tailwind-lite utility set as defined in design doc Section 5. **Wrapped in `@layer utilities`.**

```css
/* FDE Framework - Utilities (Tailwind-lite) */

@layer utilities {
  /* === Display & Position === */
  .hidden { display: none; }
  .block { display: block; }
  .flex { display: flex; }
  .grid { display: grid; }
  .inline-flex { display: inline-flex; }
  .relative { position: relative; }
  .absolute { position: absolute; }
  .fixed { position: fixed; }
  .sticky { position: sticky; }

  /* === Spacing (use --space-* tokens, not raw rem) === */
  .p-0 { padding: var(--space-0); }
  .p-1 { padding: var(--space-1); }
  .p-2 { padding: var(--space-2); }
  .p-3 { padding: var(--space-3); }
  .p-4 { padding: var(--space-4); }
  /* ... p-5~12, px/py/pt/pr/pb/pl same pattern ... */
  .m-0 { margin: var(--space-0); }
  .m-auto { margin: auto; }
  .mx-auto { margin-left: auto; margin-right: auto; }
  /* ... m-1~12, mx/my/mt/mr/mb/ml same pattern ... */

  /* === Color Semantic (use --color-* tokens) === */
  .text-primary { color: var(--color-primary); }
  .text-secondary { color: var(--color-text-secondary); }
  .text-muted { color: var(--color-text-muted); }
  .text-success { color: var(--color-success); }
  .bg-surface { background-color: var(--color-surface); }
  .bg-elevated { background-color: var(--color-surface-elevated); }
  /* ... etc - always reference theme vars, NEVER hardcode hex ... */

  /* === Transition Presets (defined HERE, not in animations.css) === */
  .transition { transition: all var(--transition-base); }
  .transition-fast { transition: all var(--transition-fast); }
  .transition-slow { transition: all var(--transition-slow); }
  .transition-colors { transition: color var(--transition-base), background-color var(--transition-base), border-color var(--transition-base); }
  .transition-transform { transition: transform var(--transition-base); }
  .transition-shadow { transition: box-shadow var(--transition-base); }

  /* ... continue all categories below ... */
}
```

**CRITICAL RULE:** All spacing utilities MUST use `var(--space-*)` tokens, NOT raw `rem` values. All color utilities MUST use `var(--color-*)` tokens, NOT hex values. This ensures dark mode and theme switching work correctly.

Categories to include:
- Display & Position (hidden, block, flex, grid, relative, absolute, fixed, sticky, z-*)
- Flexbox & Grid alignment (items-*, justify-*, gap-*, grid-cols-*)
- Spacing (p-0~12 with all directions, m-0~12 with all directions, mx-auto)
- Width & Height (w-full/auto/screen, h-full/auto/screen, min-h-screen, max-w-*)
- Typography (text-xs~3xl, font-*, text-left/center/right, truncate, line-clamp-*)
- Color semantic (text-primary/secondary/muted/success/warning/error/info, bg-surface/elevated/sunken/primary/*)
- Border & Radius (border with directions, rounded-*)
- Shadow (shadow-none~xl)
- Transition presets
- Cursor & Interaction (cursor-*, select-none, opacity-*, pointer-events-none)
- Hover utilities (hover\:shadow-lg, hover\:bg-elevated)
- Responsive md\: and lg\: prefixes
- Accessibility (sr-only, focus-ring)

Reference: design doc Section 5 for full list.

**Step 2: Spot-check key classes**

```bash
grep -cP '^\s*\.' .gido/prototypes/_vendor/fde/utilities.css
```
Expected: ~200+ class selectors

**Step 3: Commit**

```bash
git add .gido/prototypes/_vendor/fde/utilities.css
git commit -m "feat(fde): add Tailwind-lite utility classes"
```

---

## Task 5: Create components.css (Part 1 - Buttons, Cards, Badges, Forms)

**Files:**
- Create: `.gido/prototypes/_vendor/fde/components.css`

**Step 1: Write first half of components.css (~900 lines)**

**Task 5는 `@layer components { ... }`를 정상적으로 열고 닫는다 (유효한 CSS 유지).** 파일 마지막 줄은 sentinel 주석 `/* TASK6_APPEND_BEFORE_THIS */` 뒤에 닫는 `}`를 둔다. Task 6은 이 sentinel을 찾아 Part 2를 삽입한다.

```css
/* FDE Framework - Components */

@layer components {

  /* === Buttons === */
  .btn { /* ... */ }
  .btn--primary { /* ... */ }
  /* ... */

  /* === Cards === */
  .card { /* ... */ }
  /* ... */

  /* === Badges & Chips === */
  .badge { /* ... */ }
  /* ... */

  /* === Forms === */
  .form-group { /* ... */ }
  /* ... */

  /* === Theme Toggle Button === */
  .theme-toggle {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 36px;
    height: 36px;
    border-radius: var(--radius-md);
    color: var(--color-text-secondary);
    transition: background var(--transition-fast), color var(--transition-fast);
  }
  .theme-toggle:hover {
    background: var(--color-surface-sunken);
    color: var(--color-text);
  }
  .theme-toggle__icon--dark { display: none; }
  [data-theme="dark"] .theme-toggle__icon--light { display: none; }
  [data-theme="dark"] .theme-toggle__icon--dark { display: inline; }

  /* TASK6_APPEND_BEFORE_THIS */
} /* @layer components */
```

All components use `var(--color-*)` variables only. Include hover/active/disabled/focus states.
**Disabled states must use `var(--color-disabled)` and `var(--color-disabled-bg)`.**
**BEM 규칙:** variant 클래스(`.btn--primary`)는 반드시 base 클래스(`.btn`)의 스타일을 전제한다. base 없이 variant만 사용하면 reset.css가 적용되어 border/padding 등이 누락된다.

**WARNING:** sentinel 문자열 `TASK6_APPEND_BEFORE_THIS`는 파일 내에 **정확히 1회만** 출현해야 한다. 주석이나 다른 위치에서 이 문자열을 참조하지 않는다.

Reference: design doc Section 4 for full class list.

**Step 2: Verify sentinel uniqueness + file ends correctly**

```bash
count=$(grep -c 'TASK6_APPEND_BEFORE_THIS' .gido/prototypes/_vendor/fde/components.css)
echo "Sentinel count: $count (expected: 1)"
[ "$count" -ne 1 ] && echo "FAIL: sentinel must appear exactly once" && exit 1
tail -3 .gido/prototypes/_vendor/fde/components.css
```
Expected: sentinel count=1, last lines are `/* TASK6_APPEND_BEFORE_THIS */` + `} /* @layer components */`.

**Step 3: Commit**

```bash
git add .gido/prototypes/_vendor/fde/components.css
git commit -m "feat(fde): add components part 1 (buttons, cards, badges, forms, theme-toggle)"
```

---

## Task 6: Update components.css (Part 2 - Tables, Navigation, Overlays, Data Display, Layout)

**Prerequisite:** Task 5 must be complete. Verify `components.css` exists and contains `/* TASK6_APPEND_BEFORE_THIS */`.

**Files:**
- Modify: `.gido/prototypes/_vendor/fde/components.css` (insert Part 2 before sentinel, inside `@layer components`)

**Step 1: Insert remaining components before sentinel (~900 lines)**

Use Edit tool to replace the sentinel block with Part 2 content + sentinel + closing `}`:
- old_string: the two-line block consisting of `  /* TASK6_APPEND_BEFORE_THIS */` followed by `} /* @layer components */` (include both lines with the actual newline between them in the Edit tool's old_string parameter)
- new_string: Part 2 CSS content + the same two-line sentinel block (preserving the sentinel for future extensibility)

**NOTE:** The Edit tool matches exact strings including newlines. Do NOT use `\n` escape sequences. Copy the actual multi-line text into old_string/new_string parameters.

This approach keeps `@layer components` properly closed at all times (valid CSS throughout).

Components in this batch:
- Tables: table, table--striped/hover/bordered/compact, table__sort/checkbox/actions/empty
- Navigation: sidebar (full set including collapsed), topbar, breadcrumb, tab, tab--pills, bottom-nav
- Overlays & Feedback: modal (full set), dropdown, alert variants, toast
- Data Display: timeline, progress, stepper, avatar, avatar-group, status-dot, empty-state, skeleton
- Layout Helpers: page, page__header/content, kanban, split-panel, list-item, divider, toolbar (theme-toggle은 Task 5에서 구현됨)

**Skeleton components must use `var(--color-skeleton)` for shimmer effect.**
**Modal backdrop must use `var(--color-overlay)`.**
**Tooltip styles (if a `.tooltip` component is included) must use `var(--color-tooltip-bg)` and `var(--color-tooltip-text)`.** These variables are also consumed by vendor-overrides.css (Driver.js popover).

```css
  /* === Part 2 appended by Task 6 === */

  /* === Tables === */
  .table { /* ... */ }
  /* ... */

  /* === Navigation === */
  .sidebar { /* ... */ }
  /* ... */

  /* === Overlays & Feedback === */
  .modal { /* ... */ }
  .modal__backdrop { background: var(--color-overlay); }
  /* ... */

  /* === Data Display === */
  .skeleton { background: var(--color-skeleton); }
  /* ... */

  /* === Layout Helpers === */
  .page { /* ... */ }
  /* ... */

  /* TASK6_APPEND_BEFORE_THIS */
} /* @layer components */
```

**Step 2: Verify sentinel is preserved and @layer is closed**

```bash
count=$(grep -c 'TASK6_APPEND_BEFORE_THIS' .gido/prototypes/_vendor/fde/components.css)
[ "$count" -ne 1 ] && echo "FAIL: sentinel must appear exactly once (found: $count)" && exit 1
echo "PASS: sentinel=$count"
echo "Layer opens: $(grep -c '@layer components {' .gido/prototypes/_vendor/fde/components.css)"
tail -3 .gido/prototypes/_vendor/fde/components.css
```
Expected: PASS sentinel=1, Layer opens=1 (the `@layer components {` declaration appears exactly once), last non-empty line is `} /* @layer components */`

**Step 3: Count total classes**

```bash
grep -cP '^\s*\.' .gido/prototypes/_vendor/fde/components.css
```
Expected: ~300+ selectors

**Step 4: Commit**

```bash
git add .gido/prototypes/_vendor/fde/components.css
git commit -m "feat(fde): add components part 2 (tables, nav, overlays, data, layout)"
```

---

## Task 7: Create animations.css

**Files:**
- Create: `.gido/prototypes/_vendor/fde/animations.css`

**Step 1: Write animations.css (~150 lines)**

**`@keyframes` declarations go OUTSIDE `@layer`** (keyframes are global, not affected by cascade layers). `.animate-*` classes go inside `@layer animations`.

```css
/* FDE Framework - Animations */

/* Keyframes (outside @layer - keyframes are global) */
@keyframes fadeIn { from { opacity: 0; } to { opacity: 1; } }
@keyframes fadeInUp { from { opacity: 0; transform: translateY(10px); } to { opacity: 1; transform: translateY(0); } }
/* ... fadeInDown, fadeInLeft, fadeInRight, slideUp, slideDown, scaleIn, zoomIn ... */
/* ... pulse, spin, bounce, shimmer, ping, blink ... */
/* ... fadeOut, slideOutDown, scaleOut ... */

@layer animations {
  .animate-fadeIn { animation: fadeIn 0.3s ease both; }
  .animate-fadeInUp { animation: fadeInUp 0.4s ease both; }
  /* ... etc ... */

  /* Stagger */
  .stagger > *:nth-child(1) { animation-delay: 0.06s; }
  .stagger > *:nth-child(2) { animation-delay: 0.12s; }
  /* ... up to 10 ... */

  /* Hover effects */
  .hover-lift:hover { transform: translateY(-2px); box-shadow: var(--shadow-lg); }
  .hover-glow:hover { box-shadow: 0 0 20px var(--color-primary-light); }
  .hover-scale:hover { transform: scale(1.02); }

  /* NOTE: Transition presets (.transition-colors, .transition-transform, .transition-shadow, .transition-all)
     are defined in utilities.css (@layer utilities), NOT here. Avoids duplicate definitions. */
}
```

**Step 2: Verify @keyframes are outside @layer and animation classes exist**

```bash
echo "Keyframes count: $(grep -c '@keyframes' .gido/prototypes/_vendor/fde/animations.css)"
echo "Animate classes: $(grep -cP '^\s*\.animate-' .gido/prototypes/_vendor/fde/animations.css)"
echo "Stagger rules: $(grep -c 'nth-child' .gido/prototypes/_vendor/fde/animations.css)"
# Verify @keyframes appear before @layer
first_kf=$(grep -n '@keyframes' .gido/prototypes/_vendor/fde/animations.css | head -1 | cut -d: -f1)
layer_ln=$(grep -n '@layer animations' .gido/prototypes/_vendor/fde/animations.css | head -1 | cut -d: -f1)
[ "$first_kf" -lt "$layer_ln" ] && echo "PASS: @keyframes outside @layer" || echo "FAIL: @keyframes must be before @layer"
```
Expected: 15+ keyframes, 15+ animate classes, 10 stagger rules, PASS

**Step 3: Commit**

```bash
git add .gido/prototypes/_vendor/fde/animations.css
git commit -m "feat(fde): add animation keyframes and utility classes"
```

---

## Task 8: Create vendor-overrides.css (UNLAYERED)

**Files:**
- Create: `.gido/prototypes/_vendor/fde/vendor-overrides.css`

**Step 1: Write vendor-overrides.css (~300 lines)**

**CRITICAL: NO `@layer` wrapper.** vendor-overrides.css는 의도적으로 unlayered이다.
CSS 사양에서 unlayered CSS는 모든 @layer보다 높은 우선순위를 가진다.
vendor CSS(Tabulator, Flatpickr 등)도 unlayered이므로, vendor-overrides도 unlayered여야
source order로 vendor CSS를 덮을 수 있다.

**원칙: 모든 커스텀 가능 속성은 `var()`로 작성.** 레이아웃/간격/크기도 CSS 변수 사용 (에이전트가 layout.css에서 재정의 가능하도록). 하드코딩은 시각적 일관성 필수 속성(border-radius 등)만 예외.

**WARNING: vendor 변수 기본값은 반드시 `var(--name, fallback)` 인라인 폴백으로 제공한다.** `:root` 블록에서 `--tabulator-row-height: 36px` 같은 기본값 선언을 하지 않는다. vendor-overrides.css는 unlayered이므로 `:root` 선언이 `@layer custom`(layout.css)보다 우선하여, 에이전트의 재정의가 무시된다.

```css
/* FDE Framework - Vendor Library Overrides
   INTENTIONALLY UNLAYERED - unlayered CSS > all @layer CSS.
   Vendor CSS (tabulator, flatpickr etc) is also unlayered,
   so this file must be unlayered too, relying on source order (loaded after vendor CSS).

   PRINCIPLE: All customizable properties must use var() so agents can override
   them in layout.css via :root variable redefinition.

   Vendor Override Targets:
   Tabulator 6.x, Flatpickr 4.x, SweetAlert2 11.x,
   Tom Select 2.x, Notyf 3.x, ApexCharts 4.x, Driver.js 1.3.x */

/* 1. Tabulator */
.tabulator { background: var(--color-surface); border-color: var(--color-border); font-family: var(--font-family); }
.tabulator-header { background: var(--color-surface-sunken); border-color: var(--color-border); }
.tabulator-row { height: var(--tabulator-row-height, 36px); padding: var(--tabulator-row-padding, 8px 12px); }
/* ... row, hover, selected, footer, pagination ... */

/* 2. Flatpickr */
.flatpickr-calendar { background: var(--color-surface-elevated); border-color: var(--color-border); }
/* ... selected day, hover, months, navigation ... */

/* 3. SweetAlert2 */
.swal2-popup { background: var(--color-surface-elevated); color: var(--color-text); }
.swal2-backdrop-show { background: var(--color-overlay); }
/* ... confirm/cancel buttons ... */

/* 4. Tom Select - use .ts-wrapper prefix to avoid .dropdown conflict with FDE */
.ts-wrapper .ts-control { background: var(--color-surface); border-color: var(--color-border); color: var(--color-text); }
.ts-wrapper .ts-dropdown { background: var(--color-surface-elevated); border-color: var(--color-border); }
/* ... active item, input focus ... */

/* 5. Notyf */
.notyf__toast { border-radius: var(--radius-lg); font-family: var(--font-family); }

/* 6. ApexCharts */
/* !important needed: ApexCharts injects inline styles on tooltip elements */
.apexcharts-tooltip { background: var(--color-surface-elevated) !important; color: var(--color-text) !important; }
/* Note: ApexCharts SVG fill uses inline styles - use JS getComputedStyle for those */

/* 7. Driver.js */
.driver-popover { background: var(--color-surface-elevated); color: var(--color-text); }
```

**Step 2: Verify NO @layer declaration exists (comments mentioning @layer are OK)**

```bash
grep -P '^\s*@layer\s' .gido/prototypes/_vendor/fde/vendor-overrides.css && echo "FAIL: @layer declaration found" || echo "PASS: No @layer declaration (comments only)"
```
Expected: PASS (the file header comment mentions `@layer` in prose, but no actual `@layer` CSS declaration exists)

**Step 3: Commit**

```bash
git add .gido/prototypes/_vendor/fde/vendor-overrides.css
git commit -m "feat(fde): add vendor library overrides (intentionally unlayered)"
```

---

## Task 9: Create 9 theme files (palettes)

**Files:**
- Create: `.gido/prototypes/_vendor/fde/themes/sky-blue.css`
- Create: `.gido/prototypes/_vendor/fde/themes/fresh-green.css`
- Create: `.gido/prototypes/_vendor/fde/themes/warm-sunset.css`
- Create: `.gido/prototypes/_vendor/fde/themes/cool-indigo.css`
- Create: `.gido/prototypes/_vendor/fde/themes/vivid-purple.css`
- Create: `.gido/prototypes/_vendor/fde/themes/mono-slate.css`
- Create: `.gido/prototypes/_vendor/fde/themes/clean-mint.css`
- Create: `.gido/prototypes/_vendor/fde/themes/deep-navy.css`
- Create: `.gido/prototypes/_vendor/fde/themes/solid-green.css`

**Step 1: Write each theme file (~80 lines each, ~720 lines total)**

Each file follows this exact structure, **wrapped in `@layer theme`**, with **35 variables** per block:

```css
/* FDE Theme - 한글명 (palette-id)
   Light + Dark mode color variables */

@layer theme {
  :root {
    /* Primary (6) */
    --color-primary: #...;
    --color-primary-hover: #...;
    --color-primary-light: #...;
    --color-primary-dark: #...;
    --color-secondary: #...;
    --color-accent: #...;

    /* Surface (4) */
    --color-surface: #...;
    --color-surface-elevated: #...;
    --color-surface-sunken: #...;
    --color-background: #...;

    /* Text (4) */
    --color-text: #...;
    --color-text-secondary: #...;
    --color-text-muted: #...;
    --color-text-inverse: #...;

    /* Border (3) */
    --color-border: #...;
    --color-border-strong: #...;
    --color-divider: #...;

    /* Status (8) */
    --color-success: #...;
    --color-warning: #...;
    --color-error: #...;
    --color-info: #...;
    --color-success-bg: #...;
    --color-warning-bg: #...;
    --color-error-bg: #...;
    --color-info-bg: #...;

    /* Interactive (6) */
    --color-link: #...;
    --color-link-hover: #...;
    --color-focus-ring: #...;
    --color-placeholder: #...;
    --color-disabled: #...;
    --color-disabled-bg: #...;

    /* Overlay & Misc (4) */
    --color-overlay: rgba(0, 0, 0, 0.5);
    --color-skeleton: #...;
    --color-tooltip-bg: #...;
    --color-tooltip-text: #...;
  }

  [data-theme="dark"] {
    /* Same 35 variable names, dark values */
    --color-primary: #...;
    /* ... all 35 variables with dark-appropriate values ... */
    --color-overlay: rgba(0, 0, 0, 0.7);
    /* ... */
  }
}
```

**Status 색상 차별화 원칙:** primary 색상과 status 색상(success/warning/error/info)이 시각적으로 겹치는 팔레트에 주의:
- **fresh-green**: primary=green이므로 success는 teal/emerald 계열로 차별화
- **warm-sunset**: primary=orange이므로 warning은 amber/gold 계열로 차별화
- **solid-green**: primary=deep-green이므로 success는 lime/teal 계열로 차별화
- 각 팔레트의 status 색상은 관용적 의미(green=ok, red=error)를 유지하되, primary와 최소 ΔE>20 차이를 확보

Color guidelines per palette:

| Palette | Primary | Secondary | Accent | Surface Light | Surface Dark |
|---------|---------|-----------|--------|---------------|-------------|
| sky-blue | #2563EB | #0EA5E9 | #06B6D4 | #FFFFFF/#F8FAFC | #0F172A/#1E293B |
| fresh-green | #059669 | #10B981 | #14B8A6 | #FFFFFF/#F0FDF4 | #022C22/#064E3B |
| warm-sunset | #EA580C | #F59E0B | #D97706 | #FFFFFF/#FFFBEB | #1C1917/#292524 |
| cool-indigo | #4F46E5 | #0EA5E9 | #06B6D4 | #FFFFFF/#F8FAFC | #0F172A/#1E293B |
| vivid-purple | #7C3AED | #A855F7 | #EC4899 | #FFFFFF/#FAF5FF | #1E1033/#2E1065 |
| mono-slate | #334155 | #475569 | #64748B | #FFFFFF/#F8FAFC | #0F172A/#1E293B |
| clean-mint | #0D9488 | #2DD4BF | #5EEAD4 | #FFFFFF/#F0FDFA | #042F2E/#134E4A |
| deep-navy | #1E3A5F | #2563EB | #38BDF8 | #F1F5F9/#E2E8F0 | #0A1628/#132337 |
| solid-green | #166534 | #15803D | #B8860B | #FFFFFF/#F0FDF4 | #052E16/#14532D |

**Step 2: Verify all 9 files exist**

```bash
ls .gido/prototypes/_vendor/fde/themes/ | wc -l
```
Expected: 9

**Step 3: Verify each file has @layer theme + both :root and [data-theme="dark"]**

```bash
for f in .gido/prototypes/_vendor/fde/themes/*.css; do
  echo "$(basename $f): layer=$(grep -c '@layer theme' $f) root=$(grep -c ':root' $f) dark=$(grep -c 'data-theme' $f)"
done
```
Expected: Each file shows `layer=1 root=1 dark=1`

**Step 4: Verify each file declares all 35 variables**

```bash
for f in .gido/prototypes/_vendor/fde/themes/*.css; do
  count=$(grep -c '\-\-color-' "$f")
  echo "$(basename $f): $count color variables (expected: 70 = 35 light + 35 dark)"
done
```
Expected: Each file shows ~70

**Step 5: Commit**

```bash
git add .gido/prototypes/_vendor/fde/themes/
git commit -m "feat(fde): add 9 color palette themes with 35 variables each (light+dark)"
```

---

## Task 10: Create dark-mode.js + document FOUC prevention

**Files:**
- Create: `.gido/prototypes/_vendor/fde/dark-mode.js`

**Step 1: Write dark-mode.js (~30 lines)**

dark-mode.js는 **토글 버튼 삽입만** 담당한다. 초기 테마 적용은 HTML `<head>` 내 인라인 스크립트가 처리.

```javascript
/* FDE Framework - Dark Mode Toggle Button
   Inserts toggle button into header. Saves preference to localStorage.
   NOTE: Initial theme application is handled by inline <script> in <head> (FOUC prevention).
   This script only handles the toggle button UI. */
(function() {
  var STORAGE_KEY = 'fde-theme';

  document.addEventListener('DOMContentLoaded', function() {
    var isDark = document.documentElement.getAttribute('data-theme') === 'dark';

    var btn = document.createElement('button');
    btn.className = 'theme-toggle';
    btn.setAttribute('type', 'button');
    btn.setAttribute('aria-label', isDark ? '라이트 모드로 전환' : '다크 모드로 전환');
    btn.innerHTML = '<i class="ri-moon-line theme-toggle__icon--light"></i>' +
                    '<i class="ri-sun-line theme-toggle__icon--dark"></i>';

    btn.addEventListener('click', function() {
      var isDark = document.documentElement.getAttribute('data-theme') === 'dark';
      if (isDark) {
        document.documentElement.removeAttribute('data-theme');
        localStorage.removeItem(STORAGE_KEY);
      } else {
        document.documentElement.setAttribute('data-theme', 'dark');
        localStorage.setItem(STORAGE_KEY, 'dark');
      }
      btn.setAttribute('aria-label', isDark ? '다크 모드로 전환' : '라이트 모드로 전환');
    });

    // Try multiple selectors for header insertion; fallback to body
    var header = document.querySelector('.topbar__actions, .topbar, .app-header, header');
    if (header) {
      header.appendChild(btn);
    } else {
      // Fallback: fixed position toggle for layouts without a header
      var pos = document.body.getAttribute('data-toggle-position') || 'top:16px;right:16px';
      btn.style.cssText = 'position:fixed;' + pos + ';z-index:900;background:var(--color-surface-elevated);box-shadow:var(--shadow-md);border-radius:var(--radius-full);width:40px;height:40px;';
      document.body.appendChild(btn);
    }
  });
})();
```

**FOUC Prevention (inline script for `<head>`):**

이 스크립트는 dark-mode.js와 별도로, 각 프로토타입의 `index.html` `<head>` 끝에 삽입:

> **CSP 참고:** CSP `script-src 'self'`만 허용하는 환경에서는 이 인라인 스크립트가 차단됨. 이 경우 다크모드 reload 시 FOUC 발생 가능. 프로토타입은 로컬/단순 HTTP 서버 환경이므로 일반적으로 문제없음.

```html
<script>
  (function(){var t=localStorage.getItem('fde-theme');if(t==='dark')document.documentElement.setAttribute('data-theme','dark')})();
</script>
```

**Step 2: Commit**

```bash
git add .gido/prototypes/_vendor/fde/dark-mode.js
git commit -m "feat(fde): add dark mode toggle script with fallback positioning"
```

---

## Task 11: Create test page to verify framework

**Files:**
- Create: `.gido/prototypes/_vendor/fde/test.html`

**Step 1: Write test.html**

A single HTML page that:
1. Loads ALL framework CSS files + cool-indigo theme (default)
2. Loads dark-mode.js at body end
3. **Includes FOUC prevention inline script in `<head>`**
4. **Loads vendor CSS BEFORE vendor-overrides.css** (correct order)
5. Renders every component category
6. Includes a section for each animation class
7. **Includes a palette switcher dropdown** that dynamically swaps theme CSS (9개 팔레트 전체 검증 가능)

HTML head must follow this exact order (note: test.html is inside `_vendor/fde/` so paths differ from prototype template):

```html
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>FDE CSS Framework - Component Catalog</title>

  <!-- Fonts -->
  <link rel="stylesheet" href="../fonts/Pretendard/fonts.css">
  <link rel="stylesheet" href="../fonts/RemixIcon/remixicon.css">

  <!-- FDE Framework (@layer ordered) -->
  <link rel="stylesheet" href="reset.css">
  <link rel="stylesheet" href="tokens.css">
  <link rel="stylesheet" href="typography.css">
  <link rel="stylesheet" href="utilities.css">
  <link rel="stylesheet" href="components.css">
  <link rel="stylesheet" href="animations.css">

  <!-- Vendor CSS (test with tabulator) -->
  <link rel="stylesheet" href="../css/tabulator-modern.min.css">

  <!-- Vendor Overrides (AFTER vendor CSS, UNLAYERED) -->
  <link rel="stylesheet" href="vendor-overrides.css">

  <!-- Theme (id for palette switcher) -->
  <link id="theme-link" rel="stylesheet" href="themes/cool-indigo.css">

  <!-- FOUC Prevention -->
  <script>
    (function(){var t=localStorage.getItem('fde-theme');if(t==='dark')document.documentElement.setAttribute('data-theme','dark')})();
  </script>
</head>
```

**Palette Switcher (test.html body 상단에 삽입):**

```html
<div style="padding:12px;background:var(--color-surface-sunken);display:flex;gap:12px;align-items:center;">
  <label for="palette-select"><strong>Palette:</strong></label>
  <select id="palette-select" onchange="document.getElementById('theme-link').href='themes/'+this.value+'.css'">
    <option value="cool-indigo" selected>시원한 인디고</option>
    <option value="sky-blue">차분한 하늘</option>
    <option value="fresh-green">산뜻한 초록</option>
    <option value="warm-sunset">따뜻한 노을</option>
    <option value="vivid-purple">선명한 보라</option>
    <option value="mono-slate">깔끔한 모노톤</option>
    <option value="clean-mint">깨끗한 민트</option>
    <option value="deep-navy">진중한 네이비</option>
    <option value="solid-green">견고한 딥그린</option>
  </select>
</div>
```

**NOTE:** test.html is a framework-internal verification tool, not a prototype. Its paths (`reset.css`, `../fonts/`) differ from the prototype template (`../../_vendor/fde/reset.css`). This is expected.

**NOTE:** The palette switcher does not persist selection across page reloads (intentional -- it is a quick-swap tool, not a preference store). Dark mode preference IS persisted via localStorage.

**Step 2: Open in browser and visually verify**

```bash
echo "Test page: .gido/prototypes/_vendor/fde/test.html"
echo "Verify: all components render, dark mode toggles, vendor overrides apply."
```

**Step 3: Commit**

```bash
git add .gido/prototypes/_vendor/fde/test.html
git commit -m "feat(fde): add component test/catalog page"
```

---

## Task 12: Update fde-designer.md agent

**Files:**
- Modify: `.gido/plugins/gido/agents/fde-designer.md`

**Step 1: Read current file fully**

**Step 2: Apply changes (content-pattern based, NOT line numbers)**

수정은 **파일 끝에서 역순으로** 적용하거나, **콘텐츠 패턴으로 위치를 찾아** 수정한다. 줄번호는 참고용이며, 순차 삭제 시 shift될 수 있으므로 반드시 내용으로 매칭한다.

1. **"코드 원칙 > CSS" 섹션** (패턴: `### CSS` 다음 `-` 리스트) 전체 교체:
```markdown
### CSS
- _vendor/fde/ 프레임워크를 반드시 사용 (reset~animations + 테마 1개)
- 프로토타입 고유 CSS는 layout.css, pages.css만 작성
- layout.css와 pages.css는 `@layer custom { ... }` 안에 작성
- 프레임워크 컴포넌트 클래스를 적극 활용 (btn, card, badge, form-*, table, sidebar 등)
- 프레임워크 유틸리티 클래스 적극 활용 (flex, gap-*, p-*, m-*, text-*, bg-* 등)
- 트랜지션: 프레임워크 transition-* 클래스 사용
- 다크모드: dark-mode.js가 자동 처리 (에이전트는 신경 쓸 것 없음)
```

2. **css/ 하위 파일 목록** (패턴: `reset.css` 또는 `basic.css`~`responsive.css` 목록) -> 2개로 축소:
```
  css/
    layout.css        # 트랙별 레이아웃 (@layer custom)
    pages.css         # 페이지별 고유 스타일 (@layer custom)
```

3. **"HTML에서 _vendor 참조 방법" 섹션 전체** (패턴: `## HTML에서 _vendor 참조 방법` ~ 다음 `##` 전까지) -> **삭제하고** 새 "FDE CSS Framework" 섹션으로 대체 (아래 항목 8 참조)

4. **출력 구조 통일** (패턴: 1세트/Multi-Set 출력 구조):
   - 1세트: `.gido/prototypes/<name>/variant-a/` (루트 직접 생성 제거)
   - Multi-Set: variant-a/, variant-b/, variant-c/
   - 경로: 항상 `../../_vendor/`

5. **Add new section** after "공용 벤더 라이브러리" section:

```markdown
## FDE CSS Framework (필수)

모든 프로토타입은 `_vendor/fde/` 프레임워크를 사용한다.
에이전트가 reset, tokens, typography, utilities, components, animations를 직접 작성하지 않는다.

### HTML head 고정 블록

```html
<!-- Fonts -->
<link rel="stylesheet" href="../../_vendor/fonts/Pretendard/fonts.css">
<link rel="stylesheet" href="../../_vendor/fonts/RemixIcon/remixicon.css">

<!-- FDE Framework (@layer ordered) -->
<link rel="stylesheet" href="../../_vendor/fde/reset.css">
<link rel="stylesheet" href="../../_vendor/fde/tokens.css">
<link rel="stylesheet" href="../../_vendor/fde/typography.css">
<link rel="stylesheet" href="../../_vendor/fde/utilities.css">
<link rel="stylesheet" href="../../_vendor/fde/components.css">
<link rel="stylesheet" href="../../_vendor/fde/animations.css">

<!-- Vendor CSS (필요 시) - MUST come before vendor-overrides -->
<!-- <link rel="stylesheet" href="../../_vendor/css/tabulator-modern.min.css"> -->

<!-- Vendor Overrides (AFTER vendor CSS, unlayered) -->
<link rel="stylesheet" href="../../_vendor/fde/vendor-overrides.css">

<!-- Theme (BRIEF에서 지정) -->
<link rel="stylesheet" href="../../_vendor/fde/themes/{{palette-id}}.css">

<!-- Prototype-specific CSS (@layer custom) -->
<link rel="stylesheet" href="./css/layout.css">
<link rel="stylesheet" href="./css/pages.css">

<!-- FOUC Prevention: blocking script -->
<script>
  (function(){var t=localStorage.getItem('fde-theme');if(t==='dark')document.documentElement.setAttribute('data-theme','dark')})();
</script>
```

body 닫기 전:
```html
<script src="../../_vendor/fde/dark-mode.js"></script>
```

### 팔레트 카탈로그 (9종)

| ID | 한글명 | 설명 |
|----|--------|------|
| sky-blue | 차분한 하늘 | 신뢰감 있는 블루. 관공서, 교육, 공공서비스 |
| fresh-green | 산뜻한 초록 | 깨끗한 틸/그린. 건강, 환경, 생활서비스 |
| warm-sunset | 따뜻한 노을 | 친근한 오렌지/앰버. 복지, 커뮤니티, 돌봄 |
| cool-indigo | 시원한 인디고 | 세련된 인디고/슬레이트. SaaS, IT, 업무시스템 |
| vivid-purple | 선명한 보라 | 에너지 퍼플/마젠타. 크리에이티브, 마케팅 |
| mono-slate | 깔끔한 모노톤 | 절제된 그레이/블랙. 컨설팅, 법률, 미니멀 |
| clean-mint | 깨끗한 민트 | 청결한 화이트/민트. 의료, 연구, 실험실 |
| deep-navy | 진중한 네이비 | 집중 다크네이비/시안. 관제, 물류, 모니터링 |
| solid-green | 견고한 딥그린 | 안정 딥그린/골드. 금융, 보안, 인증 |

### 프로토타입 고유 CSS (에이전트가 작성하는 것)

layout.css와 pages.css만 작성한다:
- layout.css: `@layer custom { ... }` - 사이드바/탑바 배치, 그리드 구조, 페이지 레이아웃
- pages.css: `@layer custom { ... }` - 페이지별 고유 스타일 (프레임워크 컴포넌트로 커버 안 되는 것만)

### Vendor 스타일 조정이 필요한 경우 (탈출구)
- 1순위: layout.css에서 CSS 변수를 재정의 (`--tabulator-row-height: 40px;` 등)
- 색상은 테마 변수(--color-*)로 이미 제어되므로 추가 작업 불필요
- 정말 불가피한 경우에만 pages.css에서 해당 vendor 선택자에 `!important` 사용 허용

### CSS에서 _vendor 직접 참조 금지
- layout.css, pages.css에서 `url(../../_vendor/...)` 또는 `@import`로 _vendor 파일을 직접 참조하지 않는다
- _vendor 참조는 **HTML `<link>`로만** 한다 (css/ 하위에서 상대경로 깊이가 달라 오류 유발)
```

**Step 3: Commit**

```bash
git add .gido/plugins/gido/agents/fde-designer.md
git commit -m "feat(fde): update designer agent with framework rules, @layer, and palette catalog"
```

---

## Task 13: Update fde:generate skill

**Files:**
- Modify: `.gido/plugins/gido/skills/fde:generate.md`

**Step 1: Read current file fully**

**Step 2: Apply changes (content-pattern based)**

1. **Frontmatter options 배열**: `--variant`, `--all` 옵션 항목 삭제. `--offline` 항목도 삭제 (프레임워크 도입 후 모든 것이 오프라인). examples 섹션에서 `--variant A`, `--all` 예시도 삭제/교체.

2. **Output path table** (패턴: `| 옵션 | BRIEF 파일 | 출력 경로 |`) 전체 교체:

```markdown
### Step 1: 입력 확인 + 생성 대상 결정

1. `--name`이 없으면 사용자에게 물어본다
2. **BRIEF 파일 자동 감지**:

```
감지 로직:
1. BRIEF-A.md 존재 → Multi-Set (B/C 존재 여부로 2/3세트 판단)
2. BRIEF.md만 존재 → 1세트
3. 둘 다 없으면 → 대화형으로 세트 수 질문:

   몇 세트를 생성할까요?
     1) 1세트 (단일 디자인)
     2) 2세트 (2가지 디자인 비교)
     3) 3세트 (3가지 디자인 비교)
```

3. 응답에 따른 생성 대상:

| Sets | BRIEF Files | Output Path |
|------|------------|-------------|
| 1 | BRIEF.md | .gido/prototypes/{{name}}/variant-a/ |
| 2 | BRIEF-A.md, BRIEF-B.md | variant-a/, variant-b/ |
| 3 | BRIEF-A/B/C.md | variant-a/, variant-b/, variant-c/ |

**1세트도 항상 `variant-a/`에 생성한다.** 경로는 항상 `../../_vendor/`로 통일.
```

3. **Generation order** (패턴: `생성 순서:` 이후 목록) 전체 교체:

```markdown
[FDE 프레임워크 규칙]
- _vendor/fde/ 프레임워크를 반드시 사용한다
- reset, tokens, typography, utilities, components, animations는 직접 작성하지 않는다
- 테마: BRIEF에서 지정된 팔레트 파일 1개를 link한다
- 프로토타입 고유 CSS는 layout.css, pages.css만 작성 (@layer custom)
- dark-mode.js를 body 닫기 전에 포함
- FOUC 방지 인라인 스크립트를 head에 포함

[생성 순서]
1. mkdir -p {{출력 경로}}/css {{출력 경로}}/js {{출력 경로}}/assets
2. css/layout.css -> css/pages.css
3. js/data.js -> js/components.js -> js/interactions.js -> js/app.js
4. index.html (FDE 프레임워크 link 블록 + FOUC 인라인 스크립트 포함)
5. assets/favicon.svg
```

**Step 3: Commit**

```bash
git add .gido/plugins/gido/skills/fde:generate.md
git commit -m "feat(fde): update generate skill with framework rules, BRIEF auto-detect, variant-a default"
```

---

## Task 14: Update fde:brainstorm skill

**Files:**
- Modify: `.gido/plugins/gido/skills/fde:brainstorm.md`

**Step 1: Read current file fully**

**Step 2: Apply changes**

1. **Add palette catalog to fde-architect prompt** in Step 2 (same catalog as Task 12)

2. **Add UTF-8 note** to BRIEF file writing in Step 3:
```markdown
BRIEF 파일은 UTF-8 인코딩(BOM 없이)으로 저장한다.
```

3. **Update output template** (패턴: "다음 단계:" 안내):
   - `--variant A`, `--all` 참조 제거
   - `/gido:fde:generate --name {{name}}`으로 통일

**Step 3: Commit**

```bash
git add .gido/plugins/gido/skills/fde:brainstorm.md
git commit -m "feat(fde): update brainstorm skill with palette catalog, UTF-8 rule, output fix"
```

---

## Task 15: Update fde-architect.md agent

**Files:**
- Modify: `.gido/plugins/gido/agents/fde-architect.md`

**Step 1: Read current file fully**

**Step 2: Apply changes**

1. **출력 형식에 팔레트 항목 추가**: 디자인 섹션에 `팔레트: {{한글명}} ({{palette-id}})` 항목 추가
2. **디자인 토큰 섹션**: color-* 토큰 행만 제거, 비-색상 토큰(font, spacing, radius)은 유지. 테이블 위에 `색상: {{palette-id}} 팔레트 사용 (color-* 변수는 팔레트에서 제공)` 한 줄 추가.
3. **"트랙과 무관하게 팔레트 자유 선택" 원칙 명시**

**Step 3: Commit**

```bash
git add .gido/plugins/gido/agents/fde-architect.md
git commit -m "feat(fde): update architect agent with palette selection output format"
```

---

## Task 16: Update MANIFEST.md

**Files:**
- Modify: `.gido/prototypes/_vendor/MANIFEST.md`

**Step 1: Read current file**

**Step 2: Add FDE Framework section**

Append after existing content:

```markdown
## FDE CSS Framework

Location: `fde/`

| File | Purpose | Lines |
|------|---------|-------|
| reset.css | @layer order + browser normalization | ~60 |
| tokens.css | Non-color design tokens (spacing, radius, shadow, z-index) | ~100 |
| typography.css | Font scale, headings, text styles | ~80 |
| utilities.css | Tailwind-lite utility classes | ~400 |
| components.css | Full component set (~120 classes) | ~1800 |
| animations.css | Entry/loop/exit/hover animations | ~150 |
| vendor-overrides.css | Theme integration for vendor libs (unlayered) | ~300 |
| dark-mode.js | Manual dark mode toggle + localStorage | ~30 |

### Themes (9 palettes, each with 35 light + 35 dark variables)

| File | Korean Name | Tone |
|------|------------|------|
| themes/sky-blue.css | 차분한 하늘 | Blue |
| themes/fresh-green.css | 산뜻한 초록 | Teal/Green |
| themes/warm-sunset.css | 따뜻한 노을 | Orange/Amber |
| themes/cool-indigo.css | 시원한 인디고 | Indigo/Slate |
| themes/vivid-purple.css | 선명한 보라 | Purple/Magenta |
| themes/mono-slate.css | 깔끔한 모노톤 | Gray/Black |
| themes/clean-mint.css | 깨끗한 민트 | White/Mint |
| themes/deep-navy.css | 진중한 네이비 | Dark Navy/Cyan |
| themes/solid-green.css | 견고한 딥그린 | Deep Green/Gold |
```

**Step 3: Commit**

```bash
git add .gido/prototypes/_vendor/MANIFEST.md
git commit -m "docs(fde): add framework section to vendor manifest"
```

---

## Task 17: Final verification

**Step 1: Verify all files exist**

```bash
echo "=== FDE Framework Files ==="
ls -la .gido/prototypes/_vendor/fde/*.css
ls -la .gido/prototypes/_vendor/fde/*.js
ls -la .gido/prototypes/_vendor/fde/themes/*.css
echo "=== File count ==="
find .gido/prototypes/_vendor/fde/ -type f | wc -l
```
Expected: 18 files (7 CSS + 1 JS + 9 themes + 1 test.html)

**Step 2: Verify total CSS line count**

```bash
cat .gido/prototypes/_vendor/fde/*.css .gido/prototypes/_vendor/fde/themes/*.css | wc -l
```
Expected: ~3200 lines

**Step 3: Verify no CDN references**

```bash
grep -r 'cdn\.\|googleapis\.\|unpkg\.\|jsdelivr\.' .gido/prototypes/_vendor/fde/ || echo "PASS: No CDN references"
```
Expected: PASS

**Step 4: Verify all theme files have @layer theme + dark mode**

```bash
for f in .gido/prototypes/_vendor/fde/themes/*.css; do
  has_layer=$(grep -c '@layer theme' "$f")
  has_dark=$(grep -c 'data-theme.*dark' "$f")
  var_count=$(grep -c '\-\-color-' "$f")
  echo "$(basename $f): @layer=$has_layer dark_mode=$has_dark vars=$var_count"
done
```
Expected: All show `@layer=1 dark_mode=1 vars=70`

**Step 5: Verify @layer in framework CSS files (except vendor-overrides)**

```bash
for f in .gido/prototypes/_vendor/fde/*.css; do
  bn=$(basename "$f")
  if [ "$bn" = "vendor-overrides.css" ]; then
    has=$(grep -cP '^\s*@layer\s' "$f")
    echo "$bn: @layer declarations=$has (expected: 0, intentionally unlayered)"
  else
    layer=$(grep -oP '@layer [\w-]+' "$f" | head -1)
    echo "$bn: $layer"
  fi
done
```
Expected:
- reset.css: `@layer reset` (+ the order declaration)
- tokens.css: `@layer tokens`
- typography.css: `@layer typography`
- utilities.css: `@layer utilities`
- components.css: `@layer components`
- animations.css: `@layer animations`
- vendor-overrides.css: @layer declarations=0 (intentionally unlayered)

**Step 5b: Verify animations.css has @keyframes OUTSIDE @layer**

```bash
# @keyframes must appear before @layer animations block, not inside it
first_keyframe=$(grep -n '@keyframes' .gido/prototypes/_vendor/fde/animations.css | head -1 | cut -d: -f1)
layer_line=$(grep -n '@layer animations' .gido/prototypes/_vendor/fde/animations.css | head -1 | cut -d: -f1)
if [ "$first_keyframe" -lt "$layer_line" ]; then
  echo "PASS: @keyframes (line $first_keyframe) before @layer animations (line $layer_line)"
else
  echo "FAIL: @keyframes (line $first_keyframe) must come before @layer animations (line $layer_line)"
fi
```
Expected: PASS

**Step 6: Verify theme variable completeness (35 required variables)**

```bash
REQUIRED_VARS="primary primary-hover primary-light primary-dark secondary accent surface surface-elevated surface-sunken background text text-secondary text-muted text-inverse border border-strong divider success warning error info success-bg warning-bg error-bg info-bg link link-hover focus-ring placeholder disabled disabled-bg overlay skeleton tooltip-bg tooltip-text"

for f in .gido/prototypes/_vendor/fde/themes/*.css; do
  missing=""
  for v in $REQUIRED_VARS; do
    if ! grep -q "\-\-color-${v}:" "$f"; then
      missing="$missing $v"
    fi
  done
  if [ -z "$missing" ]; then
    echo "$(basename $f): ALL 35 variables present"
  else
    echo "$(basename $f): MISSING:$missing"
  fi
done
```
Expected: All files show "ALL 35 variables present"

**Step 7: Verify components.css uses only defined variables**

```bash
# NOTE: REQUIRED_VARS must be redefined here (may be a separate shell session from Step 6)
REQUIRED_VARS="primary primary-hover primary-light primary-dark secondary accent surface surface-elevated surface-sunken background text text-secondary text-muted text-inverse border border-strong divider success warning error info success-bg warning-bg error-bg info-bg link link-hover focus-ring placeholder disabled disabled-bg overlay skeleton tooltip-bg tooltip-text"

echo "=== Variables used in components.css but not in theme contract ==="
grep -oP 'var\(--color-[\w-]+\)' .gido/prototypes/_vendor/fde/components.css | \
  sed 's/var(--color-//;s/)//' | sort -u | while read v; do
    echo "$REQUIRED_VARS" | tr ' ' '\n' | grep -qx "$v" || echo "UNDEFINED: --color-$v"
  done
echo "(If no output above, all variables are covered)"
```

**Step 8: Verify WCAG contrast ratios for critical color pairs**

각 팔레트의 다크모드에서 핵심 색상 대비를 수동 검증한다. 특히 primary-on-background, text-on-surface 조합에 주의:

```bash
echo "=== Dark mode contrast risk check ==="
echo "Check these pairs in each theme file's [data-theme=dark] block:"
echo "  1. --color-text vs --color-background (WCAG AA ≥ 4.5:1)"
echo "  2. --color-primary vs --color-background (WCAG AA ≥ 3:1 for large text)"
echo "  3. --color-success vs --color-surface (특히 fresh-green 팔레트)"
echo "  4. --color-warning vs --color-surface (특히 warm-sunset 팔레트)"
echo ""
echo "Use: https://webaim.org/resources/contrastchecker/ or DevTools contrast ratio"
echo "Fix any pair below AA threshold before proceeding."
```

**주의 팔레트**: fresh-green(success≈primary), warm-sunset(warning≈primary), solid-green(success≈primary)에서 status 색상과 primary 색상의 시각적 구분이 충분한지 확인.

**Step 9: Open test.html in browser**

Visually verify (모든 9개 팔레트 + 다크모드 순회):
- [ ] All component categories render correctly
- [ ] Dark mode toggle works (no FOUC on reload)
- [ ] All components switch to dark theme
- [ ] Vendor override styles apply (Tabulator row hover uses theme colors)
- [ ] Animations play correctly
- [ ] Responsive breakpoints work
- [ ] Toggle button appears even without topbar (fallback positioning)
- [ ] 각 팔레트에서 primary와 status 색상이 시각적으로 구분됨

**Step 10: Final commit**

```bash
git add -A
git commit -m "feat(fde): complete FDE CSS framework v1.0 - 9 palettes, @layer cascade, dark mode"
```

---

## Execution Notes

### Parallelizable Tasks (with explicit dependencies)

| Batch | 선행 Batch | Tasks | Rationale |
|-------|-----------|-------|-----------|
| Batch 1 | - | Task 1 (reset + @layer order) | Foundation, must go first |
| Batch 2 | Batch 1 | Task 2 (tokens), Task 3 (typography) | Independent of each other |
| Batch 3 | Batch 1 | Task 4 (utilities), Task 7 (animations), Task 8 (vendor-overrides) | All independent |
| Batch 4 | Batch 1 | Task 5 (components pt1, valid CSS with sentinel) | Large, needs focus |
| Batch 5 | **Batch 4** | Task 6 (components pt2, closes @layer) | Must append to Task 5's open block |
| Batch 6 | Batch 1 | Task 9 (9 themes), Task 10 (dark-mode.js) | Independent; Task 9 can split 3x3 |
| Batch 7 | **Batch 2-6 all** | Task 11 (test page) | Needs all CSS/JS files |
| Batch 8 | - | Task 12-16 (doc updates) | Independent of CSS creation |
| Batch 9 | **Batch 7+8** | Task 17 (verification) | Must be last |

**IMPORTANT:** Batch 5 MUST wait for Batch 4. Task 6 inserts content before Task 5's `/* TASK6_APPEND_BEFORE_THIS */` sentinel. Running them in parallel will corrupt components.css.

### Rev.3 Changes Applied (vs Rev.2)

| Change | What | Why |
|--------|------|-----|
| R3-C1 | vendor-overrides.css unlayered (no @layer) | Unlayered CSS > all @layer; vendor CSS is unlayered |
| R3-C2 | Task 5/6 open @layer strategy | Prevents Part 2 falling outside @layer |
| R3-H1 | Task 17 Step 5 regex `[\w-]+` | Catches `vendor-overrides` with hyphen |
| R3-H2 | Task 12/13 content-pattern based (not line numbers) | Prevents shift errors from sequential edits |
| R3-H3 | Task 12 replaces entire _vendor section | Prevents legacy HTML template remnants |
| R3-H4 | Task 13 updates frontmatter options + examples | Removes --variant/--all/--offline |
| R3-H5 | Batch table has explicit 선행 Batch column | Prevents parallel execution errors |
| R3-M1 | Task 14 updates brainstorm output template | Removes --variant/--all references |
| R3-M2 | Task 15 specifies color-* row removal only | Non-color tokens remain |
| R3-M4 | Task 17 Step 7 checks undefined variables | Catches components using non-theme vars |
| R3-L1 | File count 18 (not 19) | themes dir excluded from find -type f |
| R3-L2 | grep `^\s*\.` for @layer-indented classes | Matches indented selectors |
| R3-L3 | dark-mode.js fallback fixed positioning | Toggle works without header element |

### Rev.4 Changes Applied (vs Rev.3)

| Change | What | Why |
|--------|------|-----|
| R4-C1 | vendor-overrides.css all customizable props use var() | Agents can override via layout.css :root redefinition |
| R4-C2 | Task 5/6 sentinel split (TASK6_APPEND_BEFORE_THIS) | Valid CSS at all times; prevents LLM auto-close risk |
| R4-H2 | z-index 900 + data-toggle-position attribute | Intentionally above --z-toast (800); fallback toggle must remain always accessible; customizable position |
| R4-H3 | Task 17 Step 8 WCAG contrast check | Catches dark mode contrast failures in 9 palettes |
| R4-H4 | test.html palette switcher dropdown | Enables all 9 palettes verification without HTML editing |
| R4-M1 | Transition presets in utilities only | Prevents duplicate class definitions across @layers |
| R4-M3 | Status color differentiation guideline | Prevents primary≈status color collision in themed palettes |
| R4-M4 | CSS에서 _vendor 직접 참조 금지 원칙 | Prevents relative path depth mismatch errors |
| R4-M5 | @keyframes outside @layer in design doc §6 | Documents the implementation decision in design spec |
| R4-N1 | FOUC inline script CSP limitation documented | Acknowledged for CSP-strict environments |
| R4-H5 | test.html head에 id="theme-link" 직접 삽입 | palette switcher onchange 연결 |
| R4-H6 | Task 5/6 sentinel grep -c + exit 1 강제 | sentinel 단일성 보장 |
| R4-H7 | removeAttribute + removeItem 방식 | data-theme 속성 잔류 방지 |
| R4-H8 | ApexCharts !important 인라인 주석 + 예외 규칙 | vendor inline style 대응 명시 |
| R4-M6 | BEM base+variant 필수 규칙 (설계 §11 + impl Task 5) | reset.css border:none 충돌 방지 |
| R4-M7 | Rev 테이블 R3-/R4- 접두사 분리 | 감사 추적 ID 충돌 해소 |

### Rev.5 Changes Applied (vs Rev.4)

| Change | What | Why |
|--------|------|-----|
| R5-C1 | design.md §2.1 탈출구 괄호 표현 수정 | "(custom이 theme보다 후순위)"가 "우선순위 낮음"으로 오독될 수 있음. "나중에 선언된 layer이므로 우선순위 높다"로 명확화 |
| R5-H1 | design.md Decisions Log D22 추가 | dark-mode.js fallback z-index 900 결정이 design.md에 누락되었음. impl.md R4-H2는 있었으나 설계 문서에는 없었음 |
| R5-H2 | design.md Status Rev.4 → Rev.5 갱신 | 7차 수정 이후 문서 본문이 변경되었으나 Status 라인이 Rev.4로 고정되어 있어 버전 불일치 |
| R5-M1 | impl.md Rev.5 블록 신설 | 7차 수정(Task 6 Edit escape 패턴, grep 정규식 5건, utilities 스니펫, animations 검증, vendor-overrides WARNING)이 본문에는 반영되었으나 감사 추적 테이블에 누락 |
| R5-M2 | (7차 본문 수정 목록) Task 6 Edit tool multi-line escape 패턴 명시 | LLM이 \n 이스케이프를 사용하여 단일 old_string 매칭 실패하는 패턴 방지 |
| R5-M3 | (7차 본문 수정 목록) Task 4 grep -cP, Task 7 grep -cP 정규식 수정 | BRE grep이 \. 패턴을 잘못 해석하는 문제; -P 플래그로 Perl regex 사용 |
| R5-M4 | (7차 본문 수정 목록) utilities.css 스니펫 transition 클래스 추가 | transition-colors/transform/shadow 클래스가 스니펫에 누락되어 있었음 |
| R5-M5 | (7차 본문 수정 목록) animations.css Step 2 @keyframes-outside-@layer 검증 추가 | keyframes가 @layer 안에 있으면 scope 문제 발생; 위치 검증 필요 |
| R5-M6 | (7차 본문 수정 목록) vendor-overrides.css WARNING 인라인 폴백 원칙 명시 | :root에 기본값 선언 시 unlayered 우선순위로 에이전트 재정의 무시됨 |

### Estimated Total

- ~3200 lines CSS
- ~30 lines JS
- ~200 lines test HTML
- ~4 skill/agent doc updates
- 17 commits
