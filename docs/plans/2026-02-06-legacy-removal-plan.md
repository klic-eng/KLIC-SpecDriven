# Phase 4: Legacy Command Removal Plan

**Version**: 1.0
**Date**: 2026-02-06
**Status**: Draft
**Target Release**: v0.4.0

## Overview

This plan outlines the deprecation and removal of legacy flat commands in favor of the new hierarchical command structure introduced in v0.2.0.

## Timeline

| Phase | Version | Date | Action |
|-------|---------|------|--------|
| **Phase 1** | v0.2.0 | 2026-02-06 | ✅ Dual CLI Support (legacy + new) |
| **Phase 2** | v0.3.0 | 2026-03-01 | Deprecation warnings, migration guide |
| **Phase 3** | v0.4.0 | 2026-04-01 | Remove legacy commands |

## Legacy Commands to Remove

| Legacy Command | New Command | Status |
|----------------|-------------|--------|
| `gido amen <spec>` | `gido code create <spec>` | ⚠️ Deprecated |
| `gido compliance check` | `gido check compliance` | ⚠️ Deprecated |
| `gido quality check` | `gido check quality` | ⚠️ Deprecated |
| `gido gap analyze` | `gido analyze gap` | ⚠️ Deprecated |
| `gido reverse scan` | `gido analyze reverse` | ⚠️ Deprecated |
| `gido impact spec` | `gido analyze impact` | ⚠️ Deprecated |
| `gido sync status` | `gido analyze sync` | ⚠️ Deprecated |
| `gido diff show` | `gido analyze diff` | ⚠️ Deprecated |

## Migration Guide

### CLI Command Migration

```bash
# Old (v0.1.x) → New (v0.2.x)
gido amen user-auth              → gido code create user-auth
gido compliance check .          → gido check compliance .
gido quality check src/          → gido check quality src/
gido gap analyze user-auth       → gido analyze gap user-auth
gido reverse scan src/           → gido analyze reverse scan src/
gido impact spec user-auth       → gido analyze impact user-auth
gido sync status                 → gido analyze sync
gido diff show user-auth         → gido analyze diff user-auth
```

### API Migration (for Web/Programmatic Use)

```rust
// Old: Direct handler calls
use gido::commands::amen::handle_amen;
handle_amen(AmenArgs { ... });

// New: Service Layer
use gido::services::CodeService;
let service = CodeService::new();
service.create("user-auth", true, false, 3, 90, "src", false, false)?;
```

### Skill Migration

```bash
# Old
/gido:amen user-auth
/gido:compliance

# New
/gido:code-create user-auth
/gido:check-compliance
```

## Breaking Changes

### v0.4.0 (Removal)

The following will be **removed**:

1. **CLI Commands**:
   - `gido amen`
   - `gido compliance` (standalone)
   - `gido quality` (standalone)
   - `gido gap`
   - `gido reverse` (standalone)
   - `gido impact`
   - `gido sync`
   - `gido diff`

2. **Handler Functions**:
   - `commands::amen::handle_amen`
   - `commands::compliance::handle_compliance` (re-exported as top-level)
   - `commands::gap::handle_gap`
   - etc.

3. **Plugin Commands**:
   - `amen.md` (removed from `.gido/plugins/gido/commands/`)
   - `compliance.md` (standalone)
   - etc.

### What Remains

The following **will be kept** (as subcommands):

- `amen` → only available as `code create` subcommand logic
- `compliance` → only available as `check compliance` subcommand logic
- `quality` → only available as `check quality` subcommand logic
- Handlers remain in `commands/` for internal use by new commands

## Implementation Steps

### Phase 2: Deprecation (v0.3.0)

1. **Add deprecation warnings** to legacy commands:
   ```rust
   Commands::Amen(args) => {
       warn_deprecated("gido amen", "gido code create");
       // ... existing logic
   }
   ```

2. **Update documentation**:
   - README.md: Use new commands in examples
   - CLAUDE.md: Update command reference
   - Plugin commands: Add deprecation notices

3. **Announce deprecation**:
   - CHANGELOG.md: Add deprecation notice
   - Release notes: Highlight breaking changes in v0.4.0

### Phase 3: Removal (v0.4.0)

1. **Remove legacy command variants** from `Commands` enum:
   ```rust
   // Remove these variants:
   Amen,
   Compliance,
   Quality,
   Gap,
   Reverse,
   Impact,
   Sync,
   Diff,
   ```

2. **Update `main.rs`**:
   - Remove deprecation warning calls
   - Remove legacy imports

3. **Remove plugin command files**:
   - `amen.md` → keep as redirect to `code-create.md`
   - `compliance.md` → redirect to `check-compliance.md`
   - etc.

4. **Update tests**:
   - Replace legacy command tests with new command tests
   - Add migration tests

5. **Update documentation**:
   - Remove all references to legacy commands
   - Update migration guide to "if you're upgrading from v0.2.x or earlier"

## Rollout Plan

### v0.3.0 (2026-03-01)

- [ ] Add deprecation warnings to all legacy commands
- [ ] Update README.md with new command examples
- [ ] Update CLAUDE.md command reference
- [ ] Update plugin command files with deprecation notices
- [ ] Add CHANGELOG entry for v0.3.0

### v0.4.0 (2026-04-01)

- [ ] Remove legacy command variants from Commands enum
- [ ] Remove deprecation warning infrastructure
- [ ] Remove/redirect legacy plugin command files
- [ ] Update all tests to use new commands
- [ ] Update documentation
- [ ] Release v0.4.0

## Communication Plan

1. **v0.2.0 Release Notes** (2026-02-06):
   - Announce new hierarchical commands
   - Document legacy command deprecation timeline

2. **v0.3.0 Release Notes** (2026-03-01):
   - Highlight deprecation warnings
   - Provide migration guide
   - Remind about v0.4.0 removal

3. **v0.4.0 Release Notes** (2026-04-01):
   - List all breaking changes
   - Final migration guide
   - Encourage upgrade to new commands

## Backward Compatibility

### v0.3.x

Legacy commands still work but show warnings:
```
⚠️ 'gido amen' is deprecated and will be removed in v0.4.0
   Please use 'gido code create' instead

[command executes normally]
```

### v0.4.0+

Legacy commands are **removed**. Users must:
1. Update scripts to use new commands
2. Update custom skills/plugins
3. Rebuild any integrations

## Testing

### Migration Tests

```rust
#[test]
fn test_legacy_amen_command_still_works_v0_3() {
    // v0.3.x: Should work with warning
}

#[test]
fn test_legacy_amen_command_removed_v0_4() {
    // v0.4.0: Should fail
}

#[test]
fn test_new_code_create_command() {
    // All versions: Should work
}
```

## References

- [Command Migration Plan](./2026-02-06-command-migration-plan.md)
- [CHANGELOG.md](../../CHANGELOG.md)
- [CLI Reference](../cli-reference.md)
