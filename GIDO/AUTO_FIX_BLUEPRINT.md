# GIDO Auto-Fix Blueprint - Complete Implementation Guide

## Summary

Complete auto-fix workflow implementation for GIDO Spec-Driven Development CLI. This blueprint provides all necessary files for automated spec issue detection and correction with LLM integration.

## Files Created

### Rust Backend (7 files)

| File | Description | Lines |
|------|-------------|-------|
| `src/auto_fix/mod.rs` | Main module with config, backup, error types | ~150 |
| `src/auto_fix/types.rs` | Type definitions (FixIssue, FixSession, etc.) | ~300 |
| `src/auto_fix/engine.rs` | Regex-based fix engine for issue detection | ~400 |
| `src/auto_fix/generator.rs` | LLM-based fix generator (Claude API) | ~350 |
| `src/commands/autofix.rs` | CLI command handlers | ~450 |
| `src/commands/web/handlers/autofix.rs` | Web API handlers | ~250 |
| `.gido/config/autofix.toml.example` | Configuration template | ~80 |

### Web Frontend (6 files)

| File | Description | Lines |
|------|-------------|-------|
| `web/src/types/autofix.ts` | TypeScript type definitions | ~150 |
| `web/src/api/autofix.ts` | API client functions | ~60 |
| `web/src/hooks/useAutofix.ts` | React hooks (useIssues, useGenerateFixes, etc.) | ~80 |
| `web/src/components/autofix/FixCard.tsx` | Issue card component | ~120 |
| `web/src/components/autofix/FixPreview.tsx` | Preview modal component | ~180 |
| `web/src/pages/AutoFix.tsx` | Main AutoFix page | ~250 |

### Documentation (1 file)

| File | Description |
|------|-------------|
| `AUTO_FIX_README.md` | Complete integration guide |

## Quick Start Integration

### Step 1: Add to `src/main.rs`

```rust
// Add after line 33: mod auto_fix;

// Add to Commands enum (around line 80+):
/// Auto-Fix: 스펙 자동 수정
#[command(alias = "fix")]
AutoFix {
    #[command(subcommand)]
    action: AutoFixAction,
},

// Add to command matching (in main function):
Commands::AutoFix { action } => handle_autofix(action)?,

// Add to use statements:
use commands::autofix::{AutoFixAction, handle_autofix};
```

### Step 2: Add to `src/commands/mod.rs`

```rust
pub mod autofix;
```

### Step 3: Add to `src/commands/web/handlers/mod.rs`

```rust
pub mod autofix;
pub use autofix::*;
```

### Step 4: Add routes to `src/commands/web/mod.rs`

In `start_server` function, add these routes before `.fallback(static_handler)`:

```rust
// Auto-Fix API routes
.route("/api/autofix/issues", get(autofix::issues_handler).post(autofix::analyze_handler))
.route("/api/autofix/generate", post(autofix::generate_handler))
.route("/api/autofix/apply", post(autofix::apply_handler))
.route("/api/autofix/sessions", get(autofix::sessions_handler))
.route("/api/autofix/sessions/:id", get(autofix::session_handler))
```

### Step 5: Update `Cargo.toml`

Add these dependencies:

```toml
[dependencies]
# ... existing dependencies ...
async-trait = "0.1"
tokio = { version = "1.0", features = ["full"] }
reqwest = { version = "0.12", features = ["json"] }
```

### Step 6: Add web route

In `web/src/App.tsx`, add:

```tsx
import { AutoFix } from './pages/AutoFix';

// In routes:
<Route path="/autofix" element={<AutoFix />} />
```

## Command Usage

```bash
# List all issues
gido autofix list

# Fix with dry-run
gido autofix fix --dry-run

# Interactive fix
gido autofix fix --interactive

# Auto-apply fixes
gido autofix fix --auto

# Use LLM for suggestions
gido autofix fix --llm

# Filter by severity
gido autofix fix --severity error

# View history
gido autofix history <spec-name>
```

## Web Interface

Navigate to `http://localhost:5555/autofix` for the web interface with:
- Issue filtering by severity and type
- Batch selection and application
- LLM-powered fix suggestions
- Real-time session status

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/autofix/issues` | List issues with optional filters |
| POST | `/api/autofix/analyze` | Analyze spec for issues |
| POST | `/api/autofix/generate` | Generate fix suggestions (LLM) |
| POST | `/api/autofix/apply` | Apply fixes to spec |
| GET | `/api/autofix/sessions` | List all sessions |
| GET | `/api/autofix/sessions/:id` | Get session details |

## Configuration

Copy and customize the config file:

```bash
cp .gido/config/autofix.toml.example .gido/config/autofix.toml
```

Set your Claude API key:

```bash
export ANTHROPIC_API_KEY="sk-ant-..."
```

## Testing

```bash
# Unit tests
cargo test auto_fix

# CLI dry-run
gido autofix fix --dry-run

# Web API
curl http://localhost:5555/api/autofix/issues
```

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                     User Interface                          │
├─────────────────────────────────────────────────────────────┤
│                                                               │
│  CLI (gido autofix)          Web (/autofix)                 │
│  ┌─────────────────┐        ┌─────────────────┐             │
│  │ commands/       │        │ pages/AutoFix   │             │
│  │ autofix.rs      │        │ FixCard.tsx     │             │
│  └────────┬────────┘        │ FixPreview.tsx  │             │
│           │                 └────────┬────────┘             │
│           v                          v                       │
│  ┌─────────────────────────────────────────────────┐       │
│  │              Auto-Fix Core Layer                │       │
│  ├─────────────────────────────────────────────────┤       │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────┐ │       │
│  │  │FixEngine    │  │FixGenerator │  │Types    │ │       │
│  │  │(regex-based)│  │(LLM-based)  │  │         │ │       │
│  │  └─────────────┘  └─────────────┘  └─────────┘ │       │
│  └─────────────────────────────────────────────────┘       │
│           │                                                  │
│           v                                                  │
│  ┌─────────────────────────────────────────────────┐       │
│  │              Storage Layer                      │       │
│  │  specs/<spec>/requirements.md                   │       │
│  │  .gido/backups/*.backup.*                       │       │
│  └─────────────────────────────────────────────────┘       │
│                                                               │
└─────────────────────────────────────────────────────────────┘
```

## Issue Types Detected

| Type | Severity | Auto-Fixable | Description |
|------|----------|--------------|-------------|
| `EarsViolation` | Error | No (LLM) | Not in EARS format |
| `RfcKeywordError` | Error | Yes | RFC 2119 keywords not uppercase |
| `MissingSection` | Warning | Yes | Required sections missing |
| `AmbiguousTerm` | Suggestion | No (LLM) | Vague terms like "quickly" |
| `DuplicateContent` | Suggestion | No | Duplicate requirements |
| `IdFormatError` | Warning | No | Non-standard ID format |
| `MissingValidationCriteria` | Warning | No | Validation criteria too brief |

## Dependencies

All dependencies are already in GIDO's `Cargo.toml` except:
- `reqwest` for HTTP requests (add to Cargo.toml)
- `async-trait` for async traits (add to Cargo.toml)

## Troubleshooting

### Issue: Module not found
```bash
# Check src/main.rs has: mod auto_fix;
cargo check
```

### Issue: API endpoint 404
```bash
# Verify routes added to src/commands/web/mod.rs
grep "autofix" src/commands/web/mod.rs
```

### Issue: LLM timeout
Edit `.gido/config/autofix.toml`:
```toml
[llm]
timeout_seconds = 120
```

### Issue: Permission denied on backup
```bash
mkdir -p .gido/backups
chmod 755 .gido/backups
```

## File Paths Reference

All created files use absolute paths:

```
/mnt/d/DEV/KLIC-SpecDriven/GIDO/
├── src/
│   ├── auto_fix/
│   │   ├── mod.rs
│   │   ├── types.rs
│   │   ├── engine.rs
│   │   └── generator.rs
│   ├── commands/
│   │   ├── autofix.rs
│   │   └── web/handlers/autofix.rs
├── web/src/
│   ├── types/autofix.ts
│   ├── api/autofix.ts
│   ├── hooks/useAutofix.ts
│   ├── components/autofix/
│   │   ├── FixCard.tsx
│   │   └── FixPreview.tsx
│   └── pages/AutoFix.tsx
├── .gido/config/autofix.toml.example
├── AUTO_FIX_README.md
└── AUTO_FIX_BLUEPRINT.md
```

## License

MIT License - Same as GIDO project

---

**Next Steps:**
1. Complete the integration steps above
2. Run `cargo check` to verify compilation
3. Test with `gido autofix fix --dry-run`
4. Start web server with `gido web start`
5. Access http://localhost:5555/autofix

For detailed documentation, see `AUTO_FIX_README.md`.
