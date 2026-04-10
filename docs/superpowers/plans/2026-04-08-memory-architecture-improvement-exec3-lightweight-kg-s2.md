# Execution Plan 3 — Lightweight KG (S2)

> Parent: `docs/superpowers/plans/2026-04-08-memory-architecture-improvement-master1.md`
> Depends on: S0 complete
> May run in parallel with S1

## Objective

Add a lightweight, memvid-backed knowledge graph for spec↔code↔belief relations with a deliberately small read model.

## In Scope

- triple model
- UUID-based KG storage URI (`gido://kg/{uuid}`)
- memvid persistence
- in-memory indexes for subject/object/predicate
- load/add/query/query_by_object
- duplicate suppression before append

## Out of Scope

- delete/update semantics
- tombstones
- cross-process uniqueness guarantees
- graph analytics / traversal engine
- repository-wide URI taxonomy cleanup

---

## Primary Files

- new KG module files under `GIDO/src/muse/`
- `GIDO/src/muse/scopes.rs`
- `GIDO/src/muse/memvid_store.rs`
- tests for KG load/query behavior

---

## Concrete Work Items

### Task 1 — Define Triple model
Fields:
- `id`
- `subject`
- `predicate`
- `object`

Storage URI remains separate from payload node URIs.

### Task 2 — Define persistence model
- store triples under `gido://kg/{uuid}`
- load all KG entries from `ScopeRegistry::KG`
- rebuild in-memory indexes on load

### Task 3 — Implement minimal query surface
Support only:
- `add`
- `query(subject, predicate?)`
- `query_by_object(object, predicate?)`

Notes:
- `add` is the only public mutation API in S2
- load/index rebuild are internal support behavior, not public mutation features

### Task 4 — Preserve small-scope semantics
- ignore duplicate add attempts
- no delete path in this sprint
- no write-path expansion beyond append/load/read

### Task 5 — Separate scope, record, and entity URI layers
Document and preserve this distinction:
- **storage scope constant:** `ScopeRegistry::KG` = `gido://kg/`
- **persisted record URI:** `gido://kg/{uuid}`
- **entity URIs:**
  - `gido://spec/{spec_id}`
  - `gido://code/{path}`
  - `gido://sponte/{section}/{key}`

Canonicalization rules:
- `gido://code/{path}` uses repo-relative normalized paths only
- use `/` as separator
- disallow leading `/` and absolute paths
- normalize `.` / `..` before URI generation
- reject any normalized path that escapes the repository-relative namespace
- preserve repository casing; do not force lowercase

If helpers/builders are introduced, keep them separate from storage-scope constants.
`ScopeRegistry` remains storage-scope-only; KG entity URIs belong to dedicated builders.

---

## Tests and Verification

### Required evidence
- load/add/query/query_by_object behave consistently
- duplicate adds do not create duplicate triples in normal single-process flow
- KG storage scope matches `ScopeRegistry::KG`
- payload node URI vocabulary is not confused with storage scope URI

### Suggested test targets
- new focused KG tests under `GIDO/tests/`
- integration tests that load/store triples through MuseStore-backed paths

---

## Risks

- accidental scope creep into delete/update design
- silent confusion between storage URI and payload URI taxonomy
- partial-data tolerance if some stored triples fail to deserialize

Mitigation:
- keep API small
- treat delete as future design work
- surface parsing/consistency behavior explicitly in tests

---

## Exit Criteria

- [ ] KG data persists under `gido://kg/{uuid}`
- [ ] load/add/query/query_by_object all work
- [ ] duplicate add is ignored in the supported single-process flow
- [ ] S2 remains Create/Read only
- [ ] storage URI and payload node URI vocabulary are documented separately
