# 2026-02-16 Architecture Remediation Tickets

## Scope

- This document records the agreed 10 execution tickets.
- Assumptions applied:
  - Web module is not for external public service.
  - High route concentration in web module is intentional.
  - Current service layer is mostly dashboard output and not a required core boundary.

## Ticket 1 - Canonical Spec ID Rule

- Goal: Define one canonical requirement ID grammar used by CLI/Web/analysis modules.
- Target files:
  - `GIDO/src/commands/spec/parse.rs`
  - `GIDO/src/commands/gap.rs`
  - `GIDO/src/commands/web/helpers.rs`
  - `GIDO/src/commands/web/handlers/analysis/sync.rs`
- Done criteria: One shared rule is documented and all four modules follow it.

## Ticket 2 - Template-Based Test Fixtures

- Goal: Add fixtures copied from shipped requirement templates.
- Target files/directories:
  - `GIDO/tests/`
  - `GIDO/marketplace/plugins/gido/templates/gido/requirements.md`
- Done criteria: At least 3 fixture variants (MVP/Core/Product) exist and are reusable by parser tests.

## Ticket 3 - Fix `spec parse` ID Extraction

- Goal: Accept multi-segment IDs and remove synthetic fallback behavior.
- Target file:
  - `GIDO/src/commands/spec/parse.rs`
- Done criteria:
  - IDs like `G-COR-CONST-001`, `G-SFR-AUTH-001` parse correctly.
  - Fallback `G-S-REQ-*` is removed or strictly limited to explicit legacy mode.

## Ticket 4 - Fix `gap` Requirement Extraction

- Goal: Make `gap` extraction compatible with real template body format.
- Target file:
  - `GIDO/src/commands/gap.rs`
- Done criteria:
  - Not limited to `### ID: Title` pattern.
  - Template-style requirement lines are counted.
  - `0 requirements => 100% match` behavior is removed.

## Ticket 5 - Align Web Sync Parser

- Goal: Ensure web sync parser produces the same requirement ID set as CLI parser.
- Target files:
  - `GIDO/src/commands/web/handlers/analysis/sync.rs`
  - `GIDO/src/commands/web/helpers.rs`
- Done criteria: Same spec input yields identical requirement ID set between CLI and web sync path.

## Ticket 6 - Cross-Path Parser Consistency Tests

- Goal: Add consistency tests across parse paths.
- Target directory:
  - `GIDO/tests/`
- Done criteria: `spec parse` / `gap` / `web sync` all pass a shared consistency test with identical ID sets.

## Ticket 7 - Single Source of Truth for Plugin Assets

- Goal: Declare one authoritative plugin source and demote the other to generated mirror.
- Target files:
  - `GIDO/src/utils.rs`
  - `GIDO/src/commands/init.rs`
  - `GIDO/src/commands/spec/templates.rs`
- Done criteria: Source-of-truth policy is explicit in code and runtime lookup follows that policy.

## Ticket 8 - Plugin Drift Check

- Goal: Add automation that fails when plugin trees diverge.
- Target paths:
  - `.gido/hooks/`
  - `GIDO/` (checker command/script location)
- Done criteria: One command/script compares `.gido/plugins/gido` and `GIDO/marketplace/plugins/gido` and fails on diff.

## Ticket 9 - Service Layer Cleanup

- Goal: Remove or demote non-essential service-layer/status surfaces.
- Target files/directories:
  - `GIDO/src/services/`
  - `GIDO/src/commands/web/handlers/service_status.rs`
  - `GIDO/src/commands/web/mod.rs`
- Done criteria:
  - `/api/service-status` is removed, or explicitly marked stub-only.
  - Unused service modules are removed or clearly tagged as legacy/non-core.

## Ticket 10 - Docs and Policy Sync

- Goal: Synchronize repository docs with the above architecture decisions.
- Target files:
  - `CLAUDE.md`
  - `GIDO/README.md`
  - `GIDO/DEPRECATION.md` (if impacted)
- Done criteria:
  - Policy text matches implementation for parser rule, plugin source-of-truth, and service-layer stance.
  - No contradictory guidance remains.

## Suggested Execution Order

1. Tickets 1-6 (correctness first: parser and consistency)
2. Tickets 7-8 (asset source integrity)
3. Ticket 9 (service-layer cleanup)
4. Ticket 10 (documentation and policy lock-in)
