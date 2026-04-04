# FDE Rich Card Grid Design

## Overview

Replace the FDE page (`/fde`) accordion-based prototype list with a visual rich card grid layout. Each prototype becomes a card showing its variants and briefs inline.

## Scope

**Single file change**: `GIDO/web/src/pages/FdePage.tsx`

No API, hook, or backend changes required.

## Layout

```
┌──────────────────────────────────────────────────────┐
│  FDE 프로토타입                    [새 프로토타입 +]  │
├──────────────────────────────────────────────────────┤
│  ┌──────────┐  ┌──────────┐  ┌──────────┐           │
│  │ 요약 3개  │  │ 요약 3개  │  │ 요약 3개  │  ← 유지  │
│  └──────────┘  └──────────┘  └──────────┘           │
├──────────────────────────────────────────────────────┤
│  ┌─────────────────┐  ┌─────────────────┐            │
│  │ prototype-a ✏️🗑│  │ prototype-b ✏️🗑│            │
│  │─────────────────│  │─────────────────│            │
│  │ 🎨 v1    👁️ 🗑️│  │ 🎨 v1    👁️ 🗑️│            │
│  │ 🎨 v2    👁️ 🗑️│  │ 🎨 v3    👁️ 🗑️│            │
│  │─────────────────│  │─────────────────│            │
│  │ 📄 brief.md  👁️│  │ 📄 intro.md 👁️│            │
│  │ 📄 spec.md   👁️│  │─────────────────│            │
│  └─────────────────┘  └─────────────────┘            │
└──────────────────────────────────────────────────────┘
```

### Grid

- `grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6`

## Card Structure (PrototypeCard)

```
┌───────────────────────────┐
│ prototype-name      ✏️  🗑️ │  Header: name + action buttons
│                           │
│ ─ 포트폴리오 (3) ──────── │  Section label with count
│ 🎨 variant-1   👁️  🗑️   │  Variant row: icon + ID + preview + delete
│ 🎨 variant-2   👁️  🗑️   │
│ 🎨 variant-3   👁️  🗑️   │
│                           │
│ ─ 브리프 (2) ─────────── │  Section label with count
│ 📄 brief.md     👁️  🗑️   │  Brief row: icon + name + view + delete
│ 📄 spec.md      👁️  🗑️   │
│                           │
│               [준비됨/브리프만] │  Status badge (bottom-right)
└───────────────────────────┘
```

### Card Components

1. **Header**: prototype name (left) + rename/delete buttons (right)
2. **Variants section**: labeled with count, each variant is a row with Layers icon, name, Eye preview button, Trash2 delete button
3. **Briefs section**: labeled with count, each brief is a row with FileText icon, name, Eye view button, Trash2 delete button
4. **Status badge**: "준비됨" (green) if variants exist, "브리프만" (gray) otherwise

## Removed

- Accordion pattern: `expandedProto` state, `isExpanded` prop, `onToggle` callback, ChevronDown/ChevronRight icons
- Inline delete confirmation for prototypes → use `window.confirm()` (consistent with existing variant/brief delete)

## Preserved (no changes)

- SummaryCard x3 (prototype count, portfolio count, brief count)
- CreateModal (new prototype creation)
- BriefModal (brief view/edit)
- All `useFde*` hooks
- API layer (`api/fde.ts`)
- Empty state UI

## Variant Interactions

- **Preview (Eye)**: `window.open()` to open `/.gido/prototypes/{name}/{variant}/index.html` in new tab
- **Delete (Trash2)**: `window.confirm()` then `deleteVariant.mutate()`
- **Brief view (Eye)**: opens BriefModal
- **Brief delete (Trash2)**: `window.confirm()` then `deleteBrief.mutate()`
- **Rename (Pencil)**: inline input replacing name text, Enter to save, Escape to cancel
- **Prototype delete (Trash2)**: `window.confirm()` with variant count warning
