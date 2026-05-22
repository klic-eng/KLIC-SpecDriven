# Memory Architecture Improvement Master Plan (master1)

> Source design: `docs/superpowers/specs/2026-04-08-memory-architecture-improvement-design.md`
> Scope: planning only, no implementation details beyond execution boundaries and gates.

## Goal

Implement the approved memory-architecture improvements in 4 executable tracks with one master plan:

- **S0** Shared MuseStore + ScopeIndex + ScopeRegistry
- **S1** ContextStore + Corrections → memvid
- **S2** Lightweight KG
- **S3** URI Taxonomy + Sponte consistency

Deferred explicitly:

- Layered Recall
- Korean FTS
- memvid-core changes

---

## Final Scope Boundary

### Included
- `knowledge.muse` shared-store foundation for MUSE paths only
- Existing `ScopeIndex` reuse and validation
- Scope constant adoption in touched files
- Context/corrections migration from JSONL to memvid
- CLI/web consumer alignment after migration
- Lightweight KG with **Create/Read only**
- Sponte namespace standardization to canonical `gido://sponte/`

### Excluded
- KG delete/update semantics
- repo-wide URI string cleanup beyond touched files
- new tokenizer / Korean morphology indexing
- tag-aware Layered Recall promotion system
- any `memvid-core` API extension

---

## Dependency Graph

```text
S0 ─→ S1
 ├─→ S2
 └─→ S3
```

Rules:
- **S0 is mandatory first.**
- **S2 may start after S0 and run in parallel with S1.**
- **S3 is a final consistency sweep** over files touched by S0-S3, so it should run **after S1 and S2 scopes have settled**.

Recommended execution order:
1. S0
2. S1
3. S2 (parallel-capable after S0)
4. S3 (final sweep after S1/S2)

---

## Cross-Cutting Decisions

### 1. Shared MuseStore API shape is still an implementation decision
The design intentionally leaves the final shared-store API shape open:
- async acquisition path, or
- sync-safe explicit initialization path.

Do **not** assume `tokio::sync::OnceCell::get_or_try_init` can be used directly from a sync API.

### 2. ScopeIndex is reused, not redesigned
The current implementation already provides O(k) `get_by_scope()` behavior. S0 validates and adopts it; it does not re-invent it.

### 3. `sync_bridge` is fail-fast, not “proven safe”
If retained, the bridge is guarded against entered Tokio runtime misuse. That guard only prevents an invalid call pattern; it is not a blanket safety proof.

### 4. S1 must preserve retrieval quality
Context migration is not complete unless existing Rust-side scoring behavior remains materially intact.

### 5. S2 stays intentionally small
KG scope is append/load/query only:
- `add`
- `query`
- `query_by_object`

Delete/update moves to future design only if storage semantics are formalized.

### 6. S3 is touched-file cleanup, not repository purification
S0 converts foundation files it must touch. S1/S2 convert files they must touch. S3 then performs the **final consistency sweep** across files changed by S0-S3.
Existing legacy files are only cleaned if they are touched or if explicit compatibility-safe builders are introduced.

---

## Repo Touchpoints

### Core backend
- `GIDO/src/muse/shared_store.rs`
- `GIDO/src/muse/memvid_store.rs`
- `GIDO/src/muse/scope_index.rs`
- `GIDO/src/muse/scopes.rs`
- `GIDO/src/muse/memory_provider.rs`
- `GIDO/src/muse/context/store.rs`
- `GIDO/src/muse/context/service.rs`
- `GIDO/src/muse/feedback.rs`
- `GIDO/src/muse/migrate.rs`

### CLI / Web consumers
- `GIDO/src/commands/muse/status.rs`
- `GIDO/src/commands/muse/suggest.rs`
- `GIDO/src/commands/web/handlers/muse.rs`

### Sponte compatibility reference
- `GIDO/src/sponte/memvid_beliefs.rs`

### Frontend/API regression targets
- `GIDO/web/src/api/muse.ts`
- related `GIDO/web/src/pages/Muse*.tsx`

---

## Validation Strategy

Every execution doc must define:
- touched files
- test targets
- rollback or safe-failure behavior where migration exists
- explicit exit criteria

Global minimum evidence before completion:
- Rust tests relevant to the touched area pass
- no design-scope violation introduced
- CLI/web behavior remains consistent where required
- canonical `gido://sponte/...` namespace is used consistently
- backward compatibility for pre-standardization Sponte persisted URIs is not required unless a later plan explicitly reintroduces it

---

## 5-Document Set

1. `docs/superpowers/plans/2026-04-08-memory-architecture-improvement-master1.md`
2. `docs/superpowers/plans/2026-04-08-memory-architecture-improvement-exec1-foundation-s0.md`
3. `docs/superpowers/plans/2026-04-08-memory-architecture-improvement-exec2-context-corrections-s1.md`
4. `docs/superpowers/plans/2026-04-08-memory-architecture-improvement-exec3-lightweight-kg-s2.md`
5. `docs/superpowers/plans/2026-04-08-memory-architecture-improvement-exec4-uri-taxonomy-sponte-s3.md`

---

## Exit Criteria for the Plan Set

- [ ] The four execution docs match S0-S3 exactly
- [ ] S0 is clearly marked as prerequisite
- [ ] S1 includes CLI + web consumers, not just store/service internals
- [ ] S2 is explicitly limited to Create/Read
- [ ] S3 is explicitly limited to touched-file scope cleanup + legacy compatibility
- [ ] deferred work remains deferred
