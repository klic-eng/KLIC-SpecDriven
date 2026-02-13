# Uncommitted Code Review Report (HEAD vs Working Tree)

- Scope: `git diff --name-only HEAD` (working tree changes not yet committed)
- Date: 2026-02-13 (local)
- Change volume: 91 files changed (many documentation/skill markdown expansions; some Rust + TSX logic updates)

## Commit Gate

- Status: BLOCK
- Reason: CRITICAL compliance/security gap in PII filtering logic (details below)

## Checks Performed

- Changed file inventory: `git diff --name-only HEAD`
- Patch review for key code files: `git diff HEAD -- <path>`
- Secret scan (working tree + diff): patterns for common API keys/tokens/private keys
- Frontend XSS scan: `dangerouslySetInnerHTML`/`innerHTML` usage in `GIDO/web/src`
- Quality heuristics: file length (>800 lines), TODO/FIXME/console usage, duplication risk

## Findings

### CRITICAL

1) PII detection exists but can still allow sensitive info to reach LLM

- Location: `GIDO/src/llm/executor.rs:149`
- Location: `GIDO/src/llm/executor.rs:277`
- Location (source of truth for severity): `GIDO/src/compliance/pii_filter.rs:46`

Issue description:

- `pii_filter::check_pii(&prompt)` correctly detects multiple PII types and assigns severity (`Absolute`, `Critical`, `High`).
- In `GIDO/src/llm/executor.rs`, the enforcement is implemented as two hardcoded allow/block lists:
  - “ABSOLUTE” block list (execute): `GIDO/src/llm/executor.rs:153`
  - “경고 PII” block list (execute): `GIDO/src/llm/executor.rs:181`
  - Same pattern repeated for SSE events: `GIDO/src/llm/executor.rs:280` and `GIDO/src/llm/executor.rs:305`
- This enforcement list is incomplete vs the actual severities in `GIDO/src/compliance/pii_filter.rs`:
  - `MedicalInfo` and `HealthCheckup` are classified as `Absolute` in `GIDO/src/compliance/pii_filter.rs:71` but are NOT in the “ABSOLUTE” block list in `GIDO/src/llm/executor.rs:155`.
  - `ContractInfo` is classified as `Critical` in `GIDO/src/compliance/pii_filter.rs:77` but is NOT present in any block list in `GIDO/src/llm/executor.rs:181`.
  - `PhoneNumber` / `Email` / `Address` are detected with `High` severity in `GIDO/src/compliance/pii_filter.rs:89`. In `GIDO/src/llm/executor.rs`, these types are not handled at all; if only `High` PII is present, the code will pass the prompt to the LLM silently (because `pii_result.has_pii` is true but neither `.any(matches!(...))` branch matches).

Security/compliance impact:

- Prompts containing medical data (absolute) can be sent to the LLM despite being detected.
- Prompts containing contract-related information (critical) can be sent to the LLM despite being detected.
- Prompts containing phone/email/address (high) can be sent to the LLM without any warning.

Suggested fix (minimal + consistent with existing model):

- Replace hardcoded type lists with severity-driven enforcement:
  - Block if `!pii_result.allow_ai_input` (computed in `GIDO/src/compliance/pii_filter.rs:536`).
  - If `pii_result.has_pii && pii_result.allow_ai_input`, return a user-visible warning (or SSE warning event) instead of silently continuing.

### HIGH

1) Non-standard module import via `#[path = "../compliance/pii_filter.rs"]`

- Location: `GIDO/src/llm/executor.rs:12`

Issue description:

- Using `#[path = "../compliance/pii_filter.rs"] mod pii_filter;` bypasses the normal crate module structure.
- Risks:
  - Creates a second compilation unit of the same source if it is also declared normally elsewhere, causing duplicated types/logic and potential divergence.
  - Makes refactoring and module boundaries harder to maintain.

Suggested fix:

- Expose `check_pii()` via `crate::compliance::pii_filter` (or re-export from `GIDO/src/compliance/mod.rs`) and import it normally.

2) Large file size threshold exceeded

- Location: `GIDO/src/compliance/constitution.rs` (1058 LOC)

Issue description:

- File exceeds the 800-line heuristic threshold and concentrates many rule-check functions.
- While the current change appears to be mostly identifier renaming (`KLAW_*` -> `K-LAW_*`), this file’s size increases the risk of regressions and makes review harder.

Suggested fix:

- Split into modules by chapter/category (e.g., `gido_rules.rs`, `k_law_rules.rs`, `remediation.rs`) and keep a small `mod.rs` aggregator.

### MEDIUM

1) Duplication of PII enforcement logic

- Location: `GIDO/src/llm/executor.rs:149` and `GIDO/src/llm/executor.rs:277`

Issue description:

- The same PII filtering logic is duplicated across `execute()` and `execute_with_events()`.
- This duplication already caused a mismatch between the PII module’s severity model and the enforcement list.

Suggested fix:

- Extract a single helper function returning an “allow / block + message” decision, and reuse it for both sync + SSE paths.

2) Brittle string range comparisons in UI grouping

- Location: `GIDO/web/src/pages/Constitution.tsx:250`

Issue description:

- Grouping uses lexicographic comparisons like `id >= 'K-LAW_010' && id <= 'K-LAW_019'`.
- This is fragile if ID formats change (padding, separators, additional prefixes).

Suggested fix:

- Parse the numeric suffix and compare as integers (or use an explicit prefix map for each chapter range).

3) Non-source runtime artifact change

- Location: `.gido/web.pid:1`

Issue description:

- PID file changed from `280917` to `841` and has no newline at EOF.
- PID files are runtime artifacts and should generally not be committed.

Suggested fix:

- Ensure `.gido/web.pid` is git-ignored (or excluded from release/PR commits).

### LOW

1) Missing newline at EOF (formatting)

- Location: `.gido/data/trends/global.json:1` (shows `\ No newline at end of file` in diff)
- Location: `.gido/web.pid:1`

2) “Secret-like” placeholder strings in repository

- Observation: The repo contains documentation/tests/examples that mention fake `sk-...` / `ghp_...`-like patterns.
- Risk: Some automated secret scanners may flag these even when they are clearly placeholders.

Suggested fix:

- Keep placeholders obviously non-real (e.g., `sk-...` instead of `sk-<long_alnum>`) or mark them in a way your scanner ignores.

## Overall Assessment

- The bulk of changes are identifier normalization (`KLAW_*` -> `K-LAW_*`) across templates, docs, and UI.
- The only behavior-affecting change is the new PII gate in `GIDO/src/llm/executor.rs`, but its current enforcement is incomplete and can still leak sensitive prompt content to an LLM.
