# MUSE Engine Detail Implementation Plan

**Design:** `docs/superpowers/specs/2026-05-25-muse-engine-detail-design.md`

**Goal:** Split `/engines/muse` into a MUSE-specific operational page backed by `/api/muse/*`.

---

## File Map

| File | Action |
|------|--------|
| `GIDO/web/src/pages/MuseEngine.tsx` | Create |
| `GIDO/web/src/pages/MuseEngine.test.tsx` | Create |
| `GIDO/web/src/hooks/useMuse.ts` | Create query/mutation hooks wrapping `api/muse.ts` |
| `GIDO/web/src/components/engines/muse/MuseStatusPanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/muse/MuseMemoryPanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/muse/MusePatternsPanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/muse/MuseInstinctsPanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/muse/MuseSuggestionsPanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/muse/MuseRulesPanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/muse/MuseErrorsPanel.tsx` | Create + test |
| `GIDO/web/src/AppRouter.tsx` | Route `/engines/muse` to `MuseEngine` |
| `GIDO/web/src/pages/AiEngines.tsx` | Remove MUSE detail branch |

---

## Tasks

- [ ] Task 1: Add `useMuse.ts` hooks for status, patterns, instincts, suggestions, rules, errors, memory, search.
- [ ] Task 2: Add `MuseEngine.test.tsx` for tab/panel routing.
- [ ] Task 3: Implement `MuseStatusPanel`.
- [ ] Task 4: Implement `MuseMemoryPanel` with search empty/error states.
- [ ] Task 5: Implement `MusePatternsPanel`.
- [ ] Task 6: Implement `MuseInstinctsPanel`.
- [ ] Task 7: Implement `MuseSuggestionsPanel` with accept/reject mutations.
- [ ] Task 8: Implement `MuseRulesPanel` with enable/disable/delete mutations.
- [ ] Task 9: Implement `MuseErrorsPanel` with generate-hook mutation.
- [ ] Task 10: Wire route and remove MUSE detail JSX from `AiEngines.tsx`.
- [ ] Task 11: Run target tests and `bun run build`.

---

## Acceptance Checklist

- [ ] `/engines/muse` renders MUSE-specific page.
- [ ] Panels use `/api/muse/*` instead of generic engine dashboard only.
- [ ] Mutations invalidate relevant query keys.
- [ ] MUSE-specific detail code is removed from `AiEngines.tsx`.
- [ ] Target tests and build pass.

