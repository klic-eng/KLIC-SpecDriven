# GIDO Command Reference

> Complete list of all GIDO CLI commands organized by category

---

## 📋 Table of Contents

- [Project Commands](#project-commands)
- [Spec Commands](#spec-commands)
- [Code Commands](#code-commands)
- [Check Commands](#check-commands)
- [Analyze Commands](#analyze-commands)
- [Quality Commands](#quality-commands)
- [Util Commands](#util-commands)
- [Chobo Commands (PDCA)](#chobo-commands-pdca)
- [MUSE Commands](#muse-commands)
- [Hooks Commands](#hooks-commands)
- [Workflow Commands](#workflow-commands)

---

## Project Commands

### `gido init`
Initialize new GIDO project
```bash
gido init [name] [options]
```

### `gido start`
Start new project or feature
```bash
gido start [feature] [options]
```

### `gido project init`
Initialize project with templates
```bash
gido project init <name> [options]
```

### `gido project plan`
Create tier-based implementation plan
```bash
gido project plan <feature> [options]
```

### `gido project implement`
Sequential TDD implementation
```bash
gido project implement <feature> [options]
```

### `gido project status`
Show project status and progress
```bash
gido project status [name]
```

### `gido project workflow`
Execute 9-phase workflow
```bash
gido project workflow <phase>
```

### `gido progress`
Show progress (Gidobuk)
```bash
gido progress [feature]
```

---

## Spec Commands

### `gido spec`
Create/Edit spec (Gido)
```bash
gido spec [name] [options]
```

### `gido validate`
Validate spec format (EARS + RFC 2119)
```bash
gido validate [spec]
```

### `gido help`
GIDO help system
```bash
gido help [command]
```

---

## Code Commands

### `gido code create`
Create code from spec (TDD)
```bash
gido code create <spec> [options]
```

### `gido code review`
Review code quality
```bash
gido code review [target] [options]
```

### `gido code fix`
Fix code issues
```bash
gido code fix [name] [options]
```

### `gido code analyze`
Analyze code dependencies
```bash
gido code analyze <path> [options]
```

---

## Check Commands

### `gido check spec`
Validate spec
```bash
gido check spec [name]
```

### `gido check compliance`
Check AI Basic Law compliance
```bash
gido check compliance <file> [options]
```

### `gido check quality`
Check code quality
```bash
gido check quality <path> [options]
```

### `gido check security`
Security scan
```bash
gido check security <path> [options]
```

### `gido check gate`
Quality gate check
```bash
gido check gate [spec]
```

---

## Analyze Commands

### `gido analyze gap`
Gap analysis (spec vs code)
```bash
gido analyze gap <spec> [options]
```

### `gido analyze impact`
Impact analysis
```bash
gido analyze impact <spec> [options]
```

### `gido analyze sync`
Sync status analysis
```bash
gido analyze sync [spec]
```

### `gido analyze diff`
Diff analysis
```bash
gido analyze diff <spec> [options]
```

### `gido analyze mapping`
Spec-to-code mapping
```bash
gido analyze mapping [spec] [options]
```

### `gido analyze reverse`
Reverse engineer spec from code
```bash
gido analyze reverse <path> [options]
```

---

## Quality Commands

### `gido quality`
Quality management hub
```bash
gido quality [command] [options]
```

### `gido quality report`
Generate quality report
```bash
gido quality report [path] [options]
```

### `gido quality-check`
Code quality check
```bash
gido quality-check <path> [options]
```

### `gido quality-fix`
Auto-fix quality issues
```bash
gido quality-fix <path> [options]
```

---

## Util Commands

### `gido util search`
Search specs
```bash
gido util search <keyword> [options]
```

### `gido util list`
List specs/features
```bash
gido util list [target] [options]
```

### `gido util export`
Export spec
```bash
gido util export <spec> [options]
```

### `gido tools list`
List available tools
```bash
gido tools list
```

---

## Chobo Commands (PDCA)

> Non-developer friendly PDCA workflow

### `gido chobo`
Chobo workflow index
```bash
gido chobo [command]
```

### `gido chobo new`
Create new Chobo spec (5-file PDCA)
```bash
gido chobo new <name> [options]
```

### `gido chobo guide`
PDCA methodology guide
```bash
gido chobo guide [topic]
```

### `gido chobo next`
Show next PDCA step
```bash
gido chobo next [name]
```

### `gido chobo status`
Show Chobo spec status
```bash
gido chobo status [name]
```

### `gido chobo list`
List all Chobo specs
```bash
gido chobo list [options]
```

### `gido chobo validate`
Validate Chobo spec
```bash
gido chobo validate <name>
```

### `gido chobo convert`
Convert Chobo to GIDO format
```bash
gido chobo convert <name> [options]
```

### `gido chobo archive`
Archive completed spec
```bash
gido chobo archive <name>
```

---

## MUSE Commands

> Meta-cognitive Universal Self-improvement Engine

### `gido muse init`
Initialize MUSE memory
```bash
gido muse init [options]
```

### `gido muse list`
List MUSE files
```bash
gido muse list [type] [options]
```

### `gido muse read`
Read MUSE file
```bash
gido muse read <type> [name]
```

### `gido muse append`
Append to MUSE memory
```bash
gido muse append <type> <content>
```

### `gido muse write`
Write MUSE file
```bash
gido muse write <type> <content>
```

### `gido muse suggest`
Generate suggestions
```bash
gido muse suggest [options]
```

### `gido muse suggestions`
List pending suggestions
```bash
gido muse suggestions [options]
```

### `gido muse claude`
Claude Code integration
```bash
gido muse claude [action]
```

### `gido muse inject-context`
Inject context to Claude Code
```bash
gido muse inject-context <file>
```

### `gido muse analyze`
Analyze MUSE patterns
```bash
gido muse analyze [options]
```

---

## Hooks Commands

> Event-based automation system

### `gido hooks list`
List registered hooks
```bash
gido hooks list [options]
```

### `gido hooks register`
Register new hook
```bash
gido hooks register <id> [options]
```

### `gido hooks run`
Run hook (test)
```bash
gido hooks run <id> [options]
```

### `gido hooks remove`
Remove hook
```bash
gido hooks remove <id> [options]
```

---

## Workflow Commands

### `gido tdd`
Test-driven development workflow
```bash
gido tdd [feature]
```

### `gido verify`
Verify implementation
```bash
gido verify [spec]
```

### `gido review`
Code review
```bash
gido review [target]
```

### `gido brainstorm`
Brainstorming session
```bash
gido brainstorm [topic]
```

### `gido debug`
Systematic debugging
```bash
gido debug [issue]
```

### `gido fix`
Build/error fixing
```bash
gido fix [issue]
```

### `gido flow`
Parallel agent orchestration
```bash
gido flow <workflow>
```

### `gido auto`
Fully automated execution
```bash
gido auto <feature> [options]
```

### `gido compliance`
Compliance checking
```bash
gido compliance check <file>
```

---

## Command Summary by Category

| Category | Count |
|----------|-------|
| Project | 8 |
| Spec | 3 |
| Code | 4 |
| Check | 5 |
| Analyze | 6 |
| Quality | 4 |
| Util | 4 |
| Chobo | 9 |
| MUSE | 10 |
| Hooks | 4 |
| Workflow | 9 |
| **Total** | **66** |

---

## Quick Reference

### Most Common Commands

```bash
# Start new project
gido init my-project

# Create new spec
gido spec new user-auth

# Validate spec
gido validate user-auth

# Generate code from spec
gido code create user-auth

# Check quality
gido check quality src/

# Review code
gido code review

# View progress
gido progress
```

### Chobo Workflow (Non-developers)

```bash
# Create PDCA spec
gido chobo new my-feature

# Check status
gido chobo status my-feature

# Get next steps
gido chobo next my-feature

# Convert to GIDO
gido chobo convert my-feature
```

### MUSE Workflow

```bash
# Initialize MUSE
gido muse init

# List memories
gido muse list

# Get suggestions
gido muse suggest

# Sync with Claude Code
gido muse claude sync
```

---

## Related Files

- `CLAUDE.md` - Project instructions
- `.gido/constitution.toml` - Development rules
- `.gido/specs/` - Spec repository
- `.gido/templates/` - Spec templates

---

*Generated by GIDO CLI v0.3.0*
*For detailed help on any command: `gido help <command>`*
