# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**KLIC-SpecDriven** is a Spec-Driven Development (SDD) toolkit that integrates 5 existing development approaches into a unified system called **GIDO**. The project provides:

- **21-question planning** (`/gido-plan`) for non-developers and beginners
- **Spec-driven development** using EARS + RFC 2119 notation
- **Legacy reverse engineering** (`/gido-reverse`)
- **Token optimization** using toon-rs compression (30-50% savings)
- **TDD workflow** with TRUST 5 quality framework
- **Rust-based CLI** (`gido`) for single-binary installation

### Key Concepts

| Term | Meaning |
|------|---------|
| **Í∏∞ÎèÑ (Prayer)** | Spec/Requirements document |
| **?ÑÎ©ò (Amen)** | Code generation from spec |
| **Í∏∞ÎèÑÎ∂?(Prayer Book)** | Spec dashboard |
| **hada** | Creative domain connection (10 domains) |
| **GIDO** | Creative, Indie theme brand |

## Architecture

### Directory Structure

```
KLIC-SpecDriven/
?ú‚??Ä .gido-dev/                    # GIDO configuration
??  ?ú‚??Ä preferences.toml      # User settings (code style, language)
??  ?ú‚??Ä constitution.toml     # Absolute project rules
??  ?ú‚??Ä guidelines/           # Coding standards per language
??  ?ú‚??Ä main-modules/         # GIDO core modules
??  ??  ?î‚??Ä gido/             # GIDO commands & skills
??  ??      ?ú‚??Ä commands/     # Slash commands (/gido:*)
??  ??      ?î‚??Ä skills/       # Auto-selected skills
??  ?ú‚??Ä sub-modules/          # External workflow integrations
??  ??  ?î‚??Ä workflow/         # Workflow frameworks (git submodules)
??  ??      ?ú‚??Ä everything-claude-code/  # ECC agents
??  ??      ?ú‚??Ä get-shit-done/           # GSD workflow
??  ??      ?ú‚??Ä moai-adk/                # MoAI multi-agent
??  ??      ?î‚??Ä superpowers/             # SP skills
??  ?ú‚??Ä token-optimization/   # toon compression library
??  ?î‚??Ä config/               # Token optimization config
???ú‚??Ä .specs/                   # Spec files (created by gido spec new)
??  ?î‚??Ä {feature}/
??      ?ú‚??Ä requirements.md   # EARS + RFC 2119 format
??      ?ú‚??Ä design.md         # Architecture, diagrams
??      ?î‚??Ä tasks.md          # Implementation checklist
???ú‚??Ä .claude/                  # Claude Code settings
??  ?ú‚??Ä rules/                # Project-specific rules (agents, patterns)
??  ?ú‚??Ä skills/               # User-invocable skills
??  ?î‚??Ä commands/             # Slash command definitions
???ú‚??Ä GIDO/             # Rust implementation (gido CLI)
??  ?ú‚??Ä src/main.rs           # toon-rs token optimization test
??  ?î‚??Ä Cargo.toml            # Rust dependencies
???ú‚??Ä docs/                     # Design documentation
?ú‚??Ä backup/                   # Reference implementations from 5 integrated tools
?î‚??Ä SKILL-DESIGN.md           # Complete design document
```

### Entry Points

| User Type | Project Type | Command |
|-----------|--------------|---------|
| Beginner/Non-developer | New | `/gido-plan` (21 questions) |
| Beginner/Non-developer | Legacy | `/gido-plan --analyze` |
| Developer | New | `/gido-spec new {name}` |
| Developer | Legacy | `/gido-reverse` |

## Common Commands

### Building the Rust CLI (gido)

```bash
cd GIDO
cargo build --release
cargo test
cargo run
```

### Testing Token Optimization

The `GIDO/src/main.rs` demonstrates the toon-rs compression library used to optimize the 21-question format:

```bash
cd GIDO
cargo run
# Shows JSON ??TOON compression savings (30-50%)
```

### Spec Workflow

```bash
# Create new spec
gido spec new post-editor

# Validate spec (EARS + RFC 2119 compliance)
gido spec validate post-editor

# Generate code from spec (TDD)
gido amen post-editor

# Create PR
gido push post-editor --to github

# View spec status
gido book answer post-editor --quality 95
```

## Requirements Notation (EARS + RFC 2119)

All specs in `.specs/` use this format:

```markdown
WHEN [condition/event] THE SYSTEM SHALL/MUST/SHOULD/MAY [action]

Example:
1.1 WHEN ?¨Ïö©?êÍ? ?†Ìö®???¥Î©î?ºÍ≥º ÎπÑÎ?Î≤àÌò∏Î•??ÖÎ†•?òÎ©¥
    THE SYSTEM SHALL ?∏Ï¶ù?òÍ≥† JWT ?†ÌÅ∞??Î∞òÌôò?¥Ïïº ?úÎã§ (MUST)
```

| Keyword | Meaning | Exceptions Allowed |
|---------|---------|-------------------|
| MUST/SHALL | Absolute required | No |
| SHOULD | Strongly recommended | Yes (with justification) |
| MAY | Optional | Yes |

## Constitution Rules (from `.gido-dev/constitution.toml`)

**CRITICAL violations block execution:**
- **TEST_001**: Write failing tests before production code (TDD)
- **TEST_002**: No merge without tests
- **SPEC_001**: Implement only features in requirements.md
- **SEC_001**: No hardcoded secrets
- **THINK_001**: All LLM thinking must be in English
- **THINK_002**: Think in English, output in Korean

## Code Style Guidelines

Located in `.gido-dev/guidelines/`:
- `_base.md`: Common rules (naming, formatting)
- `typescript.md`, `react.md`, `python.md`, `rust.md`: Language-specific

Default style (from `preferences.toml`):
- Variables: `camelCase`
- Classes: `PascalCase`
- Files: `kebab-case`
- Indent: 2 spaces
- Quotes: Single (`'`)
- Semicolons: Optional

## Agent Orchestration

Available agents (defined in `.claude/rules/agents.md`):
- **planner**: Implementation planning
- **architect**: System design
- **tdd-guide**: Test-driven development
- **code-reviewer**: Code review (use after writing code)
- **security-reviewer**: Security analysis
- **build-error-resolver**: Build errors
- **e2e-runner**: Playwright E2E testing

Use agents proactively and in parallel for independent operations.

## Workflow Delegation Settings

Located in `.gido-dev/preferences.toml`:

```toml
[workflow]
delegation = true  # Master switch: false = all delegation OFF
gsd = false        # Get-Shit-Done workflow
superpowers = false  # Superpowers workflow
moai = false       # MoAI multi-agent workflow
```

| Setting | ON (true) | OFF (false) |
|---------|-----------|-------------|
| `delegation` | Enable sub-module delegation | Use GIDO default TDD for all |
| `gsd` | Delegate to GSD commands | Use GIDO default TDD |
| `superpowers` | Delegate to SP skills | Use GIDO default TDD |
| `moai` | Delegate to MoAI agents | Use GIDO default TDD |

When `delegation = false`, all sub-modules in `.gido-dev/sub-modules/workflow/` are disabled and Claude Code uses only GIDO's built-in TDD workflow.

## Development Workflow

1. **Plan** - Use `/gido-plan` for 21-question planning or `/gido-spec new` for direct spec creation
2. **Validate** - Run `gido spec validate` to check EARS+RFC 2119 compliance
3. **Implement** - Run `gido amen` for TDD-based code generation
4. **Quality** - Run `/gido-trust` (TRUST 5) and `/gido-review` (2-stage review)
5. **Push** - Run `gido push` to create PR
6. **Archive** - Run `gido book archive` when complete

## Language Rules

- **AI Thinking**: English (required by constitution THINK_001, THINK_002)
- **Output/Communication**: Korean (user preference in `preferences.toml`)
- **Code Comments**: Korean (project convention)
- **Commit Messages**: Korean (configured in preferences)

## Token Optimization

The project uses **toon-rs v2.1.0** for compressing the 21-question format:
- Questions are sent in compressed toon format
- Responses received in JSON (backward compatible)
- Achieves 30-50% token savings

See `GIDO/src/main.rs` for implementation example.

## Prompt Repetition (?ÑÎ°¨?ÑÌä∏ Î∞òÎ≥µ)

A technique to bypass causal constraints in decoder-only transformers, improving accuracy without latency increase.

### Principle

```
Problem: Token t_i can only reference t_{<i} (future tokens blocked)
Solution: Repeat query Q ??Q' = [Q][Q]
Effect: Second pass sees entire first pass ??pseudo-bidirectional attention
```

### Configuration (`.gido-dev/preferences.toml`)

```toml
[prompt_repetition]
enabled = true           # Enable feature
auto = true              # Auto-apply above threshold
threshold = 500          # Token threshold for auto-apply
count = 2                # Repetition count (2=Q+Q, 3=Q+Q+Q)
style = "raw"            # raw | verbose | partial
skip_on_thinking = true  # Skip when model is in thinking mode

[prompt_repetition.overrides]
validate = { count = 2 }   # Spec validation
extract = { count = 3 }    # Data extraction (max precision)
review = { count = 2 }     # Code review
simple = { enabled = false }
```

### Performance Impact

| Metric | Baseline | With Repetition |
|--------|----------|-----------------|
| Accuracy (NameIndex) | 21% | 97% (+76%) |
| Latency | baseline | ~same (prefill parallelization) |
| Output tokens | N | N (unchanged) |

### When to Apply

| Task Type | Recommended | Reason |
|-----------|-------------|--------|
| Spec validation | count=2 | Complex EARS parsing |
| Data extraction | count=3 | Maximum precision needed |
| Code review | count=2 | Global context integration |
| Simple queries | disabled | No benefit |
| Thinking mode | skip | CoT already re-encodes |

Reference: Leviathan et al. - 47 wins, 0 losses in 70 tests.
