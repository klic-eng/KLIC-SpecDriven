# CLI Reduction Phase 1 Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Reduce CLI commands from 40+ to 12 by removing LLM-based commands and integrating utility commands.

**Architecture:** CLI handles file operations only; LLM work moves to Claude Code Skills.

**Tech Stack:** Rust (clap for CLI), existing command structure preserved

---

## Task 1: Remove `--questions` Option from `spec new`

**Files:**
- Modify: `GIDO/src/commands/spec/mod.rs:34-36`
- Modify: `GIDO/src/commands/spec/mod.rs:90,97`
- Modify: `GIDO/src/commands/spec/new.rs:14`
- Modify: `GIDO/src/commands/spec/new.rs:145-152`
- Modify: `GIDO/src/commands/spec/new.rs:297-377` (delete)

**Step 1: Remove `--questions` flag from SpecAction enum**

```rust
// File: GIDO/src/commands/spec/mod.rs
// DELETE lines 34-36:
        /// (Deprecated) 대화형 요구사항 도출 - --chobo 권장
        #[arg(long, hide = true)]
        questions: bool,
```

**Step 2: Remove `questions` from pattern match**

```rust
// File: GIDO/src/commands/spec/mod.rs
// CHANGE line 90-97:
// FROM:
        SpecAction::New { name, template, chobo, interactive, questions, auto_classify, scan_path } => {
            if chobo {
                // chobo new로 위임
                crate::commands::chobo::new::handle_new(&name)
            } else if interactive {
                interactive::handle_interactive_new(&name, auto_classify, &scan_path)
            } else {
                new::handle_new(&name, template, questions, auto_classify, &scan_path)
            }
        },
// TO:
        SpecAction::New { name, template, chobo, interactive, auto_classify, scan_path } => {
            if chobo {
                // chobo new로 위임
                crate::commands::chobo::new::handle_new(&name)
            } else if interactive {
                interactive::handle_interactive_new(&name, auto_classify, &scan_path)
            } else {
                new::handle_new(&name, template, auto_classify, &scan_path)
            }
        },
```

**Step 3: Remove `questions` parameter from handle_new function**

```rust
// File: GIDO/src/commands/spec/new.rs
// CHANGE line 14:
// FROM:
pub fn handle_new(name: &str, template: Option<String>, questions: bool, auto_classify: bool, scan_path: &str) -> Result<(), String> {
// TO:
pub fn handle_new(name: &str, template: Option<String>, auto_classify: bool, scan_path: &str) -> Result<(), String> {
```

**Step 4: Remove questions branch in handle_new**

```rust
// File: GIDO/src/commands/spec/new.rs
// CHANGE lines 144-152:
// FROM:
    // 대화형 질문 모드 (deprecated, --chobo 권장)
    let (description, requirements) = if questions {
        collect_interactive_questions(name)?
    } else {
        // prompt_description와 prompt_basic_requirements는 비대화형 환경을 처리함
        let desc = prompt_description(name)?;
        let reqs = prompt_basic_requirements(name)?;
        (desc, reqs)
    };
// TO:
    // prompt_description와 prompt_basic_requirements는 비대화형 환경을 처리함
    let description = prompt_description(name)?;
    let requirements = prompt_basic_requirements(name)?;
```

**Step 5: Delete collect_interactive_questions function**

```rust
// File: GIDO/src/commands/spec/new.rs
// DELETE lines 297-377 (entire collect_interactive_questions function)
```

**Step 6: Build and verify**

Run: `cd GIDO && cargo build`
Expected: No compilation errors

**Step 7: Run tests**

Run: `cd GIDO && cargo test`
Expected: All tests pass

**Step 8: Commit**

```bash
cd GIDO && git add src/commands/spec/mod.rs src/commands/spec/new.rs
git commit -m "refactor(cli): remove deprecated --questions option from spec new

The --questions option was deprecated in favor of --chobo.
Users should use Claude Code skills for interactive requirements gathering."
```

---

## Task 2: Add Deprecation Message to `gido amen`

**Files:**
- Modify: `GIDO/src/commands/amen/mod.rs:27-46`

**Step 1: Add deprecation warning at function start**

```rust
// File: GIDO/src/commands/amen/mod.rs
// INSERT after line 27 (after opening brace of handle_amen):
    // Deprecation warning
    eprintln!("\n{}", "⚠️  DEPRECATION WARNING".yellow().bold());
    eprintln!("{}", "   This command has been moved to Claude Code Skills.".yellow());
    eprintln!("\n   Use instead:");
    eprintln!("     {}", "/gido:code:create".cyan());
    eprintln!("\n   Benefits:");
    eprintln!("     - Full LLM context for better code generation");
    eprintln!("     - Interactive TDD workflow");
    eprintln!("     - Better error handling");
    eprintln!("\n   See: .gido/plugins/gido/skills/gido:code:create.md\n");
```

**Step 2: Import colored if not already present**

```rust
// File: GIDO/src/commands/amen/mod.rs
// Line 16 already has: use colored::Colorize;
// No change needed
```

**Step 3: Build and verify**

Run: `cd GIDO && cargo build`
Expected: No compilation errors

**Step 4: Test deprecation message**

Run: `cd GIDO && cargo run -- amen test-spec`
Expected: Shows deprecation warning, then proceeds with command

**Step 5: Commit**

```bash
cd GIDO && git add src/commands/amen/mod.rs
git commit -m "feat(cli): add deprecation warning to amen command

Users are guided to use /gido:code:create skill instead.
The command still works but shows a warning message."
```

---

## Task 3: Add `--filter` Option to `spec list`

**Files:**
- Modify: `GIDO/src/commands/spec/mod.rs:52-57`
- Modify: `GIDO/src/commands/spec/list.rs:9`
- Modify: `GIDO/src/commands/spec/list.rs:38` (loop)

**Step 1: Add filter option to SpecAction::List**

```rust
// File: GIDO/src/commands/spec/mod.rs
// CHANGE lines 52-57:
// FROM:
    /// 스펙 목록 조회
    List {
        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
    },
// TO:
    /// 스펙 목록 조회
    List {
        /// 상세 정보 표시
        #[arg(short, long)]
        verbose: bool,
        /// 필터 키워드 (스펙명 검색)
        #[arg(short, long)]
        filter: Option<String>,
    },
```

**Step 2: Update handle_spec for new filter parameter**

```rust
// File: GIDO/src/commands/spec/mod.rs
// CHANGE line 101:
// FROM:
        SpecAction::List { verbose } => list::handle_list(verbose),
// TO:
        SpecAction::List { verbose, filter } => list::handle_list(verbose, filter.as_deref()),
```

**Step 3: Update handle_list function signature**

```rust
// File: GIDO/src/commands/spec/list.rs
// CHANGE line 9:
// FROM:
pub fn handle_list(verbose: bool) -> Result<(), String> {
// TO:
pub fn handle_list(verbose: bool, filter: Option<&str>) -> Result<(), String> {
```

**Step 4: Add filter logic to handle_list**

```rust
// File: GIDO/src/commands/spec/list.rs
// AFTER line 36 (after println!("\n  총 {} 개 스펙\n", specs.len().to_string().cyan());)
// ADD:

    // Filter specs if filter is provided
    let filtered_specs: Vec<_> = if let Some(keyword) = filter {
        specs.into_iter()
            .filter(|(_, name)| name.to_lowercase().contains(&keyword.to_lowercase()))
            .collect()
    } else {
        specs
    };

    if filtered_specs.is_empty() && filter.is_some() {
        println!("  {} '{}' 검색 결과 없음", "⚠".yellow(), filter.unwrap());
        return Ok(());
    }

// CHANGE the loop to use filtered_specs:
// FROM: for (path, name) in specs {
// TO:   for (path, name) in &filtered_specs {
```

**Step 5: Build and verify**

Run: `cd GIDO && cargo build`
Expected: No compilation errors

**Step 6: Test filter option**

Run: `cd GIDO && cargo run -- spec list --filter auth`
Expected: Shows only specs containing "auth" in name

**Step 7: Commit**

```bash
cd GIDO && git add src/commands/spec/mod.rs src/commands/spec/list.rs
git commit -m "feat(cli): add --filter option to spec list

Replaces 'gido util search' for basic spec name filtering."
```

---

## Task 4: Add `spec export` Command

**Files:**
- Modify: `GIDO/src/commands/spec/mod.rs:85` (add new variant)
- Modify: `GIDO/src/commands/spec/mod.rs:104-108` (add handler)
- Create: `GIDO/src/commands/spec/export.rs`

**Step 1: Add Export variant to SpecAction enum**

```rust
// File: GIDO/src/commands/spec/mod.rs
// ADD after Parse variant (line 84), before closing brace:

    /// 스펙 내보내기
    Export {
        /// 내보낼 스펙 (없으면 전체)
        name: Option<String>,
        /// 출력 형식 (json, markdown, html, csv)
        #[arg(short, long, default_value = "markdown")]
        format: String,
        /// 출력 파일
        #[arg(short, long)]
        output: Option<String>,
    },
```

**Step 2: Create export.rs module**

```rust
// File: GIDO/src/commands/spec/export.rs
//! 스펙 내보내기

use colored::Colorize;
use std::fs;

use super::helpers::get_specs_base_dir;

/// 스펙 내보내기
pub fn handle_export(name: Option<&str>, format: &str, output: Option<&str>) -> Result<(), String> {
    println!("\n{}", "═══════════════════════════════════════════════".cyan());
    println!("{}", "       📤 스펙 내보내기".cyan().bold());
    println!("{}", "═══════════════════════════════════════════════".cyan());

    let specs_dir = get_specs_base_dir();

    if let Some(spec_name) = name {
        // Export single spec
        let spec_dir = specs_dir.join(spec_name);
        if !spec_dir.exists() {
            return Err(format!("스펙이 존재하지 않습니다: {}", spec_name));
        }
        export_spec(&spec_dir, spec_name, format, output)?;
    } else {
        // Export all specs
        let mut count = 0;
        if let Ok(entries) = fs::read_dir(&specs_dir) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    if let Some(spec_name) = entry.file_name().to_str() {
                        export_spec(&entry.path(), spec_name, format, output.as_ref().map(|s| s.as_str()))?;
                        count += 1;
                    }
                }
            }
        }
        println!("\n  {} {} 개 스펙 내보내기 완료", "✓".green(), count);
    }

    Ok(())
}

fn export_spec(spec_dir: &std::path::Path, name: &str, format: &str, output: Option<&str>) -> Result<(), String> {
    let req_path = spec_dir.join("requirements.md");
    if !req_path.exists() {
        return Ok(()); // Skip specs without requirements
    }

    let content = fs::read_to_string(&req_path).map_err(|e| e.to_string())?;

    let (output_content, ext) = match format {
        "json" => {
            // Simple JSON export
            (format!("{{\"name\": \"{}\", \"content\": {}}}", name, serde_json::to_string(&content).unwrap_or_default()), "json")
        }
        "html" => {
            (format!("<html><head><title>{}</title></head><body><pre>{}</pre></body></html>", name, content), "html")
        }
        "csv" => {
            (format!("name,content\n\"{}\",\"{}\"", name, content.replace("\"", "\"\"")), "csv")
        }
        _ => {
            (content, "md")
        }
    };

    if let Some(out_path) = output {
        let out_file = if out_path.contains("{}") {
            out_path.replace("{}", name)
        } else {
            format!("{}_{}.{}", out_path.trim_end_matches(std::path::MAIN_SEPARATOR), name, ext)
        };
        fs::write(&out_file, output_content).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("  {} {} → {}", "✓".green(), name, out_file);
    } else {
        println!("\n  {} {}:", "📄".cyan(), name);
        println!("{}", output_content);
    }

    Ok(())
}
```

**Step 3: Add export module to mod.rs**

```rust
// File: GIDO/src/commands/spec/mod.rs
// ADD after line 15 (after pub mod templates;):
pub mod export;
```

**Step 4: Add handler case in handle_spec**

```rust
// File: GIDO/src/commands/spec/mod.rs
// ADD before the closing brace of match (around line 107):
        SpecAction::Export { name, format, output } => {
            export::handle_export(name.as_deref(), &format, output.as_deref())
        },
```

**Step 5: Build and verify**

Run: `cd GIDO && cargo build`
Expected: No compilation errors

**Step 6: Test export command**

Run: `cd GIDO && cargo run -- spec export --format json`
Expected: Exports specs in JSON format

**Step 7: Commit**

```bash
cd GIDO && git add src/commands/spec/mod.rs src/commands/spec/export.rs
git commit -m "feat(cli): add spec export command

Replaces 'gido util export'. Supports json, markdown, html, csv formats."
```

---

## Task 5: Document Deprecated Commands

**Files:**
- Create: `GIDO/DEPRECATION.md`

**Step 1: Create deprecation documentation**

```markdown
# GIDO CLI Deprecation Guide

This document lists deprecated CLI commands and their Skill replacements.

## Deprecated Commands

| CLI Command | Replacement Skill | Migration |
|-------------|-------------------|-----------|
| `gido amen <spec>` | `/gido:code:create` | Use skill for TDD code generation |
| `gido code create` | `/gido:code:create` | Same skill |
| `gido code review` | `/gido:code:review` | Same skill |
| `gido code fix` | `/gido:code:fix` | Same skill |
| `gido check compliance` | `/gido:check:compliance` | Same skill |
| `gido check quality` | `/gido:check:quality` | Same skill |
| `gido check security` | `/gido:check:security` | Same skill |
| `gido check spec` | `/gido:check:spec` | Same skill |
| `gido analyze gap` | `/gido:analyze:gap` | Same skill |
| `gido analyze impact` | `/gido:analyze:impact` | Same skill |
| `gido project plan` | `/gido:project:plan` | Same skill |
| `gido project implement` | `/gido:project:implement` | Same skill |
| `gido project status` | `/gido:project:status` | Same skill |
| `gido spec new --questions` | `/gido:spec` | Use skill for interactive spec |
| `gido util search` | `gido spec list --filter` | Built-in filtering |
| `gido util list` | `gido spec list` | Same command |
| `gido util export` | `gido spec export` | Moved under spec |

## Benefits of Skills

1. **Full LLM Context**: Skills have access to full conversation context
2. **Interactive Workflow**: Better user interaction via chat
3. **Better Error Handling**: Skills can ask clarifying questions
4. **Consistent Experience**: Unified interface via Claude Code

## Timeline

- **Phase 1 (Current)**: Deprecation warnings added
- **Phase 2**: Commands show warning, suggest skill
- **Phase 3**: Commands removed, skills only

## Questions?

See `.gido/plugins/gido/skills/` for available skills.
```

**Step 2: Commit**

```bash
git add GIDO/DEPRECATION.md
git commit -m "docs: add deprecation guide for CLI commands

Documents which CLI commands are deprecated and their skill replacements."
```

---

## Task 6: Final Verification and Integration

**Step 1: Run full test suite**

Run: `cd GIDO && cargo test`
Expected: All tests pass

**Step 2: Build release**

Run: `cd GIDO && cargo build --release`
Expected: No errors or warnings

**Step 3: Verify CLI help**

Run: `cd GIDO && cargo run -- --help`
Expected: Shows reduced command set

**Step 4: Update plan document**

Mark Phase 1 as complete in `docs/plans/2026-02-15-cli-reduction-plan.md`

**Step 5: Final commit**

```bash
git add docs/plans/2026-02-15-cli-reduction-plan.md
git commit -m "docs: mark CLI reduction Phase 1 as complete

Completed tasks:
- Remove --questions option
- Add amen deprecation warning
- Add --filter to spec list
- Add spec export command
- Add deprecation guide"
```

---

## Summary

| Task | Files Changed | Lines Changed |
|------|---------------|---------------|
| 1. Remove --questions | 2 | ~90 deleted |
| 2. Add amen deprecation | 1 | +10 added |
| 3. Add --filter to list | 2 | +15 added |
| 4. Add spec export | 2 | +80 added |
| 5. Document deprecation | 1 | +50 added |
| **Total** | **8 files** | **~65 net change** |

## Verification Commands

```bash
# Build
cd GIDO && cargo build --release

# Test
cd GIDO && cargo test

# CLI Help
cd GIDO && cargo run -- --help

# Test new commands
cd GIDO && cargo run -- spec list --filter auth
cd GIDO && cargo run -- spec export --format json
cd GIDO && cargo run -- amen test-spec  # Should show deprecation
```
