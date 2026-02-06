# Changelog

All notable changes to GIDO will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-02-06

### Added
- **New hierarchical command structure** - Commands organized into logical categories:
  - `gido code` - Code management (create, review, fix, quality)
  - `gido check` - Verification/checking (compliance, quality, security, spec)
  - `gido analyze` - Analysis commands (gap, impact, sync, diff, reverse)
  - `gido workflow` - Workflow management (start, plan, execute, status, phase)
  - `gido project` - Project management (init, status, domain, change)
  - `gido tools` - Tools management (list, install, uninstall)
  - `gido util` - Utilities (search, list, export, watch)
- **Service Layer** - Business logic separated from CLI handlers for better code organization
- **Deprecation warnings** - Legacy commands now show helpful warnings pointing to new commands

### Changed
- Command organization from flat to hierarchical structure for better discoverability
- `amen` → `code create` (backward compatible with deprecation warning)
- `compliance` → `check compliance` (backward compatible with deprecation warning)
- `quality` → `check quality` (backward compatible with deprecation warning)
- `gap` → `analyze gap` (backward compatible with deprecation warning)
- `impact` → `analyze impact` (backward compatible with deprecation warning)
- `search` → `util search` (backward compatible with deprecation warning)
- `list` → `util list` (backward compatible with deprecation warning)
- `export` → `util export` (backward compatible with deprecation warning)
- `autofix` → `code fix` (backward compatible with deprecation warning)
- `sync` → `analyze sync` (backward compatible with deprecation warning)
- `diff` → `analyze diff` (backward compatible with deprecation warning)

### Deprecated
- `gido amen <spec>` - Use `gido code create <spec>` instead
- `gido compliance check <file>` - Use `gido check compliance <file>` instead
- `gido quality check <path>` - Use `gido check quality <path>` instead
- `gido gap analyze <spec>` - Use `gido analyze gap <spec>` instead
- `gido impact <spec>` - Use `gido analyze impact <spec>` instead
- `gido search <keyword>` - Use `gido util search <keyword>` instead
- `gido list [target]` - Use `gido util list [target]` instead
- `gido export <spec>` - Use `gido util export <spec>` instead
- `gido watch <path>` - Use `gido util watch <path>` instead
- `gido autofix fix <name>` - Use `gido code fix <name>` instead
- `gido sync <spec>` - Use `gido analyze sync <spec>` instead
- `gido diff <spec>` - Use `gido analyze diff <spec>` instead
- `gido domain` - Use `gido project domain` instead
- `gido change` - Use `gido project change` instead

### Migration Guide
To migrate from old commands to new commands:

| Old Command | New Command |
|-------------|-------------|
| `gido amen user-auth` | `gido code create user-auth` |
| `gido compliance check input.txt` | `gido check compliance input.txt` |
| `gido quality check src/` | `gido check quality src/` |
| `gido gap analyze user-auth` | `gido analyze gap user-auth` |
| `gido search "auth"` | `gido util search "auth"` |
| `gido list specs` | `gido util list specs` |

All old commands continue to work but will show a deprecation warning.

## [0.1.0] - 2026-01-XX

### Added
- Initial release of GIDO CLI
- EARS + RFC 2119 spec format support
- TDD code generation workflow
- Gap analysis between specs and code
- Auto-fix with LLM integration
- Web dashboard with React frontend
- Korean AI Basic Law compliance checking
