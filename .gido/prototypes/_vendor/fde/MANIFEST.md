# FDE CSS Framework - MANIFEST

Version: 1.1.0
Last Updated: 2026-03-07

## File Inventory

| File | Layer | Purpose | Lines |
|------|-------|---------|-------|
| reset.css | @layer reset | Browser normalization + layer order declaration | ~50 |
| tokens.css | @layer tokens | Spacing, radius, shadow, z-index, transition tokens + dark overrides | ~100 |
| typography.css | @layer typography | Font scale, weight, line-height, text utilities | ~80 |
| utilities.css | @layer utilities | Tailwind-lite utility classes (flex, gap, padding, margin, display, etc.) | ~400 |
| components.css | @layer components | ~120 BEM-lite components (btn, card, badge, form, table, nav, modal, etc.) | ~900 |
| animations.css | @layer animations | 18 @keyframes + animate-* classes + stagger rules | ~150 |
| vendor-overrides.css | (unlayered) | Tabulator, Flatpickr, SweetAlert2, Tom Select, Notyf, ApexCharts, Driver.js | ~300 |
| dark-mode.js | N/A | Toggle button UI (FOUC prevention is inline script in HTML) | ~40 |
| test.html | N/A | Visual test page with all components + palette switcher | ~400 |

## Theme Palettes (themes/*.css)

All themes use `@layer theme` and provide 35 semantic color variables + `[data-theme="dark"]` block.

| File | Palette ID | Korean Name |
|------|-----------|-------------|
| themes/sky-blue.css | sky-blue | 스카이블루 |
| themes/fresh-green.css | fresh-green | 프레시그린 |
| themes/warm-sunset.css | warm-sunset | 웜선셋 |
| themes/cool-indigo.css | cool-indigo | 쿨인디고 |
| themes/vivid-purple.css | vivid-purple | 비비드퍼플 |
| themes/mono-slate.css | mono-slate | 모노슬레이트 |
| themes/clean-mint.css | clean-mint | 클린민트 |
| themes/deep-navy.css | deep-navy | 딥네이비 |
| themes/solid-green.css | solid-green | 솔리드그린 |

## CSS Layer Order

```
@layer reset, tokens, typography, utilities, components, animations, theme, custom;
```

- Layers 1-6: Framework (do not modify)
- Layer 7 (theme): Selected palette file
- Layer 8 (custom): Prototype-specific overrides in layout.css / pages.css
- Unlayered: vendor-overrides.css (highest priority)

## Usage in Prototypes

```html
<!-- Framework (fixed order) -->
<link rel="stylesheet" href="../../_vendor/fde/reset.css">
<link rel="stylesheet" href="../../_vendor/fde/tokens.css">
<link rel="stylesheet" href="../../_vendor/fde/typography.css">
<link rel="stylesheet" href="../../_vendor/fde/utilities.css">
<link rel="stylesheet" href="../../_vendor/fde/components.css">
<link rel="stylesheet" href="../../_vendor/fde/animations.css">

<!-- Theme palette (choose 1) -->
<link rel="stylesheet" href="../../_vendor/fde/themes/cool-indigo.css">

<!-- Vendor overrides (optional, only if using 3rd-party libs) -->
<!-- <link rel="stylesheet" href="../../_vendor/fde/vendor-overrides.css"> -->

<!-- Prototype-specific (only these are newly written per prototype) -->
<link rel="stylesheet" href="./css/layout.css">
<link rel="stylesheet" href="./css/pages.css">

<!-- FOUC prevention (inline in <head>) -->
<script>
  (function(){var t=localStorage.getItem('fde-theme');if(t==='dark')document.documentElement.setAttribute('data-theme','dark')})();
</script>

<!-- Dark mode toggle (end of <body>) -->
<script src="../../_vendor/fde/dark-mode.js"></script>
```

## 35 Required Semantic Color Variables

Every theme file MUST define all 35 variables in both `:root` (light) and `[data-theme="dark"]` blocks:

| # | Variable | Purpose |
|---|----------|---------|
| 1 | --color-primary | Primary brand color |
| 2 | --color-primary-hover | Primary hover state |
| 3 | --color-primary-light | Primary tinted background |
| 4 | --color-primary-dark | Primary darker shade |
| 5 | --color-secondary | Secondary brand color |
| 6 | --color-accent | Accent/highlight color |
| 7 | --color-surface | Card/panel surface |
| 8 | --color-surface-elevated | Elevated surface (modal, dropdown) |
| 9 | --color-surface-sunken | Sunken surface (well, inset) |
| 10 | --color-background | Page background |
| 11 | --color-text | Primary text |
| 12 | --color-text-secondary | Secondary text |
| 13 | --color-text-muted | Muted/disabled text |
| 14 | --color-text-inverse | Text on dark/colored backgrounds |
| 15 | --color-border | Default border |
| 16 | --color-border-strong | Emphasized border |
| 17 | --color-divider | Divider line |
| 18 | --color-success | Success state |
| 19 | --color-warning | Warning state |
| 20 | --color-error | Error state |
| 21 | --color-info | Info state |
| 22 | --color-success-bg | Success background |
| 23 | --color-warning-bg | Warning background |
| 24 | --color-error-bg | Error background |
| 25 | --color-info-bg | Info background |
| 26 | --color-link | Link color |
| 27 | --color-link-hover | Link hover state |
| 28 | --color-focus-ring | Focus ring color |
| 29 | --color-placeholder | Input placeholder color |
| 30 | --color-disabled | Disabled text color |
| 31 | --color-disabled-bg | Disabled background |
| 32 | --color-overlay | Overlay/backdrop |
| 33 | --color-skeleton | Skeleton loading |
| 34 | --color-tooltip-bg | Tooltip background |
| 35 | --color-tooltip-text | Tooltip text color |

## Changelog (v1.1.0)

### Fixed
- **Sidebar `position: fixed` → flex-flow**: `.sidebar` no longer uses `position: fixed; top: 0; left: 0;`. Changed to `flex-shrink: 0` + `min-width` so the sidebar participates in the parent flex layout (`.body-area { display: flex }`). This prevents the main content from rendering underneath the sidebar.

### Added
- **Slideover component**: New `.slideover`, `.slideover-backdrop`, `.slideover__header`, `.slideover__title`, `.slideover__body` components in `components.css`. Uses `transform: translateX(100%)` → `translateX(0)` on `.open` with cubic-bezier transition. Backdrop uses `opacity`/`visibility` transition.

### Documented
- **Tippy.js + Popper v2 incompatibility warning** in `vendor-overrides.css`: `tippy.umd.min.js` expects Popper v1 API and crashes with Popper v2 UMD build (`Cannot read properties of undefined (reading 'applyStyles')`). Recommended pattern: try-catch with fallback to native `title` attributes.

## Known Issues

| Issue | Workaround |
|-------|------------|
| Tippy.js UMD + Popper.js v2 crash | Do NOT include both scripts. Use `initTooltips()` with try-catch fallback (see vendor-overrides.css) |
| CountUp.js v2 API | Use `new countUp.CountUp(target, endVal, options)` — NOT v1 syntax `new CountUp(target, start, end, decimals, duration)` |
