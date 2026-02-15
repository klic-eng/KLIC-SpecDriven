# CLI Reduction Phase 3: 안내 메시지

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** LLM 호출 CLI 명령어에 deprecation 안내 메시지 추가

**Architecture:** 각 명령어 실행 시 Skills 사용 안내 출력, 기능은 유지

**Tech Stack:** Rust (colored for terminal output), existing command structure

---

## Task 1: Add Deprecation Warnings to Code Commands

**Files:**
- Modify: `GIDO/src/commands/code.rs`

**Step 1: Add deprecation warnings to code subcommands**

Add at the start of each handler function:

```rust
// code create
eprintln!("\n{}", "💡 TIP: For better LLM context, use Claude Code Skill instead:".yellow());
eprintln!("     {}\n", "/gido:code:create".cyan());

// code review
eprintln!("\n{}", "💡 TIP: For interactive review, use Claude Code Skill instead:".yellow());
eprintln!("     {}\n", "/gido:code:review".cyan());

// code fix
eprintln!("\n{}", "💡 TIP: For AI-powered fixes, use Claude Code Skill instead:".yellow());
eprintln!("     {}\n", "/gido:code:fix".cyan());
```

**Step 2: Commit**

```bash
git add GIDO/src/commands/code.rs
git commit -m "feat(cli): add skill tips to code commands

Phase 3 Task 1 of CLI reduction."
```

---

## Task 2: Add Deprecation Warnings to Check Commands

**Files:**
- Modify: `GIDO/src/commands/check.rs`

**Step 1: Add skill tips to check subcommands**

```rust
// check compliance
eprintln!("\n{}", "💡 TIP: For AI-powered compliance check, use Skill instead:".yellow());
eprintln!("     {}\n", "/gido:check:compliance".cyan());

// check quality
eprintln!("\n{}", "💡 TIP: For detailed quality analysis, use Skill instead:".yellow());
eprintln!("     {}\n", "/gido:check:quality".cyan());

// check security
eprintln!("\n{}", "💡 TIP: For comprehensive security check, use Skill instead:".yellow());
eprintln!("     {}\n", "/gido:check:security".cyan());
```

**Step 2: Commit**

```bash
git add GIDO/src/commands/check.rs
git commit -m "feat(cli): add skill tips to check commands

Phase 3 Task 2 of CLI reduction."
```

---

## Task 3: Add Deprecation Warnings to Analyze Commands

**Files:**
- Modify: `GIDO/src/commands/analyze.rs` (or individual files in analyze/)

**Step 1: Add skill tips to analyze subcommands**

```rust
// analyze gap
eprintln!("\n{}", "💡 TIP: For AI-powered gap analysis, use Skill instead:".yellow());
eprintln!("     {}\n", "/gido:analyze:gap".cyan());

// analyze impact
eprintln!("\n{}", "💡 TIP: For AI-powered impact analysis, use Skill instead:".yellow());
eprintln!("     {}\n", "/gido:analyze:impact".cyan());
```

**Step 2: Commit**

```bash
git add GIDO/src/commands/analyze*.rs
git commit -m "feat(cli): add skill tips to analyze commands

Phase 3 Task 3 of CLI reduction."
```

---

## Task 4: Add Deprecation Warnings to Project Commands

**Files:**
- Modify: `GIDO/src/commands/project/mod.rs` or individual handlers

**Step 1: Add skill tips to project subcommands**

```rust
// project plan
eprintln!("\n{}", "💡 TIP: For interactive planning, use Skill instead:".yellow());
eprintln!("     {}\n", "/gido:project:plan".cyan());

// project implement
eprintln!("\n{}", "💡 TIP: For guided implementation, use Skill instead:".yellow());
eprintln!("     {}\n", "/gido:project:implement".cyan());

// project status
eprintln!("\n{}", "💡 TIP: For detailed status, use Skill instead:".yellow());
eprintln!("     {}\n", "/gido:project:status".cyan());
```

**Step 2: Commit**

```bash
git add GIDO/src/commands/project/
git commit -m "feat(cli): add skill tips to project commands

Phase 3 Task 4 of CLI reduction."
```

---

## Task 5: Update DEPRECATION.md with Migration Guide

**Files:**
- Modify: `GIDO/DEPRECATION.md`

**Step 1: Add migration examples**

Add detailed migration examples for each deprecated command:

```markdown
## Migration Examples

### Code Generation

**Before:**
```bash
gido code create user-auth --tier mvp
```

**After (using Skill):**
```
User: /gido:code:create user-auth

AI: .gido/specs/user-auth/ 스펙을 확인했습니다. 8개의 MUST 요구사항이 있습니다.
    어떤 티어까지 구현할까요? (MVP/Core/Product)

User: MVP

AI: MVP 티어 5개 작업으로 분해했습니다...
```

**Benefits:**
- Full LLM context for better code generation
- Interactive TDD workflow
- Can ask questions during implementation
```

**Step 2: Commit**

```bash
git add GIDO/DEPRECATION.md
git commit -m "docs: add migration examples to DEPRECATION.md

Phase 3 Task 5 of CLI reduction."
```

---

## Task 6: Update Plan Document

**Files:**
- Modify: `docs/plans/2026-02-15-cli-reduction-plan.md`

**Step 1: Mark Phase 3 tasks as in progress/completed**

**Step 2: Commit**

```bash
git add docs/plans/2026-02-15-cli-reduction-plan.md
git commit -m "docs: update CLI reduction plan with Phase 3 progress"
```

---

## Summary

| Task | Files Changed | Description |
|------|---------------|-------------|
| 1. Code commands | 1 | Add skill tips |
| 2. Check commands | 1 | Add skill tips |
| 3. Analyze commands | 1-2 | Add skill tips |
| 4. Project commands | 1 | Add skill tips |
| 5. DEPRECATION.md | 1 | Add migration examples |
| 6. Plan doc | 1 | Track Phase 3 progress |

## Verification

```bash
# Test deprecation messages
cd GIDO && cargo run -- code create test-spec
cd GIDO && cargo run -- check compliance test-file.rs
cd GIDO && cargo run -- analyze gap test-spec
cd GIDO && cargo run -- project plan test-spec

# Should show skill tips before command output
```
