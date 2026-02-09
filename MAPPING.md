# GIDO Command Mapping

> Old command names to new hierarchical command names (v0.2.0+)

---

## 📋 Overview

GIDO v0.2.0 introduced hierarchical command namespaces for better organization. This document shows the mapping from old commands to new commands.

---

## 🔄 Command Mappings

### Spec Commands

| Old Command | New Command | Status |
|-------------|-------------|--------|
| `gido spec new` | `gido spec new` | ✅ Same |
| `gido spec validate` | `gido validate` | ✅ Renamed |
| `gido spec check` | `gido check spec` | ✅ Moved |

---

### Code Commands

| Old Command | New Command | Status |
|-------------|-------------|--------|
| `gido amen <spec>` | `gido code create <spec>` | ✅ Renamed |
| `gido code-create` | `gido code create` | ✅ Hyphen removed |
| `gido review` | `gido code review` | ✅ Moved |
| `gido code review` | `gido code review` | ✅ Same |

---

### Quality Commands

| Old Command | New Command | Status |
|-------------|-------------|--------|
| `gido quality check` | `gido check quality` | ✅ Moved |
| `gido quality report` | `gido quality report` | ✅ Same |
| `gido quality-check` | `gido quality-check` | ✅ Same |
| `gido quality-fix` | `gido quality-fix` | ✅ Same |

---

### Compliance Commands

| Old Command | New Command | Status |
|-------------|-------------|--------|
| `gido compliance check` | `gido check compliance` | ✅ Moved |
| `gido check-compliance` | `gido check compliance` | ✅ Hyphen removed |

---

### Analysis Commands

| Old Command | New Command | Status |
|-------------|-------------|--------|
| `gido gap analyze` | `gido analyze gap` | ✅ Moved |
| `gido gap` | `gido analyze gap` | ✅ Moved |
| `gido impact` | `gido analyze impact` | ✅ Moved |
| `gido impact analyze` | `gido analyze impact` | ✅ Moved |
| `gido sync` | `gido analyze sync` | ✅ Moved |
| `gido diff` | `gido analyze diff` | ✅ Moved |
| `gido reverse` | `gido analyze reverse` | ✅ Moved |
| `gido reverse analyze` | `gido analyze reverse` | ✅ Moved |

---

### Utility Commands

| Old Command | New Command | Status |
|-------------|-------------|--------|
| `gido search` | `gido util search` | ✅ Moved |
| `gido list` | `gido util list` | ✅ Moved |
| `gido export` | `gido util export` | ✅ Moved |

---

### Project Commands

| Old Command | New Command | Status |
|-------------|-------------|--------|
| `gido plan` | `gido project plan` | ✅ Moved |
| `gido implement` | `gido project implement` | ✅ Moved |
| `gido start` | `gido project status` | ✅ Moved |
| `gido init` | `gido project init` | ✅ Moved |

---

### AutoFix Commands

| Old Command | New Command | Status |
|-------------|-------------|--------|
| `gido autofix fix` | `gido code fix` | ✅ Moved |
| `gido fix` | `gido fix` | ✅ Same |

---

## 📁 File Renames

### Plugin Command Files

| Old File | New File |
|----------|----------|
| `amen.md` | `code:create.md` |
| `analyze-reverse.md` | `analyze:reverse.md` |
| `check-compliance.md` | `check:compliance.md` |
| `check-quality.md` | `check:quality.md` |
| `check-spec.md` | `check:spec.md` |
| `code-create.md` | `code:create.md` |
| `compliance.md` | `check:compliance.md` |
| `implement.md` | `project:implement.md` |
| `plan.md` | `project:plan.md` |
| `quality-check.md` | `quality-check.md` |
| `quality-fix.md` | `quality-fix.md` |
| `quality-report.md` | `quality:report.md` |
| `reverse.md` | `analyze:reverse.md` |
| `review.md` | `code:review.md` |
| `spec-check.md` | `check:spec.md` |
| `start.md` | `project:status.md` |

---

## 🏗️ Namespace Structure

```
gido
├── spec          - Spec management
├── validate      - Spec validation
├── code          - Code generation & review
│   ├── create
│   ├── review
│   ├── fix
│   └── analyze
├── check         - Quality checks
│   ├── spec
│   ├── quality
│   ├── security
│   ├── compliance
│   └── gate
├── analyze       - Analysis tools
│   ├── gap
│   ├── impact
│   ├── sync
│   ├── diff
│   ├── mapping
│   └── reverse
├── quality       - Quality management
│   └── report
├── util          - Utilities
│   ├── search
│   ├── list
│   └── export
├── project       - Project management
│   ├── init
│   ├── plan
│   ├── implement
│   ├── status
│   └── workflow
├── chobo         - PDCA workflow (non-dev)
├── muse          - Self-improvement engine
├── hooks         - Event automation
├── tdd           - TDD workflow
├── verify        - Verification
├── review        - Code review
├── brainstorm    - Brainstorming
├── debug         - Debugging
├── fix           - Build/error fixing
├── flow          - Agent orchestration
├── auto          - Full automation
├── progress      - Progress tracking
└── help          - Help system
```

---

## ⚠️ Deprecated Commands

The following commands are deprecated but still work with a warning:

| Deprecated | Use Instead | Removal Version |
|------------|-------------|-----------------|
| `gido amen` | `gido code create` | v0.4.0 |
| `gido compliance check` | `gido check compliance` | v0.4.0 |
| `gido quality check` | `gido check quality` | v0.4.0 |
| `gido gap analyze` | `gido analyze gap` | v0.4.0 |
| `gido impact` | `gido analyze impact` | v0.4.0 |
| `gido search` | `gido util search` | v0.4.0 |
| `gido list` | `gido util list` | v0.4.0 |
| `gido export` | `gido util export` | v0.4.0 |
| `gido autofix fix` | `gido code fix` | v0.4.0 |
| `gido sync` | `gido analyze sync` | v0.4.0 |
| `gido diff` | `gido analyze diff` | v0.4.0 |
| `gido reverse` | `gido analyze reverse` | v0.4.0 |

---

## 📝 Migration Guide

### For Users

If you have scripts using old commands:

```bash
# Old (deprecated)
gido amen user-auth
gido gap analyze user-auth
gido quality check src/

# New (recommended)
gido code create user-auth
gido analyze gap user-auth
gido check quality src/
```

### For Developers

Update command handlers:

```rust
// Old
Cmd::Amen { spec } -> Box::new(amen::AmenCommand::new())

// New
Cmd::CodeCreate { spec } -> Box::new(code::create::CreateCommand::new())
```

---

## 🔄 Conversion Table

### Quick Lookup

| What you want | Old Command | New Command |
|---------------|-------------|-------------|
| Create spec | `gido spec new` | `gido spec new` |
| Validate spec | `gido spec validate` | `gido validate` |
| Generate code | `gido amen` | `gido code create` |
| Review code | `gido review` | `gido code review` |
| Check quality | `gido quality check` | `gido check quality` |
| Check security | `gido security check` | `gido check security` |
| Gap analysis | `gido gap analyze` | `gido analyze gap` |
| Impact analysis | `gido impact` | `gido analyze impact` |
| Reverse engineer | `gido reverse` | `gido analyze reverse` |
| Search specs | `gido search` | `gido util search` |
| List specs | `gido list` | `gido util list` |
| Export spec | `gido export` | `gido util export` |
| Create plan | `gido plan` | `gido project plan` |
| Implement tasks | `gido implement` | `gido project implement` |
| Project status | `gido start` | `gido project status` |

---

## 📚 Related Files

- `COMMAND.md` - Complete command reference
- `CLAUDE.md` - Project instructions
- `.gido/constitution.toml` - Development rules

---

*Generated by GIDO CLI v0.3.0*
*Last updated: 2026-02-09*
