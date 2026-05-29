# Sponte Engine Detail Implementation Plan

**Design:** `docs/superpowers/specs/2026-05-25-sponte-engine-detail-design.md`

**Goal:** Split `/engines/sponte` out of `AiEngines.tsx` into a Sponte-specific page with focused panels for autonomous experiment-loop operations.

---

## File Map

| File | Action |
|------|--------|
| `GIDO/web/src/pages/SponteEngine.tsx` | Create |
| `GIDO/web/src/pages/SponteEngine.test.tsx` | Create |
| `GIDO/web/src/components/engines/sponte/SponteOverviewPanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/sponte/SponteExperimentLoopPanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/sponte/SponteRecommendationsPanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/sponte/SponteCompliancePanel.tsx` | Create + test |
| `GIDO/web/src/components/engines/sponte/SponteLogsPanel.tsx` | Create + test |
| `GIDO/web/src/AppRouter.tsx` | Route `/engines/sponte` to `SponteEngine` |
| `GIDO/web/src/pages/AiEngines.tsx` | Remove Sponte detail branch |

---

## Tasks

- [ ] Task 1: Add `SponteEngine.test.tsx` asserting `/engines/sponte` page root and panel mounts.
- [ ] Task 2: Create `SponteOverviewPanel` using `useEngineDashboard("sponte")`.
- [ ] Task 3: Create `SponteExperimentLoopPanel` rendering observe/hypothesize/test/learn stages from dashboard stages.
- [ ] Task 4: Create `SponteRecommendationsPanel` with priority-sorted recommendations.
- [ ] Task 5: Create `SponteCompliancePanel` for goal alignment and complexity warnings.
- [ ] Task 6: Create `SponteLogsPanel` using `useEngineLogs`.
- [ ] Task 7: Update `AppRouter.tsx` and trim `AiEngines.tsx`.
- [ ] Task 8: Run `bun run test:run src/pages/SponteEngine.test.tsx src/components/engines/sponte`.
- [ ] Task 9: Run `bun run build`.

---

## Acceptance Checklist

- [ ] Route `/engines/sponte` renders Sponte-specific page.
- [ ] Sponte panels self-fetch data.
- [ ] No Sponte-specific JSX remains inside `AiEngines.tsx`.
- [ ] Empty states are explicit.
- [ ] Target tests and build pass.

