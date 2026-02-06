# Web API Service Layer Integration Plan

**Version**: 1.0
**Date**: 2026-02-06
**Status**: Architecture Proposal

## Current State

```
main.rs (binary)
  └── commands/
        ├── web/
        │   └── handlers/ (Axum HTTP handlers)
        │       ├── amen.rs → calls commands::amen directly
        │       ├── quality.rs → calls commands::quality directly
        │       └── ...
        └── services/
            ├── spec_service.rs
            ├── code_service.rs
            └── check_service.rs
```

## Problem: Circular Dependency

```
lib.rs
  └── services/ (wants to use commands)
        ↓
    commands/ (web handlers want to use services)
        ↓
    **CIRCULAR DEPENDENCY**
```

**Why it fails**: Rust crates cannot have circular module dependencies.

## Proposed Architecture

### Option 1: Separate Web Binary (Recommended)

```
gido/
├── src/
│   ├── main.rs (CLI only)
│   ├── lib.rs (core + services)
│   └── commands/
│       └── services/
├── src-web/
│   ├── main.rs (Web server binary)
│   └── handlers/ (uses services from lib)
```

**Benefits**:
- Clean separation: CLI vs Web
- Service Layer exported from lib.rs
- Both CLI and Web use same Service Layer

**Migration Steps**:
1. Create `src-web/` directory
2. Move `commands/web/` to `src-web/handlers/`
3. Export services from `lib.rs`
4. Web handlers import from `gido::services`

### Option 2: Internal Service Layer (Current)

```
main.rs
  └── commands/
        ├── services/ (internal, not exported)
        ├── web/ (uses commands directly)
        └── ... (other commands)
```

**Benefits**:
- No refactoring needed
- Simpler for monolithic CLI

**Drawbacks**:
- Web handlers cannot use Service Layer
- Code duplication between CLI and Web handlers

### Option 3: Handler Pattern

```
main.rs
  └── commands/
        ├── services/ (Service traits)
        ├── handlers/ (shared logic)
        ├── cli/ (CLI-specific commands)
        └── web/ (Web-specific handlers → use handlers)
```

## Recommended Path: Option 1 (Separate Web Binary)

### Phase 1: Restructure (v0.3.0)

1. **Create `src-web/` directory**:
   ```bash
   mkdir -p GIDO/src-web/handlers
   ```

2. **Update `Cargo.toml`**:
   ```toml
   [[bin]]
   name = "gido"
   path = "src/main.rs"

   [[bin]]
   name = "gido-web"
   path = "src-web/main.rs"
   ```

3. **Export services from `lib.rs`**:
   ```rust
   // src/lib.rs
   pub mod services;

   pub use services::{
       SpecService, CodeService, CheckService,
       Service, ServiceError, ServiceContext,
   };
   ```

4. **Move web handlers**:
   ```bash
   mv src/commands/web src-web/handlers
   ```

### Phase 2: Integrate (v0.3.0)

**Before** (current):
```rust
// src-web/handlers/amen.rs
use crate::commands::amen::handle_amen;

pub async fn execute_amen(Request) -> Result<Response> {
    handle_amen(AmenArgs { ... })
}
```

**After**:
```rust
// src-web/handlers/amen.rs
use gido::services::CodeService;

pub async fn execute_amen(Request) -> Result<Response> {
    let service = CodeService::new();
    service.create("user-auth", true, false, 3, 90, "src", false, false)
        .map_err(|e| e.to_string())
}
```

### Phase 3: Build (v0.3.0)

```bash
# Build CLI
cargo build --bin gido

# Build Web Server
cargo build --bin gido-web
```

## Implementation Timeline

| Version | Task |
|---------|------|
| v0.3.0 | Create `src-web/` structure |
| v0.3.0 | Export services from `lib.rs` |
| v0.3.0 | Move web handlers to `src-web/` |
| v0.4.0 | Update web handlers to use Service Layer |
| v0.4.0 | Remove circular workarounds |

## Compatibility

- **CLI**: No changes, `gido` binary works as before
- **Web**: New `gido-web` binary replaces `gido web start`
- **API**: REST API endpoints remain the same

## References

- [Service Layer Design](../../src/services/service_trait.rs)
- [Legacy Removal Plan](./2026-02-06-legacy-removal-plan.md)
- [Command Migration Plan](./2026-02-06-command-migration-plan.md)
