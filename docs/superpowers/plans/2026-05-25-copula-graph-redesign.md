# Copula Graph Redesign Implementation Plan

**Design:** `docs/superpowers/specs/2026-05-25-copula-graph-redesign-design.md`

**Goal:** Refactor the 966 LOC Copula graph page into focused graph, filter, inspector, cluster, and action modules.

---

## File Map

| File | Action |
|------|--------|
| `GIDO/web/src/pages/CopulaGraph.tsx` | Slim or replace with page shell |
| `GIDO/web/src/pages/CopulaGraph.test.tsx` | Update |
| `GIDO/web/src/components/copula/CopulaToolbar.tsx` | Create + test |
| `GIDO/web/src/components/copula/CopulaKpiStrip.tsx` | Create + test |
| `GIDO/web/src/components/copula/CopulaFilterPanel.tsx` | Create + test |
| `GIDO/web/src/components/copula/CopulaInspector.tsx` | Create + test |
| `GIDO/web/src/components/copula/CopulaClusterPanel.tsx` | Create + test |
| `GIDO/web/src/components/copula/renderers/ClassifiedFlowRenderer.tsx` | Create + test |
| `GIDO/web/src/components/copula/renderers/LargeGraph3dRenderer.tsx` | Create + visual smoke test |
| `GIDO/web/src/components/copula/renderers/AutoOrbitRenderer.tsx` | Create + visual smoke test |
| `GIDO/web/src/components/copula/hooks/useCopulaGraphState.ts` | Create |
| `GIDO/web/src/components/copula/hooks/useCopulaActions.ts` | Create |

---

## Tasks

- [ ] Task 1: Add tests for current graph modes and toolbar actions.
- [ ] Task 2: Extract pure graph filter/build helpers into `useCopulaGraphState`.
- [ ] Task 3: Extract KPI strip.
- [ ] Task 4: Extract toolbar and wire index/save/export/share actions.
- [ ] Task 5: Extract filter panel.
- [ ] Task 6: Extract inspector and cluster panel.
- [ ] Task 7: Extract classified 2D renderer.
- [ ] Task 8: Extract large graph 3D renderer.
- [ ] Task 9: Extract auto orbit 3D renderer.
- [ ] Task 10: Replace fallback graph with loading/empty/error states.
- [ ] Task 11: Run target tests, `bun run build`, and browser visual smoke test for 2D/3D modes.

---

## Acceptance Checklist

- [ ] Graph mode switching still works.
- [ ] Filters preserve selected node behavior.
- [ ] Toolbar buttons either call real API mutations or show explicit disabled reason.
- [ ] No large fallback graph is silently used as real data.
- [ ] Page shell is substantially smaller and renderer modules are independently testable.
- [ ] Build and target tests pass.

