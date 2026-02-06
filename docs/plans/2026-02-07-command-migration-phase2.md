# Command Migration Phase 2 - Hierarchical Structure Completion

**Date**: 2026-02-07
**Status**: Ready for Implementation
**Approach**: Option A (Immediate deletion, one-shot transformation)

## Overview

Complete the migration of remaining 18 flat commands to hierarchical structure by removing them and integrating their functionality into existing hierarchical commands.

## Architecture

### Before (31 commands total)
- Flat structure with mixed hierarchy
- Duplicate functionality (Init + project init, Dev + code review, etc.)

### After (13 top-level commands)
```
gido
├── spec          (spec management)
├── code          (code: create, review, fix, quality)
├── check         (compliance, quality, security, spec)
├── analyze       (gap, impact, reverse, mapping)
├── project       (init, status, workflow, hada, domain, change)
├── workflow      (plan, status, phase) - NEW category
├── chobo         (PDCA for beginners)
├── tools         (list, install, browser, update, deps, hook, ci, lsp, template, web)
├── util          (search, list, export, watch, idea, changelog)
├── web           (dashboard server)
├── reverse       (code→spec analysis)
└── mapping       (spec-code mapping)
```

## Implementation Method

**Option B: Agent Automation**
- Use Task tool to delegate transformation
- Parallel processing of command categories
- Review and approve changes

## Detailed Implementation

### 1. Tools Category (9 subcommands)

Add to `tools.rs`:
```rust
pub enum ToolsAction {
    // Existing
    List { verbose: bool },
    Install { name: String },
    Uninstall { name: String },

    // New additions
    Browser { #[command(subcommand)] action: BrowserAction },
    Update { #[command(subcommand)] action: UpdateAction },
    Deps { #[command(subcommand)] action: DepsAction },
    Hook { #[command(subcommand)] action: HookAction },
    Ci { #[command(subcommand)] action: CiAction },
    Lsp { #[command(subcommand)] action: LspAction },
    Template { #[command(subcommand)] action: TemplateAction },
    Web { #[command(subcommand)] action: WebAction },
}
```

### 2. Util Category (3 subcommands)

Add to `util.rs`:
```rust
pub enum UtilAction {
    // Existing
    Search { query: String },
    List { target: Option<String> },
    Export { format: String, name: Option<String> },

    // New additions
    Watch { #[command(subcommand)] action: WatchAction },
    Idea { #[command(subcommand)] action: IdeaAction },
    Changelog { #[command(subcommand)] action: ChangelogAction },
}
```

### 3. Code Category (connect handlers)

Update `code.rs`:
```rust
CodeAction::Review { target } => {
    super::dev::handle_dev(super::dev::DevAction::Review { target, security: false })
}
CodeAction::Fix { name, until } => {
    super::fix::handle_fix(super::fix::FixAction::Auto {
        spec: name.unwrap_or_default(),
        max_iterations: 5,
        auto: true
    })
}
```

### 4. Check Category (1 subcommand)

Add to `check.rs`:
```rust
pub enum CheckAction {
    Compliance { file: Option<String> },
    Quality { path: String },
    Security { path: String },
    Spec { name: Option<String> },  // NEW
}
```

### 5. Analyze Category (1 subcommand)

Add to `analyze.rs`:
```rust
pub enum AnalyzeAction {
    Gap { spec: Option<String> },
    Impact { spec: String },
    Reverse { path: Option<String> },
    Mapping { spec: Option<String> },  // NEW
}
```

### 6. Workflow Category (NEW, 3 subcommands)

Create `workflow.rs`:
```rust
pub enum WorkflowAction {
    Plan { spec: Option<String> },
    Status { spec: Option<String> },
    Phase { phase: u32, spec: Option<String> },
}
```

## Files to Modify

| File | Changes |
|------|---------|
| `src/cli.rs` | Remove 18 command variants, add Workflow |
| `src/main.rs` | Remove handler calls for deleted commands |
| `src/commands/code.rs` | Connect dev/fix handlers to Review/Fix |
| `src/commands/tools.rs` | Add 9 subcommands |
| `src/commands/util.rs` | Add 3 subcommands |
| `src/commands/check.rs` | Add Spec subcommand |
| `src/commands/analyze.rs` | Add Mapping subcommand |
| `src/commands/workflow.rs` | CREATE NEW file |

## Commands to Remove

| Remove | Integrated Into |
|--------|-----------------|
| `Init` | `project init` (already exists) |
| `Status` | `project status` (already exists) |
| `Domain` | `project domain` (already exists) |
| `Change` | `project change` (already exists) |
| `Tool` | `tools` (merge) |
| `Browser` | `tools browser` |
| `Update` | `tools update` |
| `Changelog` | `util changelog` |
| `Deps` | `tools deps` |
| `Hook` | `tools hook` |
| `Watch` | `util watch` |
| `Ci` | `tools ci` |
| `Lsp` | `tools lsp` |
| `Plan` | `workflow plan` |
| `Validate` | `check spec` |
| `Progress` | `workflow status` |
| `Dev` | `code review` |
| `Fix` | `code fix` |
| `Idea` | `util idea` |
| `Phase` | `workflow phase` |
| `Autofix` | `code fix` (merge) |
| `Template` | `tools template` |
| `Mapping` | `analyze mapping` |
| `Web` | `tools web` |

## Error Handling & Rollback

**Snapshot before starting:**
```bash
git commit -m "snapshot: before phase2 command migration"
```

**Rollback if needed:**
```bash
git checkout HEAD~1 -- src/cli.rs src/main.rs
cargo build
```

## Testing Strategy

1. **Pre-test**: Record current test count (209 passing)
2. **Build test**: `cargo build` after changes
3. **Unit tests**: `cargo test --lib`
4. **Integration tests**: `cargo test`
5. **Manual verification**: Test 10 key commands

### Manual Test Commands
```bash
gido                          # web dashboard
gido spec list                # spec list
gido code create test-spec    # code create
gido check quality src/       # quality check
gido project status           # project status
gido tools list               # tools list
gido util search "test"       # search
gido workflow plan test-spec  # workflow plan
gido analyze gap test-spec    # gap analysis
gido check spec test-spec     # spec validation
```

## Success Criteria

- [ ] 18 flat commands removed from cli.rs
- [ ] All new subcommands added to respective categories
- [ ] cargo build succeeds
- [ ] All tests pass (209+)
- [ ] Manual test commands work correctly
- [ ] No deprecated warnings (immediate removal)

## Implementation Steps

1. Create snapshot commit
2. Modify cli.rs (remove commands, add Workflow)
3. Modify main.rs (remove handlers)
4. Update commands/* modules
5. Create workflow.rs
6. Run cargo build
7. Run cargo test
8. Manual verification
9. Final commit
