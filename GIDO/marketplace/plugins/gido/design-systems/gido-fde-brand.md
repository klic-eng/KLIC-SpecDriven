# Design System: GIDO FDE Native

## 1. Visual Theme & Atmosphere

GIDO FDE Native는 **프로젝트 분류 기반自适应 UI 설계 시스템**입니다. 브랜드的外观 우선이 아닌, **서비스 유형 × 시연 대상 × 사용 환경**에 따른 최적의 UX 전략을 생성합니다. 외부 브랜드 템플릿(awesome-design-md)이 "이 브랜드 따라 만들어줘"라면, FDE Native는 "이 프로젝트에 가장 효과적인 UX 전략을 설계해줘"입니다.

### 트랙별 페르소나

| 트랙 | 성격 | 톤앤매너 | 다크/라이트 | 핵심 가치 |
|------|------|---------|-----------|---------|
| **Efficiency Engine** | 정밀, 효율, 데이터 밀도 높음 | 깔끔하고 기능적 | **다크 선호** | 작업 완료 속도 |
| **Public Standard** | 접근성, 신뢰, 명확한 정보 계층 | 따뜻하고 친절 | **라이트 선호** | 오해 없는 소통 |
| **High-Trust Domain** | 권위, 전문성, 보안감 | 절제되고 엄숙 | 중립 또는 다크 | 위험 최소화 |

### 레시피별 UX 페르소나

| 레시피 | 인터랙션 밀도 | 정보 밀도 | 시선 흐름 | 대표 팔레트 |
|--------|------------|---------|---------|-----------|
| admin | 低 | **高** | 좌→우, 사이드바 탐색 | deep-navy, mono-slate |
| landing | **高** | 中 | 상→하, 풀블리드 히어로 | vivid-purple, warm-sunset |
| portfolio | 中 | 中 | 좌→우, 비주얼 주도 | warm-sunset, cool-indigo |
| kanban | 中 | 中 | 상→하, 보드 그리드 | sky-blue, clean-mint |
| map-dashboard | **高** | **高** |全局→세부, 맵 중심 | deep-navy, cool-indigo |
| data-viz | 中 | **高** | 좌→우, 차트 위주 | cool-indigo, sky-blue |
| presentation | **高** | 低 | 상→하, 슬라이드 리듬 | vivid-purple, warm-sunset |
| monitor | **高** | **高** | 실시간, 상태 변화 주도 | deep-navy, mono-slate |
| interactive | **高** | 中 | 사용자 주도, 애니메이션 | cool-indigo, vivid-purple |
| explore | 中 | 中 | 깊이→广さ, 계층 탐색 | sky-blue, clean-mint |

**트랙 × 레시피 조합 가이드:**
- Efficiency Engine + monitor/map-dashboard/admin = **최적 조합** (관제/데이터 분석)
- Efficiency Engine + landing/presentation = 비권장 (정보 밀도 불일치)
- Public Standard + landing/portfolio/explore = **최적 조합** (소비자/시민 대상)
- High-Trust Domain + admin/data-viz/monitor = **최적 조합** (금융/보안/의료)
- High-Trust Domain + landing = 가능하지만 톤 조절 필요

## 2. Color Palette & Roles

### FDE 네이티브 팔레트 (9종)

| palette-id | 한글명 | HEX | RGB | 추천 트랙 | 주 사용처 |
|-----------|-------|-----|-----|---------|---------|
| sky-blue | 스카이블루 | `#0EA5E9` | rgb(14, 165, 233) | Efficiency Engine | 의료, 교육, 공공 |
| fresh-green | 프레시그린 | `#16A34A` | rgb(22, 163, 74) | Public Standard | 농업, 환경, 소비자 |
| warm-sunset | 웜선셋 | `#EA580C` | rgb(234, 88, 12) | High-Trust Domain | 엔터프라이즈, 프리미엄 |
| cool-indigo | 쿨인디고 | `#4F46E5` | rgb(79, 70, 229) | Efficiency Engine | 기술, SaaS, 개발자 도구 |
| vivid-purple | 비비드퍼플 | `#7C3AED` | rgb(124, 58, 237) | High-Trust Domain | 창작, 엔터프라이즈 |
| mono-slate | 모노슬레이트 | `#475569` | rgb(71, 85, 105) | Efficiency Engine | B2B, 개발자 도구 |
| clean-mint | 클린민트 | `#0D9488` | rgb(13, 148, 136) | Public Standard | 헬스케어, 핀테크 |
| deep-navy | 딥네이비 | `#1E293B` | rgb(30, 41, 59) | Efficiency Engine | 관제, 보안, 모니터링 |
| solid-green | 솔리드그린 | `#15803D` | rgb(21, 128, 61) | Public Standard | 금융, 물류 |

### 팔레트 역할론

```
팔레트의 세 가지 역할:

1. Identity Palette (주 색상)
   - 브랜드/트랙의 정체성
   - CTA, 헤더, 주요 액센트
   - 1개만 사용

2. Functional Palette (기능 색상)
   - 상태 표현 (success, warning, error, info)
   - 차트/그래프 색상
   - 트랙별로 정해진语义

3. Neutral Palette (중립 색상)
   - 배경, 텍스트, 테두리
   - 다크 모드: #0f172a ~ #f8fafc
   - 라이트 모드: #ffffff ~ #1e293b
```

### Functional Color Mapping (트랙별)

| 상태 | Efficiency Engine | Public Standard | High-Trust Domain |
|------|-----------------|-----------------|-------------------|
| Success | `#10b981` (emerald) | `#16a34a` (green) | `#059669` (진한 green) |
| Warning | `#f59e0b` (amber) | `#eab308` (yellow) | `#d97706` (진한 amber) |
| Error | `#ef4444` (red) | `#dc2626` (red) | `#b91c1c` (진한 red) |
| Info | `#3b82f6` (blue) | `#0ea5e9` (sky) | `#2563eb` (진한 blue) |
| Primary Action | cool-indigo | sky-blue | vivid-purple |

### Neutral Palette

**다크 모드 (Efficiency Engine / High-Trust Domain):**
- Background: `#0f172a` (slate-900)
- Surface: `#1e293b` (slate-800)
- Border: `#334155` (slate-700)
- Text Primary: `#f1f5f9` (slate-100)
- Text Secondary: `#94a3b8` (slate-400)
- Text Muted: `#64748b` (slate-500)

**라이트 모드 (Public Standard):**
- Background: `#ffffff`
- Surface: `#f8fafc` (slate-50)
- Border: `#e2e8f0` (slate-200)
- Text Primary: `#0f172a` (slate-900)
- Text Secondary: `#475569` (slate-600)
- Text Muted: `#94a3b8` (slate-400)

## 3. Typography Rules

### Font Family

| 용도 | 추천 폰트 | 폴백 |
|------|---------|------|
| Primary (UI/Body) | Inter | system-ui, -apple-system, sans-serif |
| Monospace (Code/Data) | JetBrains Mono | ui-monospace, SF Mono, monospace |
| Korean Body | Pretendard | Apple SD Gothic Neo, sans-serif |
| Display (Hero/Landing) | 위 platform 따라 다름 | — |

### Hierarchy (General)

| Role | Size | Weight | Line Height | Letter Spacing | 용도 |
|------|------|--------|-------------|----------------|------|
| Display XL | 48-72px | 600-700 | 1.00-1.10 | -0.02em ~ -0.03em | Hero headline |
| Display | 32-40px | 600 | 1.10-1.20 | -0.01em | Section headline |
| Heading 1 | 24-28px | 600 | 1.20-1.30 | 0 | Card title |
| Heading 2 | 18-20px | 500-600 | 1.30-1.40 | 0 | Sub-section |
| Body Large | 16-18px | 400 | 1.50-1.60 | 0 | Introduction |
| Body | 14-16px | 400 | 1.50 | 0 | Standard text |
| Body Small | 13-14px | 400 | 1.40-1.50 | 0 | Secondary text |
| Caption | 12-13px | 400-500 | 1.40 | 0.01em | Metadata |
| Label | 11-12px | 500-600 | 1.30 | 0.02em | Badge, tag |
| Code | 13-14px | 400 | 1.50 | 0 | Inline code |

### 트랙별 타이포그래피 특징

**Efficiency Engine:**
- 더 타이트한 line-height (1.10-1.30)
- 정보 밀도 높음 → 폰트 크기 약간 작게
- Monospace 활용도 높음 (데이터, 상태값)
- Letter-spacing: 약간 타이트

**Public Standard:**
- 여유로운 line-height (1.50-1.70)
- 폰트 크기 약간 큼 (가독성 중시)
- Letter-spacing: 표준 또는 약간 넒은

**High-Trust Domain:**
- 중간 정도 (1.30-1.50)
- 폰트 무게 500-600 위주 (권위)
- Letter-spacing: 표준

## 4. Component Stylings

### Buttons

**Primary Button (CTA)**
```
Background: {{palette-id}} (주 색상)
Text: #ffffff
Padding: 12px 24px (desktop), 10px 20px (mobile)
Radius: 8px
Shadow: none (Efficiency/High-Trust) | soft shadow (Public Standard)

States:
- Hover: 밝기 10% 증가 또는 밑줄
- Active: 밝기 15% 감소
- Disabled: opacity 0.5, cursor not-allowed
- Loading: 텍스트 대신 spinner
```

**Secondary Button**
```
Background: transparent
Text: {{palette-id}}
Border: 1px solid {{palette-id}}
Padding: 12px 24px
Radius: 8px

States:
- Hover: background에 10% palette-id 추가
- Active: background에 20% palette-id 추가
```

**Ghost Button**
```
Background: transparent
Text: {{text-secondary}}
Border: none
Padding: 8px 16px
Radius: 6px

States:
- Hover: background slate-100/800
```

**Pill Button (Admin/Monitor)**
```
Background: {{palette-id}} at 10-20% opacity
Text: {{palette-id}}
Border: 1px solid {{palette-id}} at 30%
Padding: 4px 12px
Radius: 9999px
Font: 12px weight 500
```

### Cards & Containers

**Standard Card**
```
Background: {{surface}}
Border: 1px solid {{border}}
Radius: 12px
Padding: 20-24px

Shadow: none (다크 모드) | 0 1px 3px rgba(0,0,0,0.1) (라이트 모드)
```

**Elevated Card (Landing/Presentation)**
```
Background: {{surface}}
Border: none
Radius: 16px
Padding: 24-32px
Shadow: 0 4px 24px rgba(0,0,0,0.08)
```

**Data Card (Dashboard/Monitor)**
```
Background: {{surface}}
Border: 1px solid {{border}}
Radius: 8px
Padding: 16px
No shadow
Header: 12px label + 24px value
```

**Action Card (Admin/Kanban)**
```
Background: {{surface}}
Border-left: 3px solid {{palette-id}}
Radius: 8px
Padding: 16px
Hover: border-left-width 4px
```

### Inputs & Forms

**Text Input**
```
Background: {{background}}
Text: {{text-primary}}
Border: 1px solid {{border}}
Radius: 8px
Padding: 10px 14px
Font: 14px

Focus: border-color {{palette-id}}, ring 2px {{palette-id}} at 30%

Placeholder: {{text-muted}}
```

**Select/Dropdown**
```
Appearance: 기본 select 스타일 숨김
Background: {{surface}}
Border: 1px solid {{border}}
Radius: 8px
Padding: 10px 36px 10px 14px (화살표 공간)
Arrow: chevron-down 아이콘
```

**Search Input**
```
Background: {{surface}}
Border: 1px solid {{border}}
Radius: 9999px (pill shape)
Padding: 8px 16px 8px 36px (아이콘 공간)
Icon: magnifier, {{text-muted}}
```

### Navigation

**Top Navigation (Landing/Presentation)**
```
Height: 64px
Background: transparent (hero) → {{surface}} (scroll 후)
Border-bottom: 1px solid {{border}} (scroll 후)
Logo: 좌측
Links: 중앙 또는 우측, 14px weight 500
CTA: 우측, primary button

Mobile: hamburger → slide-out drawer
```

**Sidebar Navigation (Admin/Monitor/Dashboard)**
```
Width: 240px (expanded), 64px (collapsed)
Background: {{surface}}
Border-right: 1px solid {{border}}
Item height: 40px
Item padding: 0 16px
Active: background {{palette-id}} at 10%, text {{palette-id}}
Hover: background slate-100/800

Collapse toggle: 좌측 하단
Mobile: drawer overlay
```

**Tab Navigation (Data-heavy screens)**
```
Style: underline 또는 pill
Underline: 2px bottom, {{palette-id}} on active
Pill: background transparent → {{palette-id}} at 10% on active
Height: 40px
Gap: 0 (underline) 또는 8px (pill)
```

### Badges & Pills

**Status Badge**
```
Success: background green-100/900, text green-700/300
Warning: background amber-100/900, text amber-700/300
Error: background red-100/900, text red-700/300
Info: background blue-100/900, text blue-700/300

Padding: 2px 8px
Radius: 4px
Font: 12px weight 500
```

**Tag Pill**
```
Background: {{palette-id}} at 10%
Text: {{palette-id}}
Border: 1px solid {{palette-id}} at 30%
Padding: 4px 10px
Radius: 9999px
Font: 12px weight 500
```

### Tables (Admin/Data-Viz)

```
Header: background {{surface}}, text {{text-secondary}}, 12px weight 600, uppercase
Row: border-bottom 1px solid {{border}}
Row hover: background {{surface}} variation
Cell padding: 12px 16px
Sort indicator: chevron 아이콘
```

### Charts & Data Visualization

```
Grid lines: {{border}} at 50% opacity
Axis labels: {{text-muted}}, 12px
Data colors: 팔레트 내 4-5개 색상 (palette-id + 4개 변형)
Tooltip: background {{surface}}, border 1px {{border}}, shadow
Legend: horizontal 또는 vertical, 12px
```

## 5. Layout Principles

### Spacing System (8px Base)

```
4px   (0.25rem)  — micro spacing (icon 내부 간격)
8px   (0.5rem)   — tight spacing (inline)
12px  (0.75rem)  — compact (badge padding)
16px  (1rem)     — standard (component internal)
20px  (1.25rem)  — comfortable
24px  (1.5rem)   — standard gap
32px  (2rem)     — section gap (small)
40px  (2.5rem)   — section gap (medium)
48px  (3rem)     — section gap (large)
64px  (4rem)     — major section (hero bottom)
80px  (5rem)     — major section
96px  (6rem)     — section with visual breathing room
```

### Grid System

**Container:**
- Max width: 1280px (marketing), 1440px (dashboard)
- Padding: 24px (mobile), 48px (tablet), 64px (desktop)
- Gutter: 24px (mobile), 32px (desktop)

**Grid Columns:**
```
4-col (mobile):  1fr × 4
8-col (tablet):   1fr × 8
12-col (desktop): 1fr × 12
16-col (wide):    1fr × 16
```

**Content Width:**
- Full: 100% (hero, visualization)
- Wide: max-width 내 full bleed
- Content: 65-75ch (reading text)
- Narrow: 45ch (form, detail view)

### Border Radius Scale

```
0px      — sharp (divider, legacy)
2px      — micro (badge, tag)
4px      — small (input, small button)
6px      — standard (button, card)
8px      — comfortable (card, modal)
12px     — featured (modal, large card)
16px     — large (hero card)
24px     — very large (special container)
9999px   — pill (avatar, chip, full-pill button)
```

### Layout Patterns by Recipe

**landing:**
```
[Hero Section]
- 풀블리드 또는 max-width 내 full
- Background: 이미지/그라디언트 + 오버레이
- Headline: Display XL, 중앙 정렬 또는 좌측
- CTA: 중앙 또는 좌측

[Features Section]
- 2-3 column grid
- 아이콘 + 제목 + 설명
- 카드 또는 bare layout

[Social Proof]
- 마크 로고 그리드 또는 testimonial

[CTA Section]
- 풀블리드 또는 centered
- strong headline + form 또는 button
```

**admin:**
```
[Shell]
- Fixed sidebar (240px) + scrollable main
- Top bar (56px) with breadcrumbs + actions

[Main Area]
- Page header (title + actions)
- Filter bar (collapsible)
- Data table / card grid
- Pagination 또는 infinite scroll
```

**monitor:**
```
[Shell]
- Fixed sidebar (collapsed 기본, 64px)
- Top bar with status indicators

[Main Grid]
- Dashboard grid (CSS Grid 또는 component)
- Widget-based layout
- Real-time updating
- Alert/status bar at top
```

**kanban:**
```
[Board Layout]
- Horizontal scroll (mobile)
- Fixed columns (desktop)
- Column header with count
- Card stack per column
- Drag-and-drop interaction
```

**data-viz:**
```
[Dashboard Layout]
- Filter sidebar (collapsible)
- Chart grid (2-3 columns)
- Full-width chart option
- Detail drill-down panel
```

**map-dashboard:**
```
[Map-Centric Layout]
- Map 60-70% of viewport
- Sidebar: filters, data panel
- Map overlays: markers, heatmap
- Bottom strip: summary metrics
```

### Responsive Breakpoints

| Name | Width | Target |
|------|-------|--------|
| xs | < 480px | 최소 모바일 |
| sm | 480-639px | 소형 모바일 |
| md | 640-767px | 대형 모바일 |
| lg | 768-1023px | 태블릿 |
| xl | 1024-1279px | 소형 데스크탑 |
| 2xl | 1280-1535px | 표준 데스크탑 |
| 3xl | ≥ 1536px | 대형 디스플레이 |

### Whitespace Philosophy

**Efficiency Engine:**
```
- 정보 밀도가 높음 → 여백은 효율적으로 사용
- 섹션 간 간격: 32-48px
- 내부 패딩:紧凑 (12-16px)
- "차ughters"보단 "밝은 صف" (dark mode)
```

**Public Standard:**
```
- 여유로운 여백 → 가독성과 접근성 중시
- 섹션 간 간격: 48-80px
- 내부 패딩: 여유 (16-24px)
- 밝은 톤 + 따뜻한 느낌
```

**High-Trust Domain:**
```
- 절제된 여백 → 권위와 전문성 표현
- 섹션 간 간격: 40-64px
- 내부 패딩: 중립 (16-20px)
- 중립 또는 다크 톤
```

## 6. Depth & Elevation

### Shadow System

**라이트 모드 (Public Standard):**
```
Shadow XS: 0 1px 2px rgba(0,0,0,0.05)
Shadow SM: 0 1px 3px rgba(0,0,0,0.1), 0 1px 2px rgba(0,0,0,0.06)
Shadow MD: 0 4px 6px rgba(0,0,0,0.1), 0 2px 4px rgba(0,0,0,0.06)
Shadow LG: 0 10px 15px rgba(0,0,0,0.1), 0 4px 6px rgba(0,0,0,0.05)
Shadow XL: 0 20px 25px rgba(0,0,0,0.1), 0 10px 10px rgba(0,0,0,0.04)
```

**다크 모드 (Efficiency Engine / High-Trust Domain):**
```
- Shadow 거의 사용 안 함
- Elevation은 border의 luminance 차이로 표현
- Surface 계층: background → surface → elevated
```

### Elevation Levels

| Level | Light Mode | Dark Mode | 용도 |
|-------|-----------|-----------|------|
| 0 | background | background | page |
| 1 | surface | surface | card, sidebar |
| 2 | elevated | elevated (border-lighter) | dropdown, tooltip |
| 3 | modal overlay | modal overlay | modal, dialog |
| 4 | toast | toast | notification |

### Border as Elevation (Dark Mode)

```
Surface Level 0: border transparent
Surface Level 1: border rgba(255,255,255,0.06)
Surface Level 2: border rgba(255,255,255,0.10)
Surface Level 3: border rgba(255,255,255,0.15)
```

## 7. Palette-Layout Compatibility Matrix

### 호환성 규칙 (4-Gate 검증 기준)

| 레이아웃 유형 | 해당 레시피 | 호환 팔레트 | 비호환 팔레트 | 비고 |
|-------------|-----------|-----------|------------|------|
| **다크 관제형** | monitor, map-dashboard | deep-navy, mono-slate, cool-indigo, vivid-purple | clean-mint, fresh-green, warm-sunset, sky-blue | 배경이暗므로 밝은 색 비권장 |
| **밝은 클린형** | landing, portfolio, presentation | sky-blue, fresh-green, clean-mint, solid-green, cool-indigo | deep-navy, mono-slate, vivid-purple, warm-sunset | 명조/가독성 중심 |
| **화려 임팩트형** | landing (hero-heavy), presentation | vivid-purple, warm-sunset, cool-indigo, deep-navy, sky-blue | mono-slate, solid-green, fresh-green, clean-mint | 시각적 임팩트 중시 |
| **중립 범용형** | admin, kanban, data-viz, explore | **모든 팔레트** | — | 유연함 |
| **임베디드 위젯** | dashboard (embedded) | mono-slate, cool-indigo, deep-navy | warm-sunset (너무 화려) | 위젯 내부용 |

### 하이브리드 레시피 조합

```
landing + admin → landing 우선 (landing 규칙 적용)
monitor + admin → monitor 우선 (monitor 규칙 적용)
data-viz + kanban → data-viz 우선 (data-viz 규칙 적용)

"앞에 오는 레시피가 주 레시피"
→ 호환성 판단은 주 레시피 기준
```

### 팔레트 선택 가이드 (시연 대상별)

| 시연 대상 | 추천 팔레트 | 이유 |
|---------|-----------|------|
| **C-level 임원** | vivid-purple, deep-navy | 프리미엄, 권위 |
| **IT팀장/CTO** | cool-indigo, mono-slate | 기술적, 정밀 |
| **현장실무자** | sky-blue, solid-green | 명확, 효율 |
| **일반 소비자** | fresh-green, clean-mint | 친절, 접근성 |
| **고령자** | clean-mint, sky-blue | 밝고柔和 |
| **금융/보안 담당자** | deep-navy, vivid-purple | 절제, 신뢰 |

## 8. Do's and Don'ts

### Do

**공통:**
- ✅ 팔레트는 의미에 매핑 (CTA=primary, status=functional)
- ✅ 하나의 주 목적 + 하나의 핵심 headline + 하나의 주요 action
- ✅ 실제 제품/장소/업무 맥락의 visual anchor
- ✅ 시연 가치를 높이는 2-3개의 의도적 모션
- ✅ 8px 기반 스페이싱 스케일 준수

**Efficiency Engine:**
- ✅ 다크 모드 기본
- ✅ 데이터 밀도 활용 (테이블, 차트)
- ✅ 모노스페이스 폰트 (데이터, 상태값)
- ✅ 실시간 상태 변화 표시

**Public Standard:**
- ✅ 라이트 모드 기본
- ✅ 여유로운 line-height (1.50+)
- ✅ 충분한 터치 타겟 (44px+)
- ✅ 명확한 CTA (한 번에 하나)

**High-Trust Domain:**
- ✅ 절제된 색상 사용
- ✅ 권위 있는 타이포그래피 (weight 500-600)
- ✅ 검증된 패턴 활용 (네이티브 앱 느낌)
- ✅ 보안/상태 표시 명확히

### Don't

**공통:**
- ❌ 카드 사용을 기본값으로 하지 마라 — border/background 없이도 유지되면 카드 제거
- ❌ pill cluster 과다 (설명서는 한두 개)
- ❌ 의미 없는 icon row
- ❌ 동급 위계의 박스 과다
- ❌ 팔레트 액센트 컬러 남용
- ❌ 보라색/다크모드 편향 (Public Standard에 다크 남용 금지)
- ❌ 노이즈성 애니메이션 (장식 목적 모션)
- ❌clutter (과도한 요소)

**Efficiency Engine:**
- ❌ 라이트 모드 사용 (특수 요구가 아니면)
- ❌ 정보 밀도 낮춤 (이 트랙의 강점)
- ❌ 과도한 여백

**Public Standard:**
- ❌ 다크 모드 남용
- ❌ 터치 타겟 축소 (44px 이하)
- ❌ 복잡한 네비게이션

**High-Trust Domain:**
- ❌ 화려한 색상 (vivid-purple/warm-sunset 과다)
- ❌ 과도한 애니메이션
- ❌ 모던하지만 검증되지 않은 패턴

## 9. Frontend Design Guardrails

### 4-Tier UI Mode

모든 프로젝트는 다음 중 하나의 모드에 속해야 합니다:

| 모드 | 정oning | 정보 밀도 | 화면 리듬 | 대표 레이아웃 |
|------|---------|---------|---------|------------|
| **brand-landing** | 브랜드/제품 첫인상 | 低 | 화려, 임팩트 위주 | 풀블리드 히어로 |
| **product-story** | 제품 가치 전달 | 中 | 서사적, 순차적 | 스크롤 피처 |
| **utility-app** | 작업 완료 중심 | **高** | 효율적, 기능 위주 | admin, kanban |
| **dashboard** | 데이터 가시화 | **高** | 실시간, 상태驱动 | monitor, data-viz |

### 모드별 핵심 규칙

**brand-landing:**
```
- 첫 뷰포트 = 하나의 컴포지션 (브랜드/제품명 hero-level 신호)
- 풀블리드 히어로 또는 edge-to-edge visual plane 기본값
- 히어로 안에 카드/통계 스트립/배지/플로팅 칩禁止
- 제품명/브랜드명 1초 안에 인식 가능해야 함
```

**product-story:**
```
- 스크롤 순서 = 스토리 Telling 순서
- 피처 每: 1개 핵심 메시지
- 시각적 전환 (섹션마다 mood/color shift)
```

**utility-app:**
```
- 히어로演出 없음
- 유틸리티, 상태 가시성, 탐색 명확성, 작업 우선순위 중시
- 첫 뷰포트 = 작업 시작점
```

**dashboard:**
```
- 다중 상태 신호가 필요한 레이아웃
- 실시간 데이터 갱신 표시
- 알림/상태 영역 상단 배치
```

### Visual Anchor Rule

```
✅ REQUIRED: 각 핵심 화면에 1개 이상의 visual anchor
❌ FORBIDDEN: 추상 배경만으로 메인 비주얼 대체

Visual anchor 예시:
- 실제 제품 사진
- 실제 업무 환경 (사무실, 공장, 매장)
- 실제 장소 (병원 로비, 은행 창구)
- 아이콘 + 데이터 조합 (차트, 맵)

추상 배경 예시 (피할 것):
- 그라디언트 only
- 패턴 only
- 아이콘 나열 only
```

### Information Hierarchy Rule

```
모든 화면은 다음을 가져야 함:
1. 모드 (brand-landing / product-story / utility-app / dashboard)
2. 핵심 Headline (한 줄, 5-10단어)
3. 주요 Action/CTA (한 개)
4. 정보 위계 요약 (Primary > Secondary > Tertiary)
5. Visual Anchor 명시

동급 위계 요소 3개 이상 → 위계 재검토
```

### Motion Philosophy

```
모션은 장식이 아님 — 존재감과 위계를 만드는 수단

의도적 모션 (필요한 곳에만):
- Entrances: 새 요소 등장 (fade + slide)
- State changes: 버튼 클릭, 토글
- Feedback: 폼 제출 결과, 로딩
- Focus: 현재 작업 영역 유도

의도 없는 모션 (禁止):
- 배경 애니메이션
- 호버 시 즉시 나는 색상 변화
- 스크롤마다 트리거되는 모든 효과
```

## 10. Agent Prompt Guide

### Quick Reference

**트랙 분류 시:**
```
병원 예약관리 → fde-triage
  → Public Standard 트랙
  →医疗/교육 레시피
  → sky-blue 또는 clean-mint 추천

금융 실시간 관제 → fde-triage
  → Efficiency Engine 트랙
  → monitor 레시피
  → deep-navy 또는 cool-indigo 추천

브랜드 랜딩 페이지 → fde-triage
  → High-Trust Domain 또는 Public Standard
  → landing 레시피
  → vivid-purple 또는 warm-sunset 추천
```

**팔레트 선택 시 (시연 대상 기반):**
```
고령자 대상 → fresh-green, clean-mint (밝고 친절, 라이트)
IT팀장 → cool-indigo, mono-slate (정밀하고 전문적, 다크)
C-level → vivid-purple, deep-navy (프리미엄하고 권위, 다크 또는 중립)
현장실무자 → sky-blue, solid-green (명확하고 효율적, 라이트)
금융/보안 → deep-navy, vivid-purple (절제, 다크)
```

**레이아웃 선택 시:**
```
데이터 분석/관제 → monitor 또는 data-viz
문서/업무 관리 → admin
마케팅/제품 소개 → landing 또는 product-story
실시간 협업 → kanban 또는 explore
지리적 데이터 → map-dashboard
```

### Example Prompts

**프로젝트 Bronx 시작:**
```
"병원 예약관리 시스템을 C-level 임원에게 시연할 프로토타입을 만들어줘"
→ fde-triage: Public Standard + landing
→ palette: sky-blue
→ layout: landing-hero 또는 admin-based dashboard
→ mode: utility-app 또는 product-story
```

**관제 시스템 시작:**
```
"물류 실시간 추적 관제 대시보드, IT팀장 시연용"
→ fde-triage: Efficiency Engine + monitor
→ palette: deep-navy 또는 cool-indigo
→ layout: map-dashboard 또는 monitor
→ mode: dashboard
```

**브랜드 랜딩:**
```
"새로운 SaaS 제품 런칭용 랜딩 페이지, 일반 소비자 대상"
→ fde-triage: Public Standard + landing
→ palette: vivid-purple 또는 warm-sunset
→ layout: landing-hero
→ mode: brand-landing
```

### Iteration Guide

1. **분류 먼저**: triage로 트랙/레시피 확정 → 이 결정이 이후 모든 것을 결정
2. **팔레트는 의미에**: "예쁘니까"가 아닌 "이 트랙/대상에 적합하니까"로 선택
3. **레이아웃은 기능에**: marketing이면 landing, data-heavy면 monitor/admin
4. **모드 명시**: BRIEF 첫 줄에 모드 선언 → Team 전체 공유 기준
5. **Visual Anchor 확인**: "이 화면을的图片 없이 설명할 수 있는가?" → 못 하면 anchor 부족

---

## Appendix A: Palette Color Details

### sky-blue (`#0EA5E9`)

| 용도 | HEX | 용도 설명 |
|------|-----|---------|
| Primary | `#0EA5E9` | CTA, 주요 액센트 |
| 50 | `#f0f9ff` | Background tint |
| 100 | `#e0f2fe` | Badge background |
| 200 | `#bae6fd` | Light border |
| 300 | `#7dd3fc` | Hover state |
| 400 | `#38bdf8` | Secondary accent |
| 500 | `#0EA5E9` | Primary (본색) |
| 600 | `#0284c7` | Active state |
| 700 | `#0369a1` | Dark accent |
| 800 | `#075985` | Text on light |
| 900 | `#0c4a6e` | Deep background |

### fresh-green (`#16A34A`)

| 용도 | HEX | 용도 설명 |
|------|-----|---------|
| Primary | `#16A34A` | CTA, 성공 상태 |
| 50 | `#f0fdf4` | Background tint |
| 100 | `#dcfce7` | Badge background |
| 200 | `#bbf7d0` | Light border |
| 300 | `#86efac` | Hover state |
| 400 | `#4ade80` | Secondary accent |
| 500 | `#16a34a` | Primary (본색) |
| 600 | `#15803d` | Active state |
| 700 | `#166534` | Dark accent |
| 800 | `#14532d` | Text on light |

### warm-sunset (`#EA580C`)

| 용도 | HEX | 용도 설명 |
|------|-----|---------|
| Primary | `#EA580C` | CTA, 임팩트 |
| 50 | `#fff7ed` | Background tint |
| 100 | `#ffedd5` | Badge background |
| 200 | `#fed7aa` | Light border |
| 300 | `#fdba74` | Hover state |
| 400 | `#fb923c` | Secondary accent |
| 500 | `#f97316` | Orange range |
| 600 | `#EA580C` | Primary (본색) |
| 700 | `#c2410c` | Dark accent |

### cool-indigo (`#4F46E5`)

| 용도 | HEX | 용도 설명 |
|------|-----|---------|
| Primary | `#4F46E5` | CTA, 기술 액센트 |
| 50 | `#eef2ff` | Background tint |
| 100 | `#e0e7ff` | Badge background |
| 200 | `#c7d2fe` | Light border |
| 300 | `#a5b4fc` | Hover state |
| 400 | `#818cf8` | Secondary accent |
| 500 | `#6366f1` | Indigo range |
| 600 | `#4F46E5` | Primary (본색) |
| 700 | `#4338ca` | Dark accent |
| 800 | `#3730a3` | Text on light |

### vivid-purple (`#7C3AED`)

| 용도 | HEX | 용도 설명 |
|------|-----|---------|
| Primary | `#7C3AED` | CTA, 프리미엄 |
| 50 | `#f5f3ff` | Background tint |
| 100 | `#ede9fe` | Badge background |
| 200 | `#ddd6fe` | Light border |
| 300 | `#c4b5fd` | Hover state |
| 400 | `#a78bfa` | Secondary accent |
| 500 | `#8b5cf6` | Violet range |
| 600 | `#7C3AED` | Primary (본색) |
| 700 | `#6d28d9` | Dark accent |
| 800 | `#5b21b6` | Text on light |

### mono-slate (`#475569`)

| 용도 | HEX | 용도 설명 |
|------|-----|---------|
| Primary | `#475569` | 중립 액센트 |
| 50 | `#f8fafc` | Light surface |
| 100 | `#f1f5f9` | Background |
| 200 | `#e2e8f0` | Border light |
| 300 | `#cbd5e1` | Border |
| 400 | `#94a3b8` | Text secondary |
| 500 | `#64748b` | Text muted |
| 600 | `#475569` | Primary (본색) |
| 700 | `#334155` | Text on light |
| 800 | `#1e293b` | Dark surface |
| 900 | `#0f172a` | Deep background |

### clean-mint (`#0D9488`)

| 용도 | HEX | 용도 설명 |
|------|-----|---------|
| Primary | `#0D9488` | CTA, 헬스케어 |
| 50 | `#f0fdfa` | Background tint |
| 100 | `#ccfbf1` | Badge background |
| 200 | `#99f6e4` | Light border |
| 300 | `#5eead4` | Hover state |
| 400 | `#2dd4bf` | Teal range |
| 500 | `#14b8a6` | Secondary |
| 600 | `#0D9488` | Primary (본색) |
| 700 | `#0f766e` | Dark accent |

### deep-navy (`#1E293B`)

| 용도 | HEX | 용도 설명 |
|------|-----|---------|
| Primary | `#1E293B` | 다크 배경/텍스트 |
| 50 | `#f8fafc` | Light surface |
| 100 | `#f1f5f9` | Light bg |
| 200 | `#e2e8f0` | Border |
| 300 | `#cbd5e1` | Text secondary |
| 400 | `#94a3b8` | Text muted |
| 500 | `#64748b` | Border dark |
| 600 | `#475569` | Text on dark |
| 700 | `#334155` | Elevated surface |
| 800 | `#1e293b` | Primary dark |
| 900 | `#0f172a` | Deepest bg |

### solid-green (`#15803D`)

| 용도 | HEX | 용도 설명 |
|------|-----|---------|
| Primary | `#15803D` | 금융, 안정 |
| 50 | `#f0fdf4` | Background tint |
| 100 | `#dcfce7` | Badge bg |
| 200 | `#bbf7d0` | Light border |
| 300 | `#86efac` | Hover state |
| 400 | `#4ade80` | Secondary |
| 500 | `#22c55e` | Range |
| 600 | `#15803D` | Primary (본색) |
| 700 | `#166534` | Dark accent |
| 800 | `#14532d` | Text on light |

---

## Appendix B: 4-Gate Approval Flow

FDE Native는 **4-Gate 시스템**을 통해 디자인 품질을 보장합니다:

```
[Gate 0] 사전 질문 (필요한 것만)
    ↓
[Gate 1] Triage 결과 확인
    → 트랙 + 레시피 + 설계 원칙
    ↓
[Gate 2] 레이아웃 + 화면 목록 확인
    → 2-3개 대안 제시 → 사용자 선택
    ↓
[Gate 3] 팔레트 + 디자인 토큰 확인
    → 호환성 검증 + 대안 제시
    ↓
[Gate 4] 최종 Brief 승인
    → 파일 저장 + APPROVED 마커
```

**--quick 모드**: Gate 0-3 스킵, Gate 4만 유지

**호환성 검증**: Gate 2/3/4에서 팔레트/레이아웃 변경 시 양방향 호환성 체크
