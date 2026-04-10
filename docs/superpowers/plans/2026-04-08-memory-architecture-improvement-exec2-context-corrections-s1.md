# Execution Plan 2 — Context + Corrections Migration (S1)

> Parent: `docs/superpowers/plans/2026-04-08-memory-architecture-improvement-master1.md`
> Depends on: S0 complete

## Objective

Migrate context and corrections storage from JSONL to memvid-backed flows without changing user-visible semantics unexpectedly.

## In Scope

- ContextStore migration to memvid-backed storage
- preservation of current Rust-side scoring logic
- existing layer filter/weight semantics preservation only (not new Layered Recall behavior)
- ContextCollectorService async conversion
- correction persistence alignment
- migration from `context.jsonl` and `corrections.jsonl`
- CLI and web consumer alignment
- frontend/API regression verification

## Out of Scope

- retrieval-quality redesign
- search relevance formula changes beyond parity-preserving adaptation
- frontend feature redesign

---

## Primary Files

### Storage / services
- `GIDO/src/muse/context/store.rs`
- `GIDO/src/muse/context/service.rs`
- `GIDO/src/muse/feedback.rs`
- `GIDO/src/muse/migrate.rs`
- shared-store and memvid helpers from S0

### CLI consumers
- `GIDO/src/commands/muse/status.rs`
- `GIDO/src/commands/muse/suggest.rs`

### Web consumers
- `GIDO/src/commands/web/handlers/muse.rs`

### Frontend regression surface
- `GIDO/web/src/api/muse.ts`
- related `GIDO/web/src/pages/Muse*.tsx`

---

## Concrete Work Items

### Task 1 — Migrate ContextStore core operations
Move these operations to memvid-backed behavior:
- open
- store/add
- get
- count
- clear
- layer-scoped retrieval

### Task 2 — Preserve search/scoring semantics
Current search behavior must remain materially consistent:
- layer filtering
- confidence thresholding
- relevance scoring
- layer weighting
- ordering
- token budgeting / truncation

Use memvid for candidate retrieval only; keep Rust-side post-processing where needed.

### Task 3 — Convert ContextCollectorService to async
Update the service boundary so callers no longer assume sync JSONL access.
Document all call sites before editing.

### Task 4 — Migrate corrections path
- introduce a memvid-backed correction storage path
- deprecate or replace standalone JSONL append usage
- ensure `feedback.rs` no longer acts as a hidden JSONL escape hatch

### Task 5 — Migrate legacy files safely
- create `.bak` backups for `context.jsonl` and `corrections.jsonl` before destructive cutover
- import from `context.jsonl`
- import from `corrections.jsonl`
- verify imported data before declaring cutover complete
- keep JSONL files authoritative until memvid import + consumer verification both succeed
- only then switch normal reads/writes to the memvid-backed path
- if migration fails before cutover, restore from `.bak` and keep JSONL authoritative
- if migration fails after cutover begins, restore from `.bak`, disable memvid-backed path for this feature, and abort the cutover

### Task 6 — Align downstream consumers
#### CLI
- `commands/muse/status.rs` must stop treating `context.jsonl` existence as truth
- `commands/muse/suggest.rs` must follow the async/memvid path consistently

#### Web
Preserve semantics for:
- `get_memory_summary`
- `search_memory`
- `search_context`

#### Frontend regression
Confirm `GIDO/web/src/api/muse.ts` and related pages still interpret API responses correctly.

---

## Tests and Verification

### Required evidence
- context/corrections work without JSONL source files present
- migrated search still preserves existing relevance behavior closely enough for parity
- CLI commands still produce correct status/search behavior
- web handlers still return coherent context results
- frontend API consumers remain compatible with response meaning
- rollback from `.bak` is demonstrably possible

### Suggested test targets
- `GIDO/tests/muse_memory_test.rs`
- `GIDO/tests/muse_feedback_test.rs`
- `GIDO/tests/muse_storage_test.rs`
- `GIDO/tests/muse_sync_test.rs`
- targeted CLI/web tests if absent today

---

## Rollback / Safe Failure

If migration fails:
- original JSONL files must be restored from pre-cutover `.bak`
- status/search commands must not silently report success on partial data
- failure state must be explicit rather than half-migrated

---

## Exit Criteria

- [ ] `context.jsonl` and `corrections.jsonl` are no longer required for normal operation
- [ ] ContextStore search preserves the current Rust-side scoring model
- [ ] ContextCollectorService and its important callers are aligned to async/memvid behavior
- [ ] `feedback.rs` no longer leaves corrections on a legacy-only path
- [ ] `commands/muse/status.rs` no longer uses file existence as truth
- [ ] `commands/muse/suggest.rs` follows the migrated path consistently
- [ ] `commands/web/handlers/muse.rs` preserves summary/search behavior
- [ ] API/frontend regression checks pass
- [ ] rollback path from `.bak` is validated
