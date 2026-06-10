---
name: svg
description: Create dashboard-specific SVG graphics for the GIDO web UI. Covers gauges, donut charts, sparklines, status indicators, flow diagrams, favicons, and animated visualizations using hand-crafted SVG compatible with React + Tailwind. Invoke when creating or modifying any SVG element in the dashboard.
---

# Dashboard SVG Skill

Create hand-crafted SVG graphics for the GIDO operational console dashboard.

## When to Use

- Creating gauge/circular progress indicators
- Building donut/pie charts for distribution data
- Designing sparkline mini-charts for KPI cards
- Making status indicator icons (dot, ring, pulse)
- Building flow diagrams with animated arrows
- Creating favicon SVGs for prototype projects
- Designing decorative dashboard elements (wave backgrounds, glow effects)
- Any inline SVG within React components

## Design System

### Color Palette (CSS Variables)

Always use CSS variables for theming. Never hardcode colors in dashboard SVGs.

```svg
<!-- Fills & Strokes -->
fill="var(--brand-primary)"          <!-- #147CFF blue -->
fill="var(--brand-accent)"           <!-- #12D7FF cyan -->
fill="var(--status-success)"         <!-- #00D084 green -->
fill="var(--status-warning)"         <!-- #F5A400 amber -->
fill="var(--status-danger)"          <!-- #FF3B30 red -->
fill="var(--status-info)"            <!-- #1E8BFF blue -->

<!-- Text -->
fill="var(--text-primary)"           <!-- #F4F8FF -->
fill="var(--text-secondary)"         <!-- #A9B8C9 -->
fill="var(--text-muted)"             <!-- #6F8297 -->

<!-- Backgrounds -->
fill="var(--bg-base)"                <!-- card bg -->
fill="var(--bg-inset)"               <!-- inset panel bg -->
stroke="var(--border-default)"       <!-- panel borders -->
stroke="var(--border-subtle)"        <!-- track/ghost strokes -->
```

### Hardcoded Colors (Special Cases)

Only for SVG-specific effects that cannot use CSS variables:

| Role | Hex | Usage |
|------|-----|-------|
| Glow purple | `#a855f7` | feColorMatrix, filter effects |
| Glow blue | `#38bdf8` | Gradient stops, glow effects |
| Glow green | `#22c55e` | Gradient stops, glow effects |
| Trend up | `#22c55e` | Sparkline improving |
| Trend down | `#ef4444` | Sparkline declining |
| Trend flat | `#6b7280` | Sparkline stable |

### Sizing Convention

| Element | viewBox | Rendered Size |
|---------|---------|---------------|
| Circular gauge | `0 0 36 36` | `w-24 h-24` (96px) |
| Small metric gauge | custom radius | `w-12 h-12` (48px) |
| Sparkline | `0 0 100 30` | full-width x 24px |
| Flow diagram | custom | responsive, `max-w-[920px]` |
| Favicon | `0 0 32 32` or `0 0 64 64` | 32px / 64px |

### Stroke Weights

| Element | strokeWidth |
|---------|-------------|
| Gauge track | 3.5-4 |
| Gauge progress arc | 3.5-4 |
| Sparkline | 2 |
| Flow arrow | 4 |
| Tree connector | 1.5 |
| Icon stroke | 2 |
| Favicon detail | 2-3 |

---

## Component Patterns

### 1. Circular Progress / Gauge

Two-circle technique: background track + foreground progress arc.

```tsx
interface GaugeProps {
  value: number;          // 0-100
  size?: number;          // default 120
  strokeWidth?: number;   // default 8
}

function SvgGauge({ value, size = 120, strokeWidth = 8 }: GaugeProps) {
  const radius = (size - strokeWidth) / 2;
  const circumference = 2 * Math.PI * radius;
  const offset = circumference - (value / 100) * circumference;

  const color = value > 66 ? 'var(--status-success)'
    : value > 33 ? 'var(--status-warning)'
    : 'var(--status-danger)';

  return (
    <svg width={size} height={size} viewBox={`0 0 ${size} ${size}`}>
      {/* Track */}
      <circle
        cx={size / 2} cy={size / 2} r={radius}
        fill="none"
        stroke="var(--border-subtle)"
        strokeWidth={strokeWidth}
      />
      {/* Progress arc */}
      <circle
        cx={size / 2} cy={size / 2} r={radius}
        fill="none"
        stroke={color}
        strokeWidth={strokeWidth}
        strokeDasharray={circumference}
        strokeDashoffset={offset}
        strokeLinecap="round"
        transform={`rotate(-90 ${size / 2} ${size / 2})`}
        style={{ transition: 'stroke-dashoffset 0.5s ease' }}
      />
      {/* Center label */}
      <text
        x={size / 2} y={size / 2}
        textAnchor="middle" dominantBaseline="central"
        fill="var(--text-primary)"
        fontSize={size * 0.22}
        fontWeight="700"
      >
        {value}%
      </text>
    </svg>
  );
}
```

### 2. Donut Chart (Multi-Segment)

Stacked circles with cumulative strokeDashoffset. Start at top (rotate -90deg).

```tsx
interface DonutSegment {
  label: string;
  value: number;
  color: string;  // CSS variable
}

function SvgDonut({ segments, total }: { segments: DonutSegment[]; total: number }) {
  const radius = 15.91549;  // C = 100 for easy percentage math
  const circumference = 2 * Math.PI * radius;
  let cumulativeOffset = 25;  // Start at top (25% of circumference)

  return (
    <svg viewBox="0 0 36 36" className="w-24 h-24">
      {segments.map((seg, i) => {
        const segmentLength = (seg.value / total) * 100;
        const offset = cumulativeOffset;
        cumulativeOffset -= segmentLength;

        return (
          <circle
            key={i}
            cx="18" cy="18" r={radius}
            fill="none"
            stroke={seg.color}
            strokeWidth={3.5}
            strokeDasharray={`${segmentLength} ${100 - segmentLength}`}
            strokeDashoffset={offset}
            style={{ transition: 'stroke-dashoffset 0.3s ease' }}
          />
        );
      })}
      {/* Center total */}
      <text x="18" y="16" textAnchor="middle" fill="var(--text-primary)"
            fontSize="8" fontWeight="700">{total}</text>
      <text x="18" y="22" textAnchor="middle" fill="var(--text-muted)"
            fontSize="4.5">items</text>
    </svg>
  );
}
```

### 3. Sparkline

Polyline with computed points. Use `preserveAspectRatio="none"` to stretch.

```tsx
function SvgSparkline({
  data,
  color = 'var(--brand-primary)',
  height = 24,
}: {
  data: number[];
  color?: string;
  height?: number;
}) {
  const max = Math.max(...data);
  const min = Math.min(...data);
  const range = max - min || 1;

  const points = data
    .map((v, i) => {
      const x = (i / (data.length - 1)) * 100;
      const y = 30 - ((v - min) / range) * 28;  // 1px padding top/bottom
      return `${x},${y}`;
    })
    .join(' ');

  return (
    <svg
      viewBox="0 0 100 30"
      preserveAspectRatio="none"
      className="w-full"
      style={{ height }}
    >
      <polyline
        points={points}
        fill="none"
        stroke={color}
        strokeWidth="2"
        strokeLinejoin="round"
      />
    </svg>
  );
}
```

### 4. Status Dot / Pulse Indicator

Simple animated status indicator for live states.

```tsx
function SvgStatusPulse({ color, size = 8 }: { color: string; size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 8 8">
      <circle cx="4" cy="4" r="4" fill={color} opacity="0.3">
        <animate attributeName="r" values="3;4;3" dur="2s" repeatCount="indefinite" />
        <animate attributeName="opacity" values="0.3;0.15;0.3" dur="2s" repeatCount="indefinite" />
      </circle>
      <circle cx="4" cy="4" r="3" fill={color} />
    </svg>
  );
}
```

### 5. Animated Flow Arrow

For flow diagrams, using SVG markers and CSS keyframe animation.

```tsx
function SvgFlowArrow({
  path,
  gradientId,
  markerId,
  gradientStops,
  markerColor,
  animated = true,
}: {
  path: string;
  gradientId: string;
  markerId: string;
  gradientStops: { offset: string; color: string }[];
  markerColor: string;
  animated?: boolean;
}) {
  return (
    <>
      <defs>
        <linearGradient id={gradientId} gradientUnits="userSpaceOnUse"
          x1="0" y1="0" x2="100" y2="0">
          {gradientStops.map((s, i) => (
            <stop key={i} offset={s.offset} stopColor={s.color} />
          ))}
        </linearGradient>
        <marker id={markerId} viewBox="0 0 10 10" refX="8" refY="5"
          markerWidth="7" markerHeight="7" orient="auto-start-reverse">
          <path d="M 0 0 L 10 5 L 0 10 z" fill={markerColor} />
        </marker>
      </defs>
      <path
        d={path}
        fill="none"
        stroke={`url(#${gradientId})`}
        strokeWidth="4"
        strokeLinecap="round"
        strokeDasharray="9 11"
        markerEnd={`url(#${markerId})`}
        className={animated ? 'flow-path-animated' : undefined}
      />
    </>
  );
}
```

CSS animation for flow paths (add in component or global CSS):

```css
@keyframes flow-dash {
  from { stroke-dashoffset: 20; }
  to { stroke-dashoffset: 0; }
}
.flow-path-animated {
  animation: flow-dash 1.7s linear infinite;
}
```

### 6. Glow Filter

For futuristic dark-theme effects (used in Sponte loop diagram).

```tsx
function SvgGlowFilter({
  id,
  color,
}: {
  id: string;
  color: [number, number, number]; // R, G, B 0-1
}) {
  const [r, g, b] = color;
  const matrix = [
    r, 0, 0, 0, 0,
    0, g, 0, 0, 0,
    0, 0, b, 0, 0,
    0, 0, 0, 0.8, 0,
  ].join(' ');

  return (
    <filter id={id} x="-70%" y="-70%" width="240%" height="240%">
      <feGaussianBlur stdDeviation="10" result="blur" />
      <feColorMatrix in="blur" type="matrix" values={matrix} />
      <feMerge>
        <feMergeNode />
        <feMergeNode in="SourceGraphic" />
      </feMerge>
    </filter>
  );
}
```

### 7. Favicon Generator

For prototype projects. Rounded rect background + simple icon.

```tsx
interface FaviconConfig {
  size?: 32 | 64;
  bgColor: string;
  rx?: number;
  children: React.ReactNode;
}

function SvgFavicon({ size = 32, bgColor, rx = 6, children }: FaviconConfig) {
  return (
    <svg viewBox={`0 0 ${size} ${size}`} xmlns="http://www.w3.org/2000/svg">
      <rect width={size} height={size} rx={rx} fill={bgColor} />
      {children}
    </svg>
  );
}
```

Common favicon patterns:

```tsx
// Letter icon
<SvgFavicon bgColor="#0f172a">
  <text x="16" y="20" textAnchor="middle" fill="#38bdf8"
        fontSize="18" fontWeight="700">K</text>
</SvgFavicon>

// Chart/trend icon
<SvgFavicon bgColor="#0f172a" rx={12}>
  <path d="M 12 44 L 24 28 L 36 34 L 52 16" fill="none"
        stroke="#38bdf8" strokeWidth="2.5" strokeLinecap="round" />
  <circle cx="12" cy="44" r="3" fill="#22c55e" />
  <circle cx="52" cy="16" r="3" fill="#f59e0b" />
</SvgFavicon>

// Shield/health icon
<SvgFavicon bgColor="#0f172a">
  <path d="M 16 8 L 28 14 L 28 24 C 28 32 16 36 16 36 C 16 36 4 32 4 24 L 4 14 Z"
        fill="none" stroke="#38bdf8" strokeWidth="2" strokeLinejoin="round" />
  <line x1="16" y1="18" x2="16" y2="26" stroke="#f87171" strokeWidth="2.5" strokeLinecap="round" />
  <circle cx="16" cy="30" r="1.5" fill="#f87171" />
</SvgFavicon>
```

---

## Animation Guide

### SMIL (Self-Contained SVGs)

Use SMIL when SVG loads via `<img>` or CSS background (no CSS/JS access).

```svg
<!-- Pulse -->
<circle cx="50" cy="50" r="20" fill="#38bdf8">
  <animate attributeName="r" values="20;24;20" dur="2s"
           calcMode="spline" keySplines="0.4 0 0.6 1;0.4 0 0.6 1"
           repeatCount="indefinite" />
  <animate attributeName="opacity" values="1;0.6;1" dur="2s"
           calcMode="spline" keySplines="0.4 0 0.6 1;0.4 0 0.6 1"
           repeatCount="indefinite" />
</circle>

<!-- Draw stroke -->
<path d="M 10 80 C 40 10, 65 10, 95 80" fill="none" stroke="#38bdf8" strokeWidth="2">
  <animate attributeName="stroke-dashoffset" from="200" to="0"
           dur="1.5s" fill="freeze" />
</path>

<!-- Gradient color shift -->
<linearGradient id="shift" x1="0%" y1="0%" x2="100%" y2="0%">
  <stop offset="0%">
    <animate attributeName="stop-color"
             values="#a855f7;#38bdf8;#22c55e;#a855f7"
             dur="4s" repeatCount="indefinite" />
  </stop>
</linearGradient>
```

### CSS Animations (Inline SVGs in React)

Use CSS animations when SVG is part of the React component tree.

```tsx
// In component:
<style>{`
  @keyframes pulse-ring {
    0%, 100% { opacity: 0.78; stroke-width: 2; }
    50% { opacity: 1; stroke-width: 4; }
  }
  .node-ring { animation: pulse-ring 2.4s ease-in-out infinite; }
`}</style>

// Prefer prefers-reduced-motion:
<style>{`
  @media (prefers-reduced-motion: reduce) {
    .node-ring, .flow-path { animation: none !important; }
  }
`}</style>
```

### Animation Timing Guide

| Effect | Duration | Easing | Notes |
|--------|----------|--------|-------|
| Pulse/breathe | 2-2.4s | ease-in-out | Subtle size change |
| Flow dash | 1.7s | linear | Continuous loop |
| Progress fill | 0.3-0.5s | ease | On value change |
| Stroke draw | 0.6-1.5s | ease | One-shot, fill="freeze" |
| Color shift | 3-5s | linear | Gradient cycling |

---

## React Integration Rules

1. **Always inline SVG** -- no `<img src="data:...">` for dashboard elements. Inline gives CSS variable access and animation control.

2. **Use `viewBox`, never hardcode `width`/`height`** on the SVG element. Let the container size it via Tailwind classes.

3. **CSS variables for all colors** -- ensures theme compatibility (light/dark mode).

4. **Accessibility** -- add `role="img"` and `<title>`/`<desc>` elements:
   ```tsx
   <svg viewBox="0 0 36 36" role="img" aria-labelledby="gauge-title">
     <title id="gauge-title">Compliance rate: 87%</title>
     ...
   </svg>
   ```

5. **`transform-origin`** -- SVG transforms default to (0,0). For centered transforms, use explicit coordinates:
   ```tsx
   transform={`rotate(-90 ${cx} ${cy})`}
   ```

6. **No external SVG libraries** -- the project uses hand-crafted SVGs. Do not introduce SVG.js, D3, or similar for simple dashboard graphics. Lucide React is the only approved icon library.

7. **Animation performance** -- only animate `transform` and `opacity` for GPU compositing. Avoid animating `d`, `points`, or layout attributes on complex SVGs.

---

## SVG Path Quick Reference

| Command | Purpose | Example |
|---------|---------|---------|
| `M x y` | Move to | `M 10 80` |
| `L x y` | Line to | `L 90 20` |
| `H x` | Horizontal line | `H 50` |
| `V y` | Vertical line | `V 30` |
| `C x1 y1, x2 y2, x y` | Cubic bezier | `C 40 10, 65 10, 95 80` |
| `S x2 y2, x y` | Smooth cubic | `S 150 150, 180 80` |
| `Q x1 y1, x y` | Quadratic bezier | `Q 50 10, 90 30` |
| `A rx ry rot large sweep x y` | Arc | `A 20 20 0 0 1 50 30` |
| `Z` | Close path | `Z` |

**Rule**: Uppercase = absolute, lowercase = relative.

For stroke-dasharray animations, get exact path length in JS:
```tsx
const pathRef = useRef<SVGPathElement>(null);
const length = pathRef.current?.getTotalLength() ?? 0;
```

---

## Checklist

Before submitting a dashboard SVG:

- [ ] Colors use CSS variables (not hardcoded hex)
- [ ] `viewBox` set, no hardcoded width/height
- [ ] `role="img"` and `<title>` for accessibility
- [ ] Animations respect `prefers-reduced-motion`
- [ ] Tailwind classes for sizing (w-24 h-24, etc.)
- [ ] `strokeLinecap="round"` on animated paths
- [ ] `style={{ transition: '...' }}` on dynamic stroke-dashoffset
- [ ] No external SVG libraries introduced
- [ ] Tested in both light and dark themes
