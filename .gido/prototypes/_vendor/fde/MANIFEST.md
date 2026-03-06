# FDE CSS Framework - MANIFEST

Version: 1.0.0
Last Updated: 2026-03-06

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
| 3 | --color-primary-subtle | Primary tinted background |
| 4 | --color-secondary | Secondary brand color |
| 5 | --color-secondary-hover | Secondary hover state |
| 6 | --color-accent | Accent/highlight color |
| 7 | --color-background | Page background |
| 8 | --color-surface | Card/panel surface |
| 9 | --color-surface-elevated | Elevated surface (modal, dropdown) |
| 10 | --color-surface-sunken | Sunken surface (well, inset) |
| 11 | --color-text | Primary text |
| 12 | --color-text-secondary | Secondary text |
| 13 | --color-text-muted | Muted/disabled text |
| 14 | --color-text-inverse | Text on dark/colored backgrounds |
| 15 | --color-text-on-primary | Text on primary color |
| 16 | --color-border | Default border |
| 17 | --color-border-strong | Emphasized border |
| 18 | --color-border-subtle | Subtle border |
| 19 | --color-link | Link color |
| 20 | --color-link-hover | Link hover state |
| 21 | --color-success | Success state |
| 22 | --color-success-subtle | Success background |
| 23 | --color-warning | Warning state |
| 24 | --color-warning-subtle | Warning background |
| 25 | --color-error | Error state |
| 26 | --color-error-subtle | Error background |
| 27 | --color-info | Info state |
| 28 | --color-info-subtle | Info background |
| 29 | --color-focus-ring | Focus ring color |
| 30 | --color-overlay | Overlay/backdrop |
| 31 | --color-skeleton | Skeleton loading |
| 32 | --color-scrollbar | Scrollbar thumb |
| 33 | --color-divider | Divider line |
| 34 | --color-highlight | Text highlight/selection |
| 35 | --color-badge-bg | Default badge background |
