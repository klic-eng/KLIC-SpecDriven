# Execution Plan 1 — Foundation (S0)

> Parent: `docs/superpowers/plans/2026-04-08-memory-architecture-improvement-master1.md`
> Source design: `docs/superpowers/specs/2026-04-08-memory-architecture-improvement-design.md`

## Objective

Create the storage foundation required by all later work:
- shared MuseStore acquisition for `knowledge.muse`
- ScopeRegistry adoption in touched files
- validation of existing ScopeIndex behavior
- safer sync/async boundary handling around `sync_bridge`

## In Scope

- `knowledge.muse` access consolidation across **MuseStore** call sites only
- preserve separate `SponteStore` files and behavior
- formalize `ScopeRegistry` usage for touched files
- validate current `ScopeIndex` against real behavior
- define/implement repo-local `search_full` in `MuseStore` as an S0 support primitive for S1

## Out of Scope

- changing `SponteStore` storage model
- redesigning `ScopeIndex`
- memvid-core changes
- JSONL migration itself

---

## Primary Files

- `GIDO/src/muse/shared_store.rs`
- `GIDO/src/muse/memvid_store.rs`
- `GIDO/src/muse/scope_index.rs`
- `GIDO/src/muse/scopes.rs`
- `GIDO/src/muse/memory_provider.rs`
- touched callers currently opening `knowledge.muse`

## Concrete Work Items

### Task 1 — Audit and classify current open paths
- identify all current `open_or_create()` paths
- classify:
  - MuseStore on `knowledge.muse`
  - SponteStore on track-local `.sponte`
  - test-only temporary stores
- convert only the first class to shared acquisition

### Task 2 — Finalize shared MuseStore acquisition contract
Pick one implementation-safe contract:
- async shared acquisition, or
- sync-safe explicit initialization path.

Rules:
- do not keep a fake sync wrapper over async `OnceCell::get_or_try_init`
- document failure/retry behavior
- preserve test isolation using direct temp-store creation

### Task 3 — Adopt ScopeRegistry in foundation-touched files ✅ DONE
- replace hardcoded MUSE scope strings in files touched by S0 itself → memory.rs, memory_provider.rs, sync.rs, evolve.rs, migrate.rs
- keep Sponte legacy namespace unchanged → untouched
- use base/builder helpers where trailing slash differences matter → `ScopeRegistry::base()` (const fn) in migrate.rs
- leave cross-sprint final normalization to S3 → remaining non-S0 files deferred

### Task 4 — Validate existing ScopeIndex behavior ✅ DONE
- confirm startup build correctness → `test_startup_build_matches_actual_frames`
- confirm `put_and_commit()` updates index after commit → `test_put_then_add_frame_updates_index`
- confirm `get_by_scope()` returns the same frame set as manual timeline scan → `test_index_matches_manual_timeline_scan` + `test_get_by_scope_matches_timeline_scan`
- document the narrow in-flight visibility window correctly → added to scope_index.rs module doc
- bonus: found and fixed `import_jsonl` bug (was using put+commit, not put_and_commit)

### Task 5 — Harden `sync_bridge` ✅ DONE
- prevent use from an entered Tokio runtime context → `Handle::try_current()` guard
- clarify fail-fast semantics → returns `Result` instead of panicking
- avoid overstating safety guarantees → documented limitations (no async-std/smol detection)

### Task 6 — Deliver `search_full` as an S0 support primitive ✅ DONE
Implemented `MuseStore::search_full()` — search then fetch full payload for each hit.
Rules:
- keep it narrowly scoped to “search, then fetch full payload”
- do not require `memvid-core` API changes
- do not move this ownership into S1 after S0 starts

---

## Tests and Verification

### Required evidence
- targeted Rust tests for shared store behavior
- ScopeIndex correctness test against manual timeline scan
- touched-file grep/check confirms scope constants adopted where required
- tests prove SponteStore behavior unchanged
- any `sync_bridge` fail-fast path is covered by focused tests

### Suggested test targets
- `GIDO/tests/muse_memory_test.rs`
- `GIDO/tests/muse_storage_test.rs`
- `GIDO/tests/muse_sync_test.rs`
- focused new tests near `shared_store` / `memvid_store` if needed

---

## Rollback / Safe Failure

If shared-store acquisition fails:
- fail clearly before partial migration continues
- treat any temporary old direct-open path as a **migration aid only**, not proof that mixed-mode access is generally safe
- define one explicit cutover point where the fallback path is removed after validation
- prove rollback path by test or focused fallback exercise

---

## Exit Criteria

- [x] all `knowledge.muse` production call sites use the chosen shared acquisition path
- [x] SponteStore remains excluded from the singleton path
- [x] touched files use `ScopeRegistry` constants instead of ad hoc MUSE scope literals
- [x] ScopeIndex correctness is verified against manual frame discovery
- [x] `sync_bridge` behavior is fail-fast for invalid runtime usage
- [x] test isolation still uses direct temp stores
- [x] `search_full` primitive available for S1 consumption
