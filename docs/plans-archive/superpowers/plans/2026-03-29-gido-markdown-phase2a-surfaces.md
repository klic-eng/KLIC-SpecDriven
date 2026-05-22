# GIDO Markdown Phase 2A Surfaces Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Clean up the `FdePage` Markdown surface and add regression coverage for `MuseMemory` so both remain consistent with the completed canonical markdown foundation.

**Architecture:** Keep `MarkdownRenderer` as the page-level wrapper and standardize only the surrounding page embedding where it still drifts. In this slice, `FdePage` gets the actual container cleanup, while `MuseMemory` is treated as already aligned and only receives tests that lock in the current correct wrapper pattern.

**Tech Stack:** React 19, TypeScript, Vitest, Testing Library, TanStack Query, existing `MarkdownRenderer`

---

## File Structure

### Files to modify
- `GIDO/web/src/pages/FdePage.tsx` — align the read-only Markdown display container with the shared full-page prose pattern

### Files to create
- `GIDO/web/src/pages/FdePage.test.tsx` — verifies FDE read-only mode uses the shared Markdown container pattern through the real `useFde` hook boundary
- `GIDO/web/src/pages/MuseMemory.test.tsx` — locks in the already-correct MuseMemory read-only wrapper pattern as regression coverage

### Files to inspect while implementing
- `GIDO/web/src/hooks/useFde.ts` — confirm the actual hook contract needed to drive `FdePage` into its read-only markdown branch
- `GIDO/web/src/pages/MuseMemory.tsx` — confirm both read-only branches already share the same wrapper pattern
- `GIDO/web/src/components/common/MarkdownRenderer.tsx` — confirm page-level wrapper responsibilities remain unchanged

### Phase 2A non-goals
- no new Markdown parsing or semantic logic
- no `SteeringPage` changes
- no new props added to `MarkdownRenderer`
- no redesign of edit-mode UI or save flow
- no changes to `MuseMemory.tsx` unless the regression test proves actual wrapper drift

### Phase 2A constraints
- keep behavior scoped to `FdePage` and `MuseMemory`
- preserve current edit mode behavior
- unify surrounding container/prose usage only
- avoid touching already-stable canonical rendering internals

---

### Task 1: Normalize `FdePage` read-only Markdown container

**Files:**
- Modify: `GIDO/web/src/pages/FdePage.tsx:527-529`
- Test: `GIDO/web/src/pages/FdePage.test.tsx`
- Inspect: `GIDO/web/src/hooks/useFde.ts`

- [ ] **Step 1: Inspect the real render path before writing the test**

Read `GIDO/web/src/hooks/useFde.ts` and confirm which hook return values are required to make `FdePage` render the `data?.content` read-only branch.

Expected finding: the page is driven by `useFde...` hooks, not direct `api/fde` calls.

- [ ] **Step 2: Write the failing test**

`GIDO/web/src/pages/FdePage.test.tsx`
```tsx
import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { FdePage } from './FdePage';

vi.mock('../hooks/useFde', () => ({
  useFdePrototypes: () => ({
    data: [{ id: 'proto-1', title: 'Demo', variants: [{ id: 'variant-1', name: 'Default' }] }],
    isLoading: false,
  }),
  useFdeBrief: () => ({
    data: { id: 'brief-1', content: '# Title\n\nBody' },
    isLoading: false,
  }),
  useCreatePrototype: () => ({ mutate: vi.fn(), isPending: false }),
  useDeletePrototype: () => ({ mutate: vi.fn(), isPending: false }),
  useRenamePrototype: () => ({ mutate: vi.fn(), isPending: false }),
  useSaveBrief: () => ({ mutate: vi.fn(), isPending: false, isError: false }),
  useDeleteBrief: () => ({ mutate: vi.fn(), isPending: false }),
  useDeleteVariant: () => ({ mutate: vi.fn(), isPending: false }),
}));

function renderPage() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <MemoryRouter>
        <FdePage />
      </MemoryRouter>
    </QueryClientProvider>
  );
}

describe('FdePage markdown surface', () => {
  it('renders read-only markdown inside the shared prose container', async () => {
    const { container } = renderPage();

    await screen.findByText('Title');
    expect(container.querySelector('.prose')).not.toBeNull();
    expect(container.querySelector('.markdown-body')).not.toBeNull();
  });
});
```

- [ ] **Step 3: Run test to verify it fails**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npx vitest run src/pages/FdePage.test.tsx`
Expected: FAIL because the current read-only branch renders `MarkdownRenderer` without the shared prose wrapper.

- [ ] **Step 4: Write minimal implementation**

Update `GIDO/web/src/pages/FdePage.tsx` read-only branch:

```tsx
          ) : data?.content ? (
            <div className="prose dark:prose-invert max-w-none">
              <MarkdownRenderer content={data.content} />
            </div>
          ) : (
```

- [ ] **Step 5: Run test to verify it passes**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npx vitest run src/pages/FdePage.test.tsx`
Expected: PASS with both `.prose` and `.markdown-body` present.

---

### Task 2: Add regression coverage for `MuseMemory` wrapper consistency

**Files:**
- Test: `GIDO/web/src/pages/MuseMemory.test.tsx`
- Inspect: `GIDO/web/src/pages/MuseMemory.tsx:150-159`

- [ ] **Step 1: Confirm both read-only branches already match**

Read `GIDO/web/src/pages/MuseMemory.tsx:150-159` and confirm both read-only branches already render:

```tsx
<div className="prose dark:prose-invert max-w-none">
  <MarkdownRenderer content={markdown || ''} />
</div>
```

Expected finding: no production code change is needed unless the test reveals hidden drift.

- [ ] **Step 2: Write the regression test**

`GIDO/web/src/pages/MuseMemory.test.tsx`
```tsx
import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MuseMemory } from './MuseMemory';

vi.mock('../api/muse', () => ({
  getMuseMarkdown: vi.fn().mockResolvedValue('# Memory\n\nDetails'),
  updateMuseMarkdown: vi.fn(),
  museKeys: { markdown: () => ['muse', 'markdown', 'memory'] },
}));

function renderPage() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={client}>
      <MuseMemory />
    </QueryClientProvider>
  );
}

describe('MuseMemory markdown surface', () => {
  it('keeps the shared prose wrapper around read-only markdown', async () => {
    const { container } = renderPage();

    await screen.findByText('Memory');
    expect(container.querySelector('.prose')).not.toBeNull();
    expect(container.querySelector('.markdown-body')).not.toBeNull();
  });
});
```

- [ ] **Step 3: Run test to verify current behavior**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npx vitest run src/pages/MuseMemory.test.tsx`
Expected: PASS if current wrapper consistency is already correct.

- [ ] **Step 4: Only if the test fails, make the minimal production fix**

If one branch diverges, update only the divergent branch in `GIDO/web/src/pages/MuseMemory.tsx` to:

```tsx
<div className="prose dark:prose-invert max-w-none">
  <MarkdownRenderer content={markdown || ''} />
</div>
```

If the test already passes, do not modify `MuseMemory.tsx`.

- [ ] **Step 5: Re-run the test if a production fix was needed**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npx vitest run src/pages/MuseMemory.test.tsx`
Expected: PASS.

---

### Task 3: Verify the Phase 2A slice stays small and clean

**Files:**
- Modify: `GIDO/web/src/pages/FdePage.tsx`
- Test: `GIDO/web/src/pages/FdePage.test.tsx`
- Test: `GIDO/web/src/pages/MuseMemory.test.tsx`
- Optional modify: `GIDO/web/src/pages/MuseMemory.tsx`

- [ ] **Step 1: Run targeted tests for both surfaces**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npx vitest run src/pages/FdePage.test.tsx src/pages/MuseMemory.test.tsx`
Expected: PASS for both page-surface tests.

- [ ] **Step 2: Run TypeScript and lint checks**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npx tsc --noEmit && ./node_modules/.bin/eslint .`
Expected: PASS with no new diagnostics.

- [ ] **Step 3: Run the full Vitest suite**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npx vitest run`
Expected: PASS with no regressions.

- [ ] **Step 4: Run the production build**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && ./node_modules/.bin/vite build`
Expected: PASS and emit `dist/` assets successfully.

- [ ] **Step 5: Commit**

```bash
git add GIDO/web/src/pages/FdePage.tsx GIDO/web/src/pages/FdePage.test.tsx GIDO/web/src/pages/MuseMemory.tsx GIDO/web/src/pages/MuseMemory.test.tsx
git commit -m "refactor: align markdown page surfaces"
```

---

## Self-Review

### Spec coverage
- Phase 2A is limited to `FdePage` and `MuseMemory`: covered by Tasks 1 and 2.
- Scope stays at surface/container cleanup on top of the canonical foundation: covered by all tasks.
- `MuseMemory` is treated according to current code reality: regression coverage first, production edit only if the test proves drift.
- Verification is explicit and bounded: covered by Task 3.

### Placeholder scan
- No `TODO` or `TBD` placeholders remain.
- Every code-changing step includes exact files and code snippets.
- Every validation step includes exact commands and expected outcomes.

### Type consistency
- Both pages continue to consume `MarkdownRenderer`.
- Shared surface wrapper remains `.prose dark:prose-invert max-w-none`.
- No new renderer props or APIs are introduced in this slice.
- `FdePage` tests now target the real `useFde` boundary instead of an incorrect `api/fde` mock.

## Execution Handoff

Plan complete and saved to `docs/superpowers/plans/2026-03-29-gido-markdown-phase2a-surfaces.md`. Two execution options:

**1. Subagent-Driven (recommended)** - I dispatch a fresh subagent per task, review between tasks, fast iteration

**2. Inline Execution** - Execute tasks in this session using executing-plans, batch execution with checkpoints

**Which approach?**
