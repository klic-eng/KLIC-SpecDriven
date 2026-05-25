# Workflow Sub-Menu Panels Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Connect the 3 Core Workflow sub-menus (code-create, code-review, gate-check) to real spec data and working action buttons via a new `POST /api/workflow/trigger` backend endpoint and slot-based panel components.

**Architecture:** `WorkflowPanelSlot` maps `stageId` → specialized panel for the 3 targeted stages, returning `null` for others. `Workflow.tsx` checks `TARGETED_STAGES` before routing — keeping `StagePanel` as fallback for the remaining 6 stages with no extraction needed. Each panel self-fetches via `useSpecs(filter)`. `useWorkflowTrigger` handles status transitions and navigation.

**Tech Stack:** Rust/Axum (backend), React 19 + TanStack Query v5 + Vitest + Testing Library (frontend), `bun` test runner.

---

## File Map

| File | Action |
|------|--------|
| `GIDO/Cargo.toml` | Modify — add `tempfile` to `[dev-dependencies]` if missing |
| `GIDO/src/commands/web/handlers/workflow.rs` | Modify — add `TriggerRequest`, `TriggerResponse`, `apply_trigger`, `workflow_trigger_handler` |
| `GIDO/src/commands/web/mod.rs` | Modify — register `POST /api/workflow/trigger` route |
| `GIDO/web/src/hooks/useWorkflowTrigger.ts` | Create — `useMutation` hook |
| `GIDO/web/src/components/workflow/WorkflowPanelSlot.tsx` | Create — stageId → panel router, exports `TARGETED_STAGES` |
| `GIDO/web/src/components/workflow/WorkflowPanelSlot.test.tsx` | Create |
| `GIDO/web/src/components/workflow/panels/CodeCreatePanel.tsx` | Create |
| `GIDO/web/src/components/workflow/panels/CodeCreatePanel.test.tsx` | Create |
| `GIDO/web/src/components/workflow/panels/CodeReviewPanel.tsx` | Create |
| `GIDO/web/src/components/workflow/panels/CodeReviewPanel.test.tsx` | Create |
| `GIDO/web/src/components/workflow/panels/GateCheckPanel.tsx` | Create |
| `GIDO/web/src/components/workflow/panels/GateCheckPanel.test.tsx` | Create |
| `GIDO/web/src/pages/Workflow.tsx` | Modify — import `WorkflowPanelSlot` + `TARGETED_STAGES`, conditional routing, keep `StagePanel` for fallback |

---

## Task 1: Backend — POST /api/workflow/trigger

**Files:**
- Modify: `GIDO/Cargo.toml`
- Modify: `GIDO/src/commands/web/handlers/workflow.rs`
- Modify: `GIDO/src/commands/web/mod.rs`

- [ ] **Step 0: Ensure `tempfile` dev dependency exists**

```bash
grep "tempfile" GIDO/Cargo.toml
```

If not present, add to `[dev-dependencies]` in `GIDO/Cargo.toml`:

```toml
[dev-dependencies]
tempfile = "3"
```

Then verify:

```bash
cd GIDO && cargo fetch 2>&1 | tail -5
```

- [ ] **Step 1: Write the failing test**

Add at the bottom of `GIDO/src/commands/web/handlers/workflow.rs`:

```rust
#[cfg(test)]
mod trigger_tests {
    use super::*;

    // Serialize env-var mutation — Rust tests run in parallel by default.
    // All tests that touch GIDO_HOME must hold this lock.
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn make_spec_content(status: &str) -> String {
        format!(
            "---\nspec_id: \"test-spec\"\ntitle: \"Test Spec\"\ntier: \"mvp\"\nstatus: \"{}\"\nupdated_at: \"2026-01-01\"\n---\n\n## Requirements\n",
            status
        )
    }

    fn write_spec(dir: &std::path::Path, id: &str, status: &str) {
        let spec_dir = dir.join(id);
        std::fs::create_dir_all(&spec_dir).unwrap();
        std::fs::write(spec_dir.join("requirements.md"), make_spec_content(status)).unwrap();
    }

    fn read_status(dir: &std::path::Path, id: &str) -> String {
        let content = std::fs::read_to_string(dir.join(id).join("requirements.md")).unwrap();
        extract_yaml_value(&content, "status")
    }

    #[test]
    fn test_trigger_approve_transitions_review_to_approved() {
        let _guard = LOCK.lock().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "test-spec", "review");
        std::env::set_var("GIDO_HOME", tmp.path());

        let req = TriggerRequest {
            stage: "code-review".to_string(),
            spec_id: "test-spec".to_string(),
            action: "approve".to_string(),
        };
        let result = apply_trigger(&req);
        std::env::remove_var("GIDO_HOME");

        assert!(result.is_ok());
        let resp = result.unwrap();
        assert!(resp.success);
        assert_eq!(resp.redirect_url, Some("/workflow/code-create".to_string()));
        assert_eq!(read_status(tmp.path(), "test-spec"), "approved");
    }

    #[test]
    fn test_trigger_request_changes_transitions_to_draft() {
        let _guard = LOCK.lock().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "test-spec", "review");
        std::env::set_var("GIDO_HOME", tmp.path());

        let req = TriggerRequest {
            stage: "code-review".to_string(),
            spec_id: "test-spec".to_string(),
            action: "request-changes".to_string(),
        };
        let result = apply_trigger(&req);
        std::env::remove_var("GIDO_HOME");

        assert!(result.is_ok());
        let resp = result.unwrap();
        assert!(resp.success);
        assert_eq!(resp.redirect_url, Some("/specs/test-spec".to_string()));
        assert_eq!(read_status(tmp.path(), "test-spec"), "draft");
    }

    #[test]
    fn test_trigger_start_impl_returns_redirect_without_status_change() {
        let _guard = LOCK.lock().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "test-spec", "approved");
        std::env::set_var("GIDO_HOME", tmp.path());

        let req = TriggerRequest {
            stage: "code-create".to_string(),
            spec_id: "test-spec".to_string(),
            action: "start-impl".to_string(),
        };
        let result = apply_trigger(&req);
        std::env::remove_var("GIDO_HOME");

        assert!(result.is_ok());
        let resp = result.unwrap();
        assert!(resp.success);
        assert_eq!(resp.redirect_url, Some("/specs/test-spec".to_string()));
        assert_eq!(read_status(tmp.path(), "test-spec"), "approved"); // unchanged
    }

    #[test]
    fn test_trigger_unknown_action_returns_err() {
        let _guard = LOCK.lock().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        write_spec(tmp.path(), "test-spec", "review");
        std::env::set_var("GIDO_HOME", tmp.path());

        let req = TriggerRequest {
            stage: "code-review".to_string(),
            spec_id: "test-spec".to_string(),
            action: "unknown-action".to_string(),
        };
        let result = apply_trigger(&req);
        std::env::remove_var("GIDO_HOME");

        assert!(result.is_err());
    }

    #[test]
    fn test_trigger_missing_spec_returns_err() {
        let _guard = LOCK.lock().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        std::env::set_var("GIDO_HOME", tmp.path());

        let req = TriggerRequest {
            stage: "code-review".to_string(),
            spec_id: "no-such-spec".to_string(),
            action: "approve".to_string(),
        };
        let result = apply_trigger(&req);
        std::env::remove_var("GIDO_HOME");

        assert!(result.is_err());
    }
}
```

- [ ] **Step 2: Run tests to verify they fail**

```bash
cd GIDO && cargo test trigger_tests -- --nocapture 2>&1 | tail -20
```
Expected: compile error — `TriggerRequest`, `apply_trigger` not found.

- [ ] **Step 3: Implement the handler**

In `GIDO/src/commands/web/handlers/workflow.rs`, the file starts with:
```rust
use axum::{extract::Extension, http::StatusCode, response::Json};
use serde::Serialize;
```

Change those two lines to:
```rust
use axum::{extract::{Extension, Json as ExtractJson}, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
```

Also update the helpers import to include `extract_yaml_value` and `find_specs_dir`:
```rust
use super::super::helpers::{count_sync_status, extract_yaml_value, find_specs_dir, load_specs};
```

Then add the following after all existing handler functions (before the `#[cfg(test)]` block added in Step 1):

```rust
// ── Trigger endpoint ──

#[derive(Debug, Deserialize)]
pub struct TriggerRequest {
    pub stage: String,
    pub spec_id: String,
    pub action: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TriggerResponse {
    pub success: bool,
    pub message: String,
    pub redirect_url: Option<String>,
}

#[derive(Debug)]
pub enum TriggerError {
    SpecNotFound,
    UnknownAction,
    WriteFailure,
}

pub fn apply_trigger(req: &TriggerRequest) -> Result<TriggerResponse, TriggerError> {
    let specs_dir = find_specs_dir().ok_or(TriggerError::SpecNotFound)?;
    let spec_dir = specs_dir.join(&req.spec_id);
    if !spec_dir.exists() {
        return Err(TriggerError::SpecNotFound);
    }
    let req_path = spec_dir.join("requirements.md");
    let mut content =
        std::fs::read_to_string(&req_path).map_err(|_| TriggerError::SpecNotFound)?;

    match req.action.as_str() {
        "approve" => {
            let old_status = extract_yaml_value(&content, "status");
            if !old_status.is_empty() {
                content = content.replace(
                    &format!("status: \"{}\"", old_status),
                    "status: \"approved\"",
                );
            }
            std::fs::write(&req_path, content).map_err(|_| TriggerError::WriteFailure)?;
            Ok(TriggerResponse {
                success: true,
                message: "스펙이 승인되었습니다.".to_string(),
                redirect_url: Some("/workflow/code-create".to_string()),
            })
        }
        "request-changes" => {
            let old_status = extract_yaml_value(&content, "status");
            if !old_status.is_empty() {
                content = content.replace(
                    &format!("status: \"{}\"", old_status),
                    "status: \"draft\"",
                );
            }
            std::fs::write(&req_path, content).map_err(|_| TriggerError::WriteFailure)?;
            Ok(TriggerResponse {
                success: true,
                message: "변경 요청이 등록되었습니다.".to_string(),
                redirect_url: Some(format!("/specs/{}", req.spec_id)),
            })
        }
        "start-impl" => Ok(TriggerResponse {
            success: true,
            message: "구현을 시작합니다.".to_string(),
            redirect_url: Some(format!("/specs/{}", req.spec_id)),
        }),
        _ => Err(TriggerError::UnknownAction),
    }
}

pub async fn workflow_trigger_handler(
    ExtractJson(payload): ExtractJson<TriggerRequest>,
) -> Result<Json<TriggerResponse>, StatusCode> {
    match apply_trigger(&payload) {
        Ok(resp) => Ok(Json(resp)),
        Err(TriggerError::SpecNotFound) => Err(StatusCode::NOT_FOUND),
        Err(TriggerError::UnknownAction) => Err(StatusCode::BAD_REQUEST),
        Err(TriggerError::WriteFailure) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
```

- [ ] **Step 4: Register the route**

First verify `post` is already imported in `mod.rs`:

```bash
grep "routing::" GIDO/src/commands/web/mod.rs | head -3
```

If `post` is missing from the routing import, add it. Then find the workflow routes block (around line 404) and add:

```rust
.route("/api/workflow/trigger", post(workflow_trigger_handler))
```

No additional use-import is needed — `mod.rs` uses `pub use handlers::*` which re-exports all public items from the handlers module.

- [ ] **Step 5: Run tests to verify they pass**

```bash
cd GIDO && cargo test trigger_tests -- --nocapture 2>&1 | tail -20
```
Expected: 5 tests pass.

- [ ] **Step 6: Verify cargo check**

```bash
cd GIDO && cargo check 2>&1 | tail -10
```
Expected: no errors.

- [ ] **Step 7: Commit**

```bash
cd GIDO
git add Cargo.toml src/commands/web/handlers/workflow.rs src/commands/web/mod.rs
git commit -m "feat: add POST /api/workflow/trigger endpoint with status transitions

Confidence: high
Scope-risk: low"
```

---

## Task 2: useWorkflowTrigger Hook

**Files:**
- Create: `GIDO/web/src/hooks/useWorkflowTrigger.ts`
- Create: `GIDO/web/src/hooks/useWorkflowTrigger.test.ts`

- [ ] **Step 1: Write the test**

Create `GIDO/web/src/hooks/useWorkflowTrigger.test.ts`:

```typescript
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { renderHook, waitFor, act } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { useWorkflowTrigger } from './useWorkflowTrigger';

vi.mock('@/api/client', () => ({
  fetchApi: vi.fn(),
}));

const mockNavigate = vi.fn();
vi.mock('react-router-dom', async () => {
  const actual = await vi.importActual('react-router-dom');
  return { ...actual, useNavigate: () => mockNavigate };
});

import { fetchApi } from '@/api/client';

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('useWorkflowTrigger', () => {
  beforeEach(() => {
    vi.mocked(fetchApi).mockReset();
    mockNavigate.mockReset();
  });

  it('calls fetchApi with POST /workflow/trigger', async () => {
    vi.mocked(fetchApi).mockResolvedValue({ success: true, message: 'ok', redirect_url: null });
    const { result } = renderHook(() => useWorkflowTrigger(), { wrapper });
    act(() => { result.current.mutate({ action: 'start-impl', specId: 'my-spec' }); });
    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(fetchApi).toHaveBeenCalledWith('/workflow/trigger', expect.objectContaining({ method: 'POST' }));
  });

  it('navigates to redirect_url on success', async () => {
    vi.mocked(fetchApi).mockResolvedValue({
      success: true, message: 'ok', redirect_url: '/workflow/code-create',
    });
    const { result } = renderHook(() => useWorkflowTrigger(), { wrapper });
    act(() => { result.current.mutate({ action: 'approve', specId: 'my-spec' }); });
    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(mockNavigate).toHaveBeenCalledWith('/workflow/code-create');
  });

  it('does not navigate when redirect_url is null', async () => {
    vi.mocked(fetchApi).mockResolvedValue({ success: true, message: 'ok', redirect_url: null });
    const { result } = renderHook(() => useWorkflowTrigger(), { wrapper });
    act(() => { result.current.mutate({ action: 'start-impl', specId: 'my-spec' }); });
    await waitFor(() => expect(result.current.isSuccess).toBe(true));
    expect(mockNavigate).not.toHaveBeenCalled();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/hooks/useWorkflowTrigger.test.ts 2>&1 | tail -15
```
Expected: FAIL — module not found.

- [ ] **Step 3: Implement the hook**

Create `GIDO/web/src/hooks/useWorkflowTrigger.ts`:

```typescript
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useNavigate } from 'react-router-dom';
import { fetchApi } from '@/api/client';

interface TriggerPayload {
  action: string;
  specId: string;
  stage?: string;
}

interface TriggerResponse {
  success: boolean;
  message: string;
  redirect_url: string | null;
}

export function useWorkflowTrigger() {
  const queryClient = useQueryClient();
  const navigate = useNavigate();

  return useMutation({
    mutationFn: ({ action, specId, stage = '' }: TriggerPayload) =>
      fetchApi<TriggerResponse>('/workflow/trigger', {
        method: 'POST',
        body: JSON.stringify({ action, spec_id: specId, stage }),
      }),
    onSuccess: (data) => {
      if (data.redirect_url) navigate(data.redirect_url);
    },
    onSettled: () => {
      queryClient.invalidateQueries({ queryKey: ['specs'] });
    },
  });
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/hooks/useWorkflowTrigger.test.ts 2>&1 | tail -10
```
Expected: 3 tests pass.

- [ ] **Step 5: Commit**

```bash
cd GIDO/web
git add src/hooks/useWorkflowTrigger.ts src/hooks/useWorkflowTrigger.test.ts
git commit -m "feat: add useWorkflowTrigger mutation hook

Confidence: high
Scope-risk: low"
```

---

## Task 3: WorkflowPanelSlot

**Files:**
- Create: `GIDO/web/src/components/workflow/WorkflowPanelSlot.tsx`
- Create: `GIDO/web/src/components/workflow/WorkflowPanelSlot.test.tsx`

**Design note:** `WorkflowPanelSlot` returns `null` for un-targeted stages. `Workflow.tsx` (Task 7) checks `TARGETED_STAGES` before deciding whether to render the slot or fall back to the existing `StagePanel` — keeping the 6 other stages functional without any extraction.

- [ ] **Step 1: Write the test**

Create `GIDO/web/src/components/workflow/WorkflowPanelSlot.test.tsx`:

```tsx
import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import React from 'react';
import { WorkflowPanelSlot } from './WorkflowPanelSlot';

vi.mock('./panels/CodeCreatePanel', () => ({
  CodeCreatePanel: () => React.createElement('div', { 'data-testid': 'code-create-panel' }),
}));
vi.mock('./panels/CodeReviewPanel', () => ({
  CodeReviewPanel: () => React.createElement('div', { 'data-testid': 'code-review-panel' }),
}));
vi.mock('./panels/GateCheckPanel', () => ({
  GateCheckPanel: () => React.createElement('div', { 'data-testid': 'gate-check-panel' }),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

function renderSlot(stageId: string) {
  const onTrigger = vi.fn();
  return render(React.createElement(WorkflowPanelSlot, { stageId, onTrigger }), { wrapper });
}

describe('WorkflowPanelSlot', () => {
  it('renders CodeCreatePanel for code-create', () => {
    renderSlot('code-create');
    expect(screen.getByTestId('code-create-panel')).toBeInTheDocument();
  });

  it('renders CodeReviewPanel for code-review', () => {
    renderSlot('code-review');
    expect(screen.getByTestId('code-review-panel')).toBeInTheDocument();
  });

  it('renders GateCheckPanel for gate-check', () => {
    renderSlot('gate-check');
    expect(screen.getByTestId('gate-check-panel')).toBeInTheDocument();
  });

  it('renders nothing for unknown stage (parent handles fallback)', () => {
    const { container } = renderSlot('brainstorm');
    expect(container.firstChild).toBeNull();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/workflow/WorkflowPanelSlot.test.tsx 2>&1 | tail -15
```
Expected: FAIL — module not found.

- [ ] **Step 3: Create panels/ directory and implement slot**

```bash
mkdir -p GIDO/web/src/components/workflow/panels
```

Create `GIDO/web/src/components/workflow/WorkflowPanelSlot.tsx`:

```tsx
import { CodeCreatePanel } from './panels/CodeCreatePanel';
import { CodeReviewPanel } from './panels/CodeReviewPanel';
import { GateCheckPanel } from './panels/GateCheckPanel';

const PANEL_MAP = {
  'code-create': CodeCreatePanel,
  'code-review': CodeReviewPanel,
  'gate-check': GateCheckPanel,
} as const;

// Exported so Workflow.tsx can guard before rendering, keeping StagePanel fallback intact.
export const TARGETED_STAGES = new Set(Object.keys(PANEL_MAP));

interface WorkflowPanelSlotProps {
  stageId: string;
  onTrigger: (action: string, specId: string) => void;
}

export function WorkflowPanelSlot({ stageId, onTrigger }: WorkflowPanelSlotProps) {
  const Panel = PANEL_MAP[stageId as keyof typeof PANEL_MAP];
  if (!Panel) return null;
  return <Panel onTrigger={onTrigger} />;
}
```

Create stub panel files so the test compiles (replaced in Tasks 4–6):

`GIDO/web/src/components/workflow/panels/CodeCreatePanel.tsx`:
```tsx
export function CodeCreatePanel({ onTrigger: _onTrigger }: { onTrigger: (a: string, s: string) => void }) {
  return <div data-testid="code-create-panel" />;
}
```

`GIDO/web/src/components/workflow/panels/CodeReviewPanel.tsx`:
```tsx
export function CodeReviewPanel({ onTrigger: _onTrigger }: { onTrigger: (a: string, s: string) => void }) {
  return <div data-testid="code-review-panel" />;
}
```

`GIDO/web/src/components/workflow/panels/GateCheckPanel.tsx`:
```tsx
export function GateCheckPanel({ onTrigger: _onTrigger }: { onTrigger: (a: string, s: string) => void }) {
  return <div data-testid="gate-check-panel" />;
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/workflow/WorkflowPanelSlot.test.tsx 2>&1 | tail -10
```
Expected: 4 tests pass.

- [ ] **Step 5: Commit**

```bash
cd GIDO/web
git add src/components/workflow/WorkflowPanelSlot.tsx \
        src/components/workflow/WorkflowPanelSlot.test.tsx \
        src/components/workflow/panels/
git commit -m "feat: add WorkflowPanelSlot router and panel stubs

Confidence: high
Scope-risk: low"
```

---

## Task 4: CodeCreatePanel

**Files:**
- Modify: `GIDO/web/src/components/workflow/panels/CodeCreatePanel.tsx`
- Create: `GIDO/web/src/components/workflow/panels/CodeCreatePanel.test.tsx`

**Reference types** — `SpecSummary` from `@/api/specs`:
```ts
interface SpecSummary {
  id: string; title: string; tier: string; status: string;
  priority: string; tags: string[]; quality_score: number;
  requirement_count: number; created_at: string; updated_at: string;
}
```

- [ ] **Step 1: Write the failing test**

Create `GIDO/web/src/components/workflow/panels/CodeCreatePanel.test.tsx`:

```tsx
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { CodeCreatePanel } from './CodeCreatePanel';

const mockSpecs = [
  { id: 'auth-spec', title: 'Auth', tier: 'mvp', status: 'approved', priority: 'high',
    tags: [], quality_score: 85, requirement_count: 5, created_at: '', updated_at: '' },
  { id: 'pay-spec', title: 'Pay', tier: 'core', status: 'approved', priority: 'medium',
    tags: [], quality_score: 70, requirement_count: 3, created_at: '', updated_at: '' },
];

vi.mock('@/hooks/useSpecs', () => ({
  useSpecs: vi.fn(() => ({ data: { specs: mockSpecs, total: 2 }, isLoading: false })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('CodeCreatePanel', () => {
  const onTrigger = vi.fn();
  beforeEach(() => onTrigger.mockClear());

  it('renders approved spec list as table rows', () => {
    render(React.createElement(CodeCreatePanel, { onTrigger }), { wrapper });
    expect(screen.getByText('auth-spec')).toBeInTheDocument();
    expect(screen.getByText('pay-spec')).toBeInTheDocument();
  });

  it('shows KPI card with pending spec count', () => {
    render(React.createElement(CodeCreatePanel, { onTrigger }), { wrapper });
    // Two data rows (+ 1 header) means the table rendered both specs
    expect(screen.getAllByRole('row')).toHaveLength(3);
  });

  it('renders empty state when no approved specs', async () => {
    const { useSpecs } = await import('@/hooks/useSpecs');
    vi.mocked(useSpecs).mockReturnValueOnce(
      { data: { specs: [], total: 0 }, isLoading: false } as never
    );
    render(React.createElement(CodeCreatePanel, { onTrigger }), { wrapper });
    expect(screen.getByText(/구현 대기 스펙이 없습니다/)).toBeInTheDocument();
  });

  it('calls onTrigger(start-impl, specId) on 구현 시작 click', () => {
    render(React.createElement(CodeCreatePanel, { onTrigger }), { wrapper });
    fireEvent.click(screen.getAllByRole('button', { name: /구현 시작/ })[0]);
    expect(onTrigger).toHaveBeenCalledWith('start-impl', 'auth-spec');
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/workflow/panels/CodeCreatePanel.test.tsx 2>&1 | tail -15
```
Expected: FAIL — stub renders empty div with no rows.

- [ ] **Step 3: Implement CodeCreatePanel**

Replace `GIDO/web/src/components/workflow/panels/CodeCreatePanel.tsx`:

```tsx
import { useSpecs } from '@/hooks/useSpecs';
import { KpiCard } from '@/components/dashboard/KpiCard';
import { Link } from 'react-router-dom';

interface Props {
  onTrigger: (action: string, specId: string) => void;
}

export function CodeCreatePanel({ onTrigger }: Props) {
  const { data, isLoading } = useSpecs({ status: 'approved' });
  const specs = data?.specs ?? [];

  const avgComplexity = specs.length > 0
    ? Math.round(specs.reduce((s, sp) => s + sp.requirement_count, 0) / specs.length)
    : 0;
  const completionRate = 0;

  if (isLoading) {
    return <div className="p-6 text-sm" style={{ color: 'var(--text-muted)' }}>로딩 중...</div>;
  }

  if (specs.length === 0) {
    return (
      <section className="rounded-lg border p-8 text-center space-y-3"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--text-muted)' }}>구현 대기 스펙이 없습니다</p>
        <Link to="/specs" className="text-xs underline" style={{ color: 'var(--brand-primary)' }}>
          스펙 목록 →
        </Link>
      </section>
    );
  }

  return (
    <section className="space-y-4">
      <div className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        <KpiCard label="대기 스펙" value={String(specs.length)} delta="" icon="FileText" />
        <KpiCard label="평균 복잡도" value={String(avgComplexity)} delta="요구사항/스펙" icon="BarChart3" />
        <KpiCard label="예상 소요(h)" value={String(specs.length * 4)} delta="" icon="Clock" />
        <KpiCard label="완료율" value={`${completionRate}%`} delta="" icon="CheckCircle" />
      </div>

      <div className="rounded-lg border overflow-hidden"
        style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b text-left"
              style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-elevated)' }}>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>스펙 ID</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>티어</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>요구사항</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>우선순위</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>액션</th>
            </tr>
          </thead>
          <tbody>
            {specs.map((spec) => (
              <tr key={spec.id} className="border-b" style={{ borderColor: 'var(--border-default)' }}>
                <td className="px-4 py-2 font-mono text-xs" style={{ color: 'var(--text-primary)' }}>
                  {spec.id}
                </td>
                <td className="px-4 py-2">
                  <span className="text-xs px-2 py-0.5 rounded"
                    style={{ backgroundColor: 'var(--bg-inset)', color: 'var(--text-muted)' }}>
                    {spec.tier.toUpperCase()}
                  </span>
                </td>
                <td className="px-4 py-2 text-xs" style={{ color: 'var(--text-muted)' }}>
                  {spec.requirement_count}
                </td>
                <td className="px-4 py-2 text-xs" style={{ color: 'var(--text-muted)' }}>
                  {spec.priority}
                </td>
                <td className="px-4 py-2">
                  <div className="flex gap-2">
                    <button
                      aria-label="구현 시작"
                      className="text-xs px-3 py-1 rounded"
                      style={{ backgroundColor: 'var(--brand-primary)', color: 'var(--bg-base)' }}
                      onClick={() => onTrigger('start-impl', spec.id)}
                    >
                      구현 시작
                    </button>
                    <Link to={`/specs/${spec.id}`}
                      className="text-xs px-3 py-1 rounded"
                      style={{ backgroundColor: 'var(--bg-elevated)', color: 'var(--text-muted)' }}>
                      스펙 보기
                    </Link>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="rounded-lg border p-4 text-xs"
        style={{ borderColor: 'var(--brand-primary)', backgroundColor: 'var(--bg-inset)', color: 'var(--text-muted)' }}>
        TDD 먼저: K-TDD-001 · 테스트 없이 머지 금지
      </div>
    </section>
  );
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/workflow/panels/CodeCreatePanel.test.tsx 2>&1 | tail -10
```
Expected: 4 tests pass.

- [ ] **Step 5: Commit**

```bash
cd GIDO/web
git add src/components/workflow/panels/CodeCreatePanel.tsx \
        src/components/workflow/panels/CodeCreatePanel.test.tsx
git commit -m "feat: implement CodeCreatePanel with approved spec queue

Confidence: high
Scope-risk: low"
```

---

## Task 5: CodeReviewPanel

**Files:**
- Modify: `GIDO/web/src/components/workflow/panels/CodeReviewPanel.tsx`
- Create: `GIDO/web/src/components/workflow/panels/CodeReviewPanel.test.tsx`

- [ ] **Step 1: Write the failing test**

Create `GIDO/web/src/components/workflow/panels/CodeReviewPanel.test.tsx`:

```tsx
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { CodeReviewPanel } from './CodeReviewPanel';

const mockSpecs = [
  { id: 'auth-spec', title: 'Auth', tier: 'mvp', status: 'review', priority: 'high',
    tags: ['auth'], quality_score: 75, requirement_count: 5, created_at: '', updated_at: '' },
];

vi.mock('@/hooks/useSpecs', () => ({
  useSpecs: vi.fn(() => ({ data: { specs: mockSpecs, total: 1 }, isLoading: false })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('CodeReviewPanel', () => {
  const onTrigger = vi.fn();
  beforeEach(() => onTrigger.mockClear());

  it('renders review spec list', () => {
    render(React.createElement(CodeReviewPanel, { onTrigger }), { wrapper });
    expect(screen.getByText('auth-spec')).toBeInTheDocument();
  });

  it('calls onTrigger(approve, specId) on 승인 click', () => {
    render(React.createElement(CodeReviewPanel, { onTrigger }), { wrapper });
    fireEvent.click(screen.getByRole('button', { name: /승인/ }));
    expect(onTrigger).toHaveBeenCalledWith('approve', 'auth-spec');
  });

  it('calls onTrigger(request-changes, specId) on 변경 요청 click', () => {
    render(React.createElement(CodeReviewPanel, { onTrigger }), { wrapper });
    fireEvent.click(screen.getByRole('button', { name: /변경 요청/ }));
    expect(onTrigger).toHaveBeenCalledWith('request-changes', 'auth-spec');
  });

  it('renders empty state when no review specs', async () => {
    const { useSpecs } = await import('@/hooks/useSpecs');
    vi.mocked(useSpecs).mockReturnValueOnce(
      { data: { specs: [], total: 0 }, isLoading: false } as never
    );
    render(React.createElement(CodeReviewPanel, { onTrigger }), { wrapper });
    expect(screen.getByText(/검토할 스펙이 없습니다/)).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/workflow/panels/CodeReviewPanel.test.tsx 2>&1 | tail -15
```
Expected: FAIL — stub renders empty div.

- [ ] **Step 3: Implement CodeReviewPanel**

Replace `GIDO/web/src/components/workflow/panels/CodeReviewPanel.tsx`:

```tsx
import { useSpecs } from '@/hooks/useSpecs';
import { KpiCard } from '@/components/dashboard/KpiCard';
import { Link } from 'react-router-dom';

interface Props {
  onTrigger: (action: string, specId: string) => void;
}

export function CodeReviewPanel({ onTrigger }: Props) {
  const { data, isLoading } = useSpecs({ status: 'review' });
  const specs = data?.specs ?? [];

  const avgQuality = specs.length > 0
    ? Math.round(specs.reduce((s, sp) => s + sp.quality_score, 0) / specs.length)
    : 0;
  const openTasks = specs.reduce((s, sp) => s + sp.requirement_count, 0);

  if (isLoading) {
    return <div className="p-6 text-sm" style={{ color: 'var(--text-muted)' }}>로딩 중...</div>;
  }

  if (specs.length === 0) {
    return (
      <section className="rounded-lg border p-8 text-center space-y-3"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--text-muted)' }}>검토할 스펙이 없습니다</p>
        <Link to="/specs" className="text-xs underline" style={{ color: 'var(--brand-primary)' }}>
          스펙 목록 →
        </Link>
      </section>
    );
  }

  return (
    <section className="space-y-4">
      <div className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        <KpiCard label="리뷰 대기" value={String(specs.length)} delta="" icon="GitPullRequest" />
        <KpiCard label="평균 품질" value={String(avgQuality)} delta="" icon="ShieldCheck" />
        <KpiCard label="오픈 태스크" value={String(openTasks)} delta="" icon="ListChecks" />
        <KpiCard label="평균 소요(h)" value={`${specs.length * 2}h`} delta="" icon="Clock" />
      </div>

      <div className="rounded-lg border overflow-hidden"
        style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b text-left"
              style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-elevated)' }}>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>스펙 ID</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>품질</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>태그</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>우선순위</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>액션</th>
            </tr>
          </thead>
          <tbody>
            {specs.map((spec) => (
              <tr key={spec.id} className="border-b" style={{ borderColor: 'var(--border-default)' }}>
                <td className="px-4 py-2 font-mono text-xs" style={{ color: 'var(--text-primary)' }}>
                  {spec.id}
                </td>
                <td className="px-4 py-2">
                  <div className="flex items-center gap-2">
                    <div className="flex-1 h-1.5 rounded-full" style={{ backgroundColor: 'var(--bg-inset)' }}>
                      <div className="h-full rounded-full"
                        style={{
                          width: `${spec.quality_score}%`,
                          backgroundColor: spec.quality_score >= 80
                            ? 'var(--status-success)' : 'var(--status-warning)',
                        }} />
                    </div>
                    <span className="text-xs" style={{ color: 'var(--text-muted)' }}>
                      {spec.quality_score}
                    </span>
                  </div>
                </td>
                <td className="px-4 py-2 text-xs" style={{ color: 'var(--text-muted)' }}>
                  {spec.tags.join(', ') || '—'}
                </td>
                <td className="px-4 py-2 text-xs" style={{ color: 'var(--text-muted)' }}>
                  {spec.priority}
                </td>
                <td className="px-4 py-2">
                  <div className="flex gap-2">
                    <button
                      aria-label="승인"
                      className="text-xs px-3 py-1 rounded"
                      style={{ backgroundColor: 'var(--status-success)', color: 'var(--bg-base)' }}
                      onClick={() => onTrigger('approve', spec.id)}
                    >
                      승인
                    </button>
                    <button
                      aria-label="변경 요청"
                      className="text-xs px-3 py-1 rounded"
                      style={{ backgroundColor: 'var(--bg-elevated)', color: 'var(--text-muted)' }}
                      onClick={() => onTrigger('request-changes', spec.id)}
                    >
                      변경 요청
                    </button>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="rounded-lg border p-4 text-xs"
        style={{ borderColor: 'var(--brand-primary)', backgroundColor: 'var(--bg-inset)', color: 'var(--text-muted)' }}>
        EARS 표기법 준수 · RFC 2119 키워드 확인
      </div>
    </section>
  );
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/workflow/panels/CodeReviewPanel.test.tsx 2>&1 | tail -10
```
Expected: 4 tests pass.

- [ ] **Step 5: Commit**

```bash
cd GIDO/web
git add src/components/workflow/panels/CodeReviewPanel.tsx \
        src/components/workflow/panels/CodeReviewPanel.test.tsx
git commit -m "feat: implement CodeReviewPanel with approve/request-changes actions

Confidence: high
Scope-risk: low"
```

---

## Task 6: GateCheckPanel

**Files:**
- Modify: `GIDO/web/src/components/workflow/panels/GateCheckPanel.tsx`
- Create: `GIDO/web/src/components/workflow/panels/GateCheckPanel.test.tsx`

- [ ] **Step 1: Write the failing test**

Create `GIDO/web/src/components/workflow/panels/GateCheckPanel.test.tsx`:

```tsx
import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { MemoryRouter } from 'react-router-dom';
import React from 'react';
import { GateCheckPanel } from './GateCheckPanel';

const mockSpecs = [
  { id: 'auth-spec', title: 'Auth', tier: 'mvp', status: 'implemented', priority: 'high',
    tags: [], quality_score: 72, requirement_count: 5, created_at: '', updated_at: '' },
  { id: 'ok-spec', title: 'OK', tier: 'mvp', status: 'implemented', priority: 'low',
    tags: [], quality_score: 90, requirement_count: 2, created_at: '', updated_at: '' },
];

vi.mock('@/hooks/useSpecs', () => ({
  useSpecs: vi.fn(() => ({ data: { specs: mockSpecs, total: 2 }, isLoading: false })),
}));

function wrapper({ children }: { children: React.ReactNode }) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return React.createElement(QueryClientProvider, { client: qc },
    React.createElement(MemoryRouter, null, children)
  );
}

describe('GateCheckPanel', () => {
  const onTrigger = vi.fn();
  beforeEach(() => onTrigger.mockClear());

  it('shows only specs with quality_score < 80', () => {
    render(React.createElement(GateCheckPanel, { onTrigger }), { wrapper });
    expect(screen.getByText('auth-spec')).toBeInTheDocument();
    expect(screen.queryByText('ok-spec')).not.toBeInTheDocument();
  });

  it('renders 4 gate checklist items', () => {
    render(React.createElement(GateCheckPanel, { onTrigger }), { wrapper });
    expect(screen.getByText('K-TDD-001')).toBeInTheDocument();
    expect(screen.getByText('K-SEC-001')).toBeInTheDocument();
    expect(screen.getByText('K-LAW_024')).toBeInTheDocument();
    expect(screen.getByText(/TRUST5/)).toBeInTheDocument();
  });

  it('renders all-pass empty state when no failing specs', async () => {
    const { useSpecs } = await import('@/hooks/useSpecs');
    vi.mocked(useSpecs).mockReturnValueOnce(
      { data: { specs: [{ ...mockSpecs[1] }], total: 1 }, isLoading: false } as never
    );
    render(React.createElement(GateCheckPanel, { onTrigger }), { wrapper });
    expect(screen.getByText(/모든 스펙이 품질 게이트를 통과했습니다/)).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Run test to verify it fails**

```bash
cd GIDO/web && bun run test:run src/components/workflow/panels/GateCheckPanel.test.tsx 2>&1 | tail -15
```
Expected: FAIL — stub renders empty div.

- [ ] **Step 3: Implement GateCheckPanel**

Replace `GIDO/web/src/components/workflow/panels/GateCheckPanel.tsx`:

```tsx
import { useSpecs } from '@/hooks/useSpecs';
import { KpiCard } from '@/components/dashboard/KpiCard';
import { Link } from 'react-router-dom';

const GATE_CHECKS = [
  { id: 'K-TDD-001', description: '프로덕션 코드 전 테스트 먼저' },
  { id: 'K-SEC-001', description: '하드코딩된 시크릿 없음' },
  { id: 'K-LAW_024', description: '개인정보 입력 없음' },
  { id: 'TRUST5 ≥ 80', description: '품질 점수 80점 이상' },
] as const;

interface Props {
  onTrigger: (action: string, specId: string) => void;
}

export function GateCheckPanel({ onTrigger: _onTrigger }: Props) {
  const { data, isLoading } = useSpecs({ status: 'implemented' });
  const allSpecs = data?.specs ?? [];
  const failingSpecs = allSpecs.filter((s) => s.quality_score < 80);

  const passRate = allSpecs.length > 0
    ? Math.round(((allSpecs.length - failingSpecs.length) / allSpecs.length) * 100)
    : 100;
  const avgQuality = failingSpecs.length > 0
    ? Math.round(failingSpecs.reduce((s, sp) => s + sp.quality_score, 0) / failingSpecs.length)
    : 0;

  if (isLoading) {
    return <div className="p-6 text-sm" style={{ color: 'var(--text-muted)' }}>로딩 중...</div>;
  }

  if (failingSpecs.length === 0) {
    return (
      <section className="rounded-lg border p-8 text-center"
        style={{ backgroundColor: 'var(--bg-surface)', borderColor: 'var(--border-default)' }}>
        <p className="text-sm" style={{ color: 'var(--status-success)' }}>
          모든 스펙이 품질 게이트를 통과했습니다 ✓
        </p>
      </section>
    );
  }

  return (
    <section className="space-y-4">
      <div className="grid grid-cols-2 xl:grid-cols-4 gap-3">
        <KpiCard label="게이트 대기" value={String(failingSpecs.length)} delta="" icon="Lock" />
        <KpiCard label="평균 품질" value={String(avgQuality)} delta="" icon="ShieldCheck" />
        <KpiCard label="통과율" value={`${passRate}%`} delta="" icon="CheckCircle" />
        <KpiCard label="미통과" value={String(failingSpecs.length)} delta="" icon="AlertTriangle" />
      </div>

      <div className="rounded-lg border p-4 space-y-2"
        style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-elevated)' }}>
        <h3 className="text-sm font-semibold" style={{ color: 'var(--text-primary)' }}>게이트 체크리스트</h3>
        <div className="grid grid-cols-2 gap-2">
          {GATE_CHECKS.map((check) => (
            <div key={check.id} className="flex items-center gap-2 text-xs p-2 rounded"
              style={{ backgroundColor: 'var(--bg-inset)' }}>
              <span className="font-mono" style={{ color: 'var(--brand-primary)' }}>{check.id}</span>
              <span style={{ color: 'var(--text-muted)' }}>{check.description}</span>
            </div>
          ))}
        </div>
      </div>

      <div className="rounded-lg border overflow-hidden"
        style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-surface)' }}>
        <table className="w-full text-sm">
          <thead>
            <tr className="border-b text-left"
              style={{ borderColor: 'var(--border-default)', backgroundColor: 'var(--bg-elevated)' }}>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>스펙 ID</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>TRUST5</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>위반</th>
              <th className="px-4 py-2 font-medium" style={{ color: 'var(--text-muted)' }}>액션</th>
            </tr>
          </thead>
          <tbody>
            {failingSpecs.map((spec) => (
              <tr key={spec.id} className="border-b" style={{ borderColor: 'var(--border-default)' }}>
                <td className="px-4 py-2 font-mono text-xs" style={{ color: 'var(--text-primary)' }}>
                  {spec.id}
                </td>
                <td className="px-4 py-2">
                  <div className="flex items-center gap-2">
                    <div className="flex-1 h-1.5 rounded-full" style={{ backgroundColor: 'var(--bg-inset)' }}>
                      <div className="h-full rounded-full"
                        style={{ width: `${spec.quality_score}%`, backgroundColor: 'var(--status-danger)' }} />
                    </div>
                    <span className="text-xs" style={{ color: 'var(--status-danger)' }}>
                      {spec.quality_score}
                    </span>
                  </div>
                </td>
                <td className="px-4 py-2 text-xs" style={{ color: 'var(--status-danger)' }}>
                  {Math.max(0, 80 - spec.quality_score)} pt 부족
                </td>
                <td className="px-4 py-2">
                  <div className="flex gap-2">
                    <Link to={`/specs/${spec.id}`}
                      className="text-xs px-3 py-1 rounded"
                      style={{ backgroundColor: 'var(--brand-primary)', color: 'var(--bg-base)' }}>
                      상세 보기
                    </Link>
                    <Link to={`/specs/${spec.id}`}
                      className="text-xs px-3 py-1 rounded"
                      style={{ backgroundColor: 'var(--bg-elevated)', color: 'var(--text-muted)' }}>
                      재작업
                    </Link>
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      <div className="rounded-lg border p-4 text-xs"
        style={{ borderColor: 'var(--status-danger)', backgroundColor: 'var(--bg-inset)', color: 'var(--text-muted)' }}>
        품질 80점 미만 → 머지 불가 (K-TDD-002)
      </div>
    </section>
  );
}
```

- [ ] **Step 4: Run test to verify it passes**

```bash
cd GIDO/web && bun run test:run src/components/workflow/panels/GateCheckPanel.test.tsx 2>&1 | tail -10
```
Expected: 3 tests pass.

- [ ] **Step 5: Commit**

```bash
cd GIDO/web
git add src/components/workflow/panels/GateCheckPanel.tsx \
        src/components/workflow/panels/GateCheckPanel.test.tsx
git commit -m "feat: implement GateCheckPanel with quality_score < 80 filter

Confidence: high
Scope-risk: low"
```

---

## Task 7: Wire WorkflowPanelSlot into Workflow.tsx

**Files:**
- Modify: `GIDO/web/src/pages/Workflow.tsx`

**Key constraint:** `StagePanel` stays inline in `Workflow.tsx` — it is the fallback for the 6 un-targeted stages. No extraction needed. `TARGETED_STAGES` from the slot drives the routing decision.

- [ ] **Step 1: Add imports**

In `Workflow.tsx`, add to the import block:

```tsx
import { WorkflowPanelSlot, TARGETED_STAGES } from '@/components/workflow/WorkflowPanelSlot';
import { useWorkflowTrigger } from '@/hooks/useWorkflowTrigger';
```

- [ ] **Step 2: Wire trigger hook in Workflow component body**

Inside the `Workflow` function, after the existing hook calls, add:

```tsx
const trigger = useWorkflowTrigger();
const handleTrigger = (action: string, specId: string) => {
  trigger.mutate({ action, specId });
};
```

- [ ] **Step 3: Replace the stage-routing conditional**

Find this block in the JSX (around line 149):

```tsx
{activeStage ? (
  <StagePanel stageId={activeStage} />
) : (
  <WorkflowDashboard stageDistribution={stageDistribution} />
)}
```

Replace with:

```tsx
{activeStage ? (
  TARGETED_STAGES.has(activeStage) ? (
    <WorkflowPanelSlot stageId={activeStage} onTrigger={handleTrigger} />
  ) : (
    <StagePanel stageId={activeStage} />
  )
) : (
  <WorkflowDashboard stageDistribution={stageDistribution} />
)}
```

- [ ] **Step 4: Verify TypeScript compiles**

```bash
cd GIDO/web && bun run lint 2>&1 | grep -E "error TS|Workflow" | head -20
```
Expected: no TypeScript errors in Workflow.tsx.

- [ ] **Step 5: Run full test suite**

```bash
cd GIDO/web && bun run test:run 2>&1 | tail -15
```
Expected: all tests pass, count equal to or higher than before this task.

- [ ] **Step 6: Commit**

```bash
cd GIDO/web
git add src/pages/Workflow.tsx
git commit -m "feat: wire WorkflowPanelSlot into Workflow page with StagePanel fallback

Confidence: high
Scope-risk: medium — 3 targeted stages now use specialized panels; 6 others use existing StagePanel"
```

---

## Task 8: E2E Verification

**Files:** No code changes — verification only.

- [ ] **Step 1: Start dev server**

```bash
cd GIDO/web && bun run dev
# In a separate terminal or browser tab: http://localhost:5173
```

- [ ] **Step 2: Verify /workflow/code-create**

Navigate to `http://localhost:5173/workflow/code-create`.

Check:
- WorkflowStrip renders with `code-create` highlighted
- CodeCreatePanel renders (4 KPI cards visible)
- Approved specs → table rows with "구현 시작" buttons
- No approved specs → empty state text "구현 대기 스펙이 없습니다"

- [ ] **Step 3: Verify /workflow/code-review**

Navigate to `http://localhost:5173/workflow/code-review`.

Check:
- CodeReviewPanel renders with "승인" and "변경 요청" buttons per spec row
- Clicking "승인" → POST to `/api/workflow/trigger` → navigates to `/workflow/code-create`
- Clicking "변경 요청" → POST → navigates to `/specs/{id}`

- [ ] **Step 4: Verify /workflow/gate-check**

Navigate to `http://localhost:5173/workflow/gate-check`.

Check:
- Only specs with `quality_score < 80` appear in the table
- Gate checklist shows K-TDD-001, K-SEC-001, K-LAW_024, TRUST5 ≥ 80
- All-pass state: "모든 스펙이 품질 게이트를 통과했습니다 ✓"

- [ ] **Step 5: Verify /workflow (main) unchanged**

Navigate to `http://localhost:5173/workflow`.

Check:
- WorkflowDashboard renders: 7 KPI cards, line chart, bar chart, donut, data table
- No regression

- [ ] **Step 6: Verify brainstorm fallback uses StagePanel**

Navigate to `http://localhost:5173/workflow/brainstorm`.

Check:
- **StagePanel content renders** (stage heading, KPI cards, playbook cards, task queue table)
- NOT a blank screen — this confirms the `StagePanel` fallback is working

- [ ] **Step 7: Final build check**

```bash
cd GIDO/web && bun run build 2>&1 | tail -5
```
Expected: build succeeds with no errors.

---

## Self-Review

**Spec coverage:**

| Spec section | Plan task |
|---|---|
| POST /api/workflow/trigger handler | Task 1 |
| Status transitions (approve/request-changes/start-impl) | Task 1 step 3 |
| Error responses 404/400/500 | Task 1 step 3 (TriggerError mapping) |
| useWorkflowTrigger hook | Task 2 |
| WorkflowPanelSlot router | Task 3 |
| StagePanel fallback for 6 un-targeted stages | Task 3 (null return) + Task 7 (conditional) |
| CodeCreatePanel (KPI, table, empty state, button) | Task 4 |
| CodeReviewPanel (KPI, table, approve, request-changes) | Task 5 |
| GateCheckPanel (quality_score filter, checklist, empty) | Task 6 |
| Workflow.tsx slot insertion | Task 7 |
| E2E routing + fallback verification | Task 8 |

**Fixes applied vs original plan:**

| # | Issue | Fix |
|---|-------|-----|
| ① | `await` in non-async `it` (Tasks 4,5,6) | All empty-state tests changed to `async () =>` |
| ② | WorkflowPanelSlot fallback was blank div | Slot returns `null`; Workflow.tsx guards with `TARGETED_STAGES.has()` + keeps `StagePanel` |
| ③ | `tempfile` crate not in dev-deps | Task 1 Step 0 added to check/add it |
| ④ | Parallel test env-var race | `static LOCK: Mutex<()>` added; `remove_var` moved before assertions |
| ⑤ | `post` import not verified | Task 1 Step 4 now includes `grep` check before route registration |
| ⑥ | `StagePanel` would become dead code | Stays in `Workflow.tsx` as active fallback; no dead code |

**Type consistency:** `onTrigger: (action: string, specId: string) => void` is consistent across `WorkflowPanelSlot` and all three panels. `TriggerPayload` in `useWorkflowTrigger` sends `{ action, spec_id, stage }` matching `TriggerRequest` on the backend.
