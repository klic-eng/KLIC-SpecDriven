# GIDO Markdown Phase 1 Unification Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Unify Markdown rendering for `SpecDetail`, `StreamingResponse`, and `ChatMessage` so they share one canonical rendering entry point and materially aligned behavior for frontmatter, code blocks, tables, and Mermaid.

**Architecture:** Extract a canonical Markdown rendering layer under `components/common/markdown/` and make all three Phase 1 surfaces consume it. Keep `MarkdownRenderer` as the GIDO-aware wrapper for spec-specific options, but move the shared parser/component pipeline into small focused files so chat/streaming can reuse the same base renderer without inheriting spec-only chrome.

**Tech Stack:** React 19, TypeScript, Vitest, Testing Library, `react-markdown`, `remark-gfm`, existing `MermaidDiagram` component

---

## File Structure

### Files to create
- `GIDO/web/src/components/common/markdown/types.ts` — shared option types for canonical Markdown rendering modes
- `GIDO/web/src/components/common/markdown/text.tsx` — shared text extraction and frontmatter stripping helpers
- `GIDO/web/src/components/common/markdown/components.tsx` — shared `react-markdown` component mapping including Mermaid/code/table/base typography
- `GIDO/web/src/components/common/markdown/CanonicalMarkdown.tsx` — single rendering entry point built on `react-markdown`
- `GIDO/web/src/components/common/MarkdownRenderer.test.tsx` — TDD coverage for canonical behavior reused by spec surface
- `GIDO/web/src/components/llm/StreamingResponse.test.tsx` — verifies streaming surface uses canonical renderer behavior
- `GIDO/web/src/components/assistant/ChatMessage.test.tsx` — verifies chat surface uses canonical renderer behavior

### Files to modify
- `GIDO/web/src/components/common/MarkdownRenderer.tsx` — reduce to GIDO-specific wrapper around canonical renderer; keep collapsible and requirement-aware mode
- `GIDO/web/src/components/llm/StreamingResponse.tsx` — replace `@uiw/react-markdown-preview` usage with canonical renderer in compact/streaming mode
- `GIDO/web/src/components/assistant/ChatMessage.tsx` — replace `@uiw/react-markdown-preview` usage with canonical renderer in compact/chat mode
- `GIDO/web/src/pages/SpecDetail.tsx` — no behavior change expected; keep using `MarkdownRenderer` and verify Phase 1 surface remains on canonical path
- `GIDO/web/package.json` — remove `@uiw/react-markdown-preview` only if no remaining imports exist after migration

### Files to inspect while implementing
- `GIDO/web/src/pages/FdePage.tsx` — confirm the wrapper still works for non-Phase-1 full-page surfaces
- `GIDO/web/src/pages/MuseMemory.tsx` — confirm canonical/wrapper separation remains compatible
- `GIDO/web/src/components/common/MermaidDiagram.tsx` — preserve Mermaid contract while moving shared code

### Phase 1 non-goals
- redesigning document IA/templates
- changing requirement-card visual design
- migrating every Markdown surface in the app in this pass
- adding new GIDO semantic blocks beyond current parity

### Phase 1 constraints
- preserve safe Markdown rendering behavior
- do not add another surface-local Markdown renderer
- keep frontmatter stripping, Mermaid handling, tables, and code blocks aligned across `SpecDetail`, `StreamingResponse`, and `ChatMessage`
- keep chat/streaming visually compact; only parser/component path is unified, not full-page chrome

---

### Task 1: Create the canonical Markdown entry point

**Files:**
- Create: `GIDO/web/src/components/common/markdown/types.ts`
- Create: `GIDO/web/src/components/common/markdown/text.tsx`
- Create: `GIDO/web/src/components/common/markdown/components.tsx`
- Create: `GIDO/web/src/components/common/markdown/CanonicalMarkdown.tsx`
- Test: `GIDO/web/src/components/common/MarkdownRenderer.test.tsx`

- [ ] **Step 1: Write the failing test**

```tsx
import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { MarkdownRenderer } from './MarkdownRenderer';

vi.mock('./MermaidDiagram', () => ({
  MermaidDiagram: ({ chart }: { chart: string }) => <div data-testid="mermaid">{chart}</div>,
}));

describe('MarkdownRenderer canonical pipeline', () => {
  it('strips frontmatter and renders mermaid/code/table through the shared pipeline', () => {
    render(
      <MarkdownRenderer
        content={[
          '---',
          'title: Demo',
          '---',
          '',
          '# Heading',
          '',
          '```mermaid',
          'graph TD; A-->B;',
          '```',
          '',
          '| Col |',
          '| --- |',
          '| Val |',
        ].join('\n')}
      />
    );

    expect(screen.queryByText('title: Demo')).not.toBeInTheDocument();
    expect(screen.getByText('Heading')).toBeInTheDocument();
    expect(screen.getByTestId('mermaid')).toHaveTextContent('graph TD; A-->B;');
    expect(screen.getByRole('table')).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run test:run -- src/components/common/MarkdownRenderer.test.tsx`
Expected: FAIL because the test file does not exist and the shared canonical entry point has not been extracted yet.

- [ ] **Step 3: Write minimal implementation**

`GIDO/web/src/components/common/markdown/types.ts`
```ts
export type MarkdownMode = 'full' | 'compact';

export interface CanonicalMarkdownOptions {
  mode?: MarkdownMode;
  stripFrontmatter?: boolean;
  highlightRequirements?: boolean;
}
```

`GIDO/web/src/components/common/markdown/text.tsx`
```ts
export function extractText(children: React.ReactNode): string {
  if (children == null) return '';
  if (typeof children === 'string' || typeof children === 'number') return String(children);
  if (Array.isArray(children)) return children.map(extractText).join('');
  if (typeof children === 'object' && 'props' in children) {
    const element = children as { props?: { children?: React.ReactNode } };
    return extractText(element.props?.children);
  }
  return '';
}

export function stripFrontmatter(content: string): string {
  let result = content;
  const frontmatterPattern = /^---\s*\r?\n[\s\S]*?\r?\n---\s*(\r?\n)?/;
  while (frontmatterPattern.test(result)) {
    result = result.replace(frontmatterPattern, '');
  }
  return result.trimStart();
}
```

`GIDO/web/src/components/common/markdown/components.tsx`
```tsx
import type { Components } from 'react-markdown';
import { MermaidDiagram } from '../MermaidDiagram';
import { extractText } from './text';
import type { CanonicalMarkdownOptions } from './types';

export function createMarkdownComponents(options: CanonicalMarkdownOptions): Components {
  const proseClass = options.mode === 'compact' ? 'text-sm leading-6' : 'leading-relaxed';

  return {
    code({ className, children, ...props }) {
      const match = /language-(\w+)/.exec(className || '');
      const language = match ? match[1] : '';
      const codeString = String(children).replace(/\n$/, '');

      if (language === 'mermaid') {
        return <MermaidDiagram chart={codeString} className="my-4" />;
      }

      return <code className={className} {...props}>{children}</code>;
    },
    pre({ children }) {
      const child = children as { props?: { className?: string } };
      if (child?.props?.className?.includes('language-mermaid')) {
        return <>{children}</>;
      }
      return <pre className="bg-gray-100 dark:bg-gray-800 p-4 overflow-x-auto rounded-md">{children}</pre>;
    },
    table({ children }) {
      return (
        <div className="overflow-x-auto my-4">
          <table className="min-w-full border-collapse text-left">{children}</table>
        </div>
      );
    },
    h1({ children }) {
      return <h1 className="text-2xl font-bold mt-0 mb-4">{children}</h1>;
    },
    h2({ children }) {
      return <h2 className="text-xl font-bold mt-5 mb-3 pb-1 border-b border-gray-200 dark:border-gray-700">{children}</h2>;
    },
    p({ children }) {
      const text = extractText(children);
      return <p className={`my-3 ${proseClass}`}>{text ? children : null}</p>;
    },
  };
}
```

`GIDO/web/src/components/common/markdown/CanonicalMarkdown.tsx`
```tsx
import ReactMarkdown from 'react-markdown';
import remarkGfm from 'remark-gfm';
import { createMarkdownComponents } from './components';
import { stripFrontmatter } from './text';
import type { CanonicalMarkdownOptions } from './types';

interface Props extends CanonicalMarkdownOptions {
  content: string;
}

export function CanonicalMarkdown({
  content,
  mode = 'full',
  stripFrontmatter: shouldStripFrontmatter = true,
  highlightRequirements = false,
}: Props) {
  const components = createMarkdownComponents({ mode, stripFrontmatter: shouldStripFrontmatter, highlightRequirements });
  const normalized = shouldStripFrontmatter ? stripFrontmatter(content) : content;

  return (
    <div className="markdown-body" data-markdown-mode={mode}>
      <ReactMarkdown remarkPlugins={[remarkGfm]} components={components}>
        {normalized}
      </ReactMarkdown>
    </div>
  );
}
```

- [ ] **Step 4: Run test to verify it passes**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run test:run -- src/components/common/MarkdownRenderer.test.tsx`
Expected: PASS for the frontmatter/Mermaid/table test.

- [ ] **Step 5: Commit**

```bash
git add GIDO/web/src/components/common/markdown/types.ts GIDO/web/src/components/common/markdown/text.tsx GIDO/web/src/components/common/markdown/components.tsx GIDO/web/src/components/common/markdown/CanonicalMarkdown.tsx GIDO/web/src/components/common/MarkdownRenderer.test.tsx
git commit -m "test: add canonical markdown foundation"
```

---

### Task 2: Refactor `MarkdownRenderer` into a GIDO-aware wrapper over the canonical renderer

**Files:**
- Modify: `GIDO/web/src/components/common/MarkdownRenderer.tsx`
- Test: `GIDO/web/src/components/common/MarkdownRenderer.test.tsx`

- [ ] **Step 1: Write the failing test**

Append this test to `GIDO/web/src/components/common/MarkdownRenderer.test.tsx`:

```tsx
it('renders requirement highlighting only through the wrapper layer', () => {
  render(
    <MarkdownRenderer
      content={'🟢 **G-SFR-AUTH-001** WHEN user submits valid credentials THE SYSTEM MUST issue a token'}
      highlightRequirements
    />
  );

  expect(screen.getByText('G-SFR-AUTH-001')).toBeInTheDocument();
  expect(document.querySelector('.req-card')).toBeInTheDocument();
});
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run test:run -- src/components/common/MarkdownRenderer.test.tsx`
Expected: FAIL while refactoring because `MarkdownRenderer` still owns the entire parser/render pipeline instead of delegating to the canonical renderer.

- [ ] **Step 3: Write minimal implementation**

Refactor `GIDO/web/src/components/common/MarkdownRenderer.tsx` so it keeps only:
- requirement-card/EARS wrappers
- collapsible section handling
- wrapper props
- delegation to `CanonicalMarkdown`

Representative shape:

```tsx
import { useMemo } from 'react';
import { CanonicalMarkdown } from './markdown/CanonicalMarkdown';
import { extractText, stripFrontmatter } from './markdown/text';

export function MarkdownRenderer({
  content,
  highlightRequirements = false,
  collapsibleSections = false,
  defaultCollapsed = false,
}: MarkdownRendererProps) {
  const cleanContent = useMemo(() => stripFrontmatter(content), [content]);

  if (collapsibleSections) {
    const { intro, sections } = splitBySections(cleanContent);
    return (
      <div className="markdown-body">
        {intro.trim() ? (
          <CanonicalMarkdown
            content={intro}
            mode="full"
            stripFrontmatter={false}
            highlightRequirements={highlightRequirements}
          />
        ) : null}
        {sections.map((section, index) => (
          <CollapsibleSection
            key={index}
            title={section.title}
            content={section.content}
            defaultOpen={!defaultCollapsed}
            highlightRequirements={highlightRequirements}
          />
        ))}
      </div>
    );
  }

  return (
    <CanonicalMarkdown
      content={cleanContent}
      mode="full"
      stripFrontmatter={false}
      highlightRequirements={highlightRequirements}
    />
  );
}
```

Update `CollapsibleSection` to render section bodies via `CanonicalMarkdown` instead of inlining `ReactMarkdown`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run test:run -- src/components/common/MarkdownRenderer.test.tsx`
Expected: PASS for both canonical-pipeline and requirement-wrapper tests.

- [ ] **Step 5: Commit**

```bash
git add GIDO/web/src/components/common/MarkdownRenderer.tsx GIDO/web/src/components/common/MarkdownRenderer.test.tsx
git commit -m "refactor: wrap spec markdown around canonical renderer"
```

---

### Task 3: Migrate `StreamingResponse` to the canonical renderer

**Files:**
- Modify: `GIDO/web/src/components/llm/StreamingResponse.tsx`
- Create: `GIDO/web/src/components/llm/StreamingResponse.test.tsx`

- [ ] **Step 1: Write the failing test**

`GIDO/web/src/components/llm/StreamingResponse.test.tsx`
```tsx
import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { StreamingResponse } from './StreamingResponse';

vi.mock('../common/MermaidDiagram', () => ({
  MermaidDiagram: ({ chart }: { chart: string }) => <div data-testid="mermaid">{chart}</div>,
}));

describe('StreamingResponse', () => {
  it('uses canonical markdown behavior for frontmatter and mermaid content', () => {
    render(
      <StreamingResponse
        status="done"
        content={'---\ntitle: hidden\n---\n```mermaid\ngraph TD; A-->B;\n```'}
      />
    );

    expect(screen.queryByText('title: hidden')).not.toBeInTheDocument();
    expect(screen.getByTestId('mermaid')).toHaveTextContent('graph TD; A-->B;');
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run test:run -- src/components/llm/StreamingResponse.test.tsx`
Expected: FAIL because `StreamingResponse` still renders through `@uiw/react-markdown-preview`.

- [ ] **Step 3: Write minimal implementation**

Update `GIDO/web/src/components/llm/StreamingResponse.tsx`:

```tsx
import { CanonicalMarkdown } from '../common/markdown/CanonicalMarkdown';

// inside render
<div className="p-5" data-color-mode="auto">
  <CanonicalMarkdown
    content={content}
    mode="compact"
    stripFrontmatter
  />
  {status === 'streaming' && (
    <span className="inline-block w-2 h-5 animate-pulse rounded ml-1" />
  )}
</div>
```

Remove the `@uiw/react-markdown-preview` import from this file.

- [ ] **Step 4: Run test to verify it passes**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run test:run -- src/components/llm/StreamingResponse.test.tsx`
Expected: PASS with frontmatter stripped and Mermaid rendered through the canonical pipeline.

- [ ] **Step 5: Commit**

```bash
git add GIDO/web/src/components/llm/StreamingResponse.tsx GIDO/web/src/components/llm/StreamingResponse.test.tsx
git commit -m "refactor: move streaming markdown to canonical renderer"
```

---

### Task 4: Migrate `ChatMessage` to the canonical renderer and close Phase 1 verification

**Files:**
- Modify: `GIDO/web/src/components/assistant/ChatMessage.tsx`
- Create: `GIDO/web/src/components/assistant/ChatMessage.test.tsx`
- Modify: `GIDO/web/package.json` (only if `@uiw/react-markdown-preview` becomes unused)

- [ ] **Step 1: Write the failing test**

`GIDO/web/src/components/assistant/ChatMessage.test.tsx`
```tsx
import { describe, expect, it, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { ChatMessage } from './ChatMessage';

vi.mock('../common/MermaidDiagram', () => ({
  MermaidDiagram: ({ chart }: { chart: string }) => <div data-testid="mermaid">{chart}</div>,
}));

describe('ChatMessage', () => {
  it('uses canonical markdown behavior for assistant messages while keeping user messages plain text', () => {
    const assistant = render(
      <ChatMessage
        role="assistant"
        content={'---\ntitle: hidden\n---\n```mermaid\ngraph TD; A-->B;\n```'}
      />
    );

    expect(screen.queryByText('title: hidden')).not.toBeInTheDocument();
    expect(screen.getByTestId('mermaid')).toHaveTextContent('graph TD; A-->B;');
    assistant.unmount();

    render(<ChatMessage role="user" content={'# literal user text'} />);
    expect(screen.getByText('# literal user text')).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run test:run -- src/components/assistant/ChatMessage.test.tsx`
Expected: FAIL because assistant messages still render through `@uiw/react-markdown-preview`.

- [ ] **Step 3: Write minimal implementation**

Update `GIDO/web/src/components/assistant/ChatMessage.tsx`:

```tsx
import { CanonicalMarkdown } from '../common/markdown/CanonicalMarkdown';

// assistant branch only
<div className="prose prose-sm dark:prose-invert max-w-none">
  <CanonicalMarkdown
    content={content}
    mode="compact"
    stripFrontmatter
  />
</div>
```

Keep the existing user-message branch as plain text.

If `grep` shows no remaining `@uiw/react-markdown-preview` imports after this change, remove it from `GIDO/web/package.json`.

- [ ] **Step 4: Run full Phase 1 verification**

Run these commands in order:

1. `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run test:run -- src/components/common/MarkdownRenderer.test.tsx src/components/llm/StreamingResponse.test.tsx src/components/assistant/ChatMessage.test.tsx`
Expected: PASS for all new Markdown unification tests.

2. `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run test:run`
Expected: PASS for the full Vitest suite.

3. `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run lint`
Expected: PASS with no unused import errors.

4. `cd "/mnt/d/DEV/KLIC-SpecDriven/GIDO/web" && npm run build`
Expected: PASS and produce/update `dist/` without Markdown-component type errors.

Phase 1 verification checklist:
- `SpecDetail`, `StreamingResponse`, and `ChatMessage` all route through the same canonical renderer entry point.
- Frontmatter is stripped consistently in all three surfaces.
- Mermaid renders through the shared `MermaidDiagram` path in all three surfaces.
- No new ad hoc renderer was introduced.

- [ ] **Step 5: Commit**

```bash
git add GIDO/web/src/components/assistant/ChatMessage.tsx GIDO/web/src/components/assistant/ChatMessage.test.tsx GIDO/web/package.json
git commit -m "refactor: unify chat markdown rendering"
```

---

## Self-Review

### Spec coverage
- Canonical renderer boundary defined: covered by Task 1 and Task 2.
- Phase 1 surface scope (`SpecDetail`, `StreamingResponse`, `ChatMessage`): covered by Tasks 2-4.
- Non-goals/constraints respected: encoded in file structure and task boundaries; no IA redesign or new block invention included.
- Verification steps: covered explicitly in Task 4 Step 4.

### Placeholder scan
- No `TODO`/`TBD` placeholders remain.
- Every code-changing step includes concrete file paths and code snippets.
- Every verification step includes exact commands and expected outcomes.

### Type consistency
- Canonical entry point is consistently named `CanonicalMarkdown`.
- Shared mode type is consistently named `MarkdownMode` with `full | compact`.
- Wrapper component remains `MarkdownRenderer` and is the only GIDO-specific full-page/spec wrapper in Phase 1.

## Execution Handoff

Plan complete and saved to `docs/superpowers/plans/2026-03-29-gido-markdown-phase1-unification.md`. Two execution options:

**1. Subagent-Driven (recommended)** - I dispatch a fresh subagent per task, review between tasks, fast iteration

**2. Inline Execution** - Execute tasks in this session using executing-plans, batch execution with checkpoints

**Which approach?**
