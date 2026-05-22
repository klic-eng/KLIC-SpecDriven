# Execution Plan 4 — URI Taxonomy + Sponte Consistency (S3)

> Parent: `docs/superpowers/plans/2026-04-08-memory-architecture-improvement-master1.md`
> Depends on: S0 complete, and runs after S1/S2 touched-file scope has settled

## Objective

Run the final consistency sweep over files touched by S0-S3, normalizing storage-scope usage while standardizing Sponte on canonical `gido://sponte/` and keeping KG payload-node vocabulary separate from storage-scope constants.

## In Scope

- adoption of `ScopeRegistry` in touched files
- helper/builder usage where trailing slash differences matter
- explicit standardization on canonical Sponte belief URI shapes
- cleanup of ad hoc **storage-scope** literals in S0-S3 touched files
- explicit separation between storage-scope constants and KG payload-node URI builders

## Out of Scope

- repository-wide string cleanup
- backward compatibility for pre-standardization Sponte persisted URIs
- retroactive cleanup of unrelated files

---

## Primary Files

- `GIDO/src/muse/scopes.rs`
- S0-S3 touched backend files
- `GIDO/src/sponte/memvid_beliefs.rs` as canonical section-key reference

---

## Concrete Work Items

### Task 1 — Define the rule for touched files
Any file modified as part of S0-S3 should not introduce new hardcoded **storage-scope** literals where a central constant or builder exists.
If a touched file already contains such literals and an equivalent constant/builder exists, replace them unless the file is listed in the explicit exception ledger for this sprint.

### Task 2 — Standardize canonical Sponte URI shape
Use the canonical belief URI shape consistently, for example:
- `gido://sponte/confirmed/latest`
- `gido://sponte/active/latest`
- `gido://sponte/rejected/latest`

Do not introduce alternative prefixes or mixed section naming within the new canonical scheme.

### Task 3 — Introduce builders only where they reduce drift
Use helpers when they solve real problems such as:
- trailing slash vs no trailing slash
- stable storage-scope URI construction
- stable KG payload-node URI formatting

Rules:
- keep storage-scope constants/builders separate from KG payload-node URI builders
- do not route KG payload-node vocabulary through `ScopeRegistry`
- avoid speculative abstraction

### Task 4 — Define exceptions explicitly
If a file keeps literal strings for migration or readability reasons, document that as an exception rather than pretending the repository is fully normalized.
Documentation requirement:
- either add an inline comment near the retained literal, or
- record the file path, retained literal, and reason in the sprint's explicit exception ledger/PR notes.

---

## Tests and Verification

### Required evidence
- no newly introduced ad hoc storage-scope literals in touched files
- Sponte beliefs remain readable under the canonical `gido://sponte/...` URI shape
- ScopeRegistry/base/helper usage produces the intended storage-scope formats
- KG payload-node URI builders, if introduced, remain separate from storage-scope helpers

### Verification method
Use touched-file inspection plus focused tests; do not claim repository-wide zero literals.
At least one focused test must prove that canonical Sponte belief URIs remain readable after helper/builder adoption.

---

## Risks

- accidental reintroduction of non-canonical Sponte belief URIs
- over-expanding S3 into a repo-wide cleanup campaign
- introducing abstraction that exceeds actual need

Mitigation:
- keep the gate limited to touched files
- preserve explicit exception handling
- review URI changes against the canonical Sponte scheme

---

## Exit Criteria

- [ ] touched files use central constants/builders where appropriate
- [ ] no non-canonical Sponte prefix is introduced once `gido://sponte/` is standardized
- [ ] any remaining literal URI usage is intentional and documented
- [ ] S3 remains a bounded consistency sprint, not a repository-wide cleanup effort
