# GIDO Spec-Driven Development Plugin

GIDO(Get It Done with Order)는 EARS + RFC 2119 기반의 스펙 주도 개발 방법론을 Claude Code에서 사용할 수 있게 해주는 플러그인입니다.

## Installation

### From Marketplace

```bash
claude plugin marketplace add /path/to/gido-marketplace
claude plugin install gido-spec-driven
```

### Direct Installation

```bash
claude plugin install /path/to/gido-spec-driven
```

## Core Workflow

```
/gido:start -> /gido:spec -> /gido:plan -> /gido:amen -> /gido:verify
   시작          스펙 작성      계획 수립      TDD 구현        검증
```

## Commands

| Command | Description |
|---------|-------------|
| `/gido:start` | Initialize new feature development |
| `/gido:spec` | Write EARS + RFC 2119 specification |
| `/gido:plan` | Create tier-based implementation plan |
| `/gido:amen` | Convert spec to code via TDD |
| `/gido:implement` | Sequential task implementation |
| `/gido:tdd` | Execute TDD cycle |
| `/gido:review` | Code review against spec |
| `/gido:verify` | Verify implementation |
| `/gido:fix` | Fix build/type/runtime errors |
| `/gido:debug` | Systematic debugging |
| `/gido:progress` | View progress dashboard |

## EARS + RFC 2119 Format

```
WHEN [condition/event] THE SYSTEM SHALL/MUST/SHOULD/MAY [action]
```

| Keyword | Meaning |
|---------|---------|
| MUST/SHALL | Absolutely required |
| SHOULD | Strongly recommended |
| MAY | Optional |

## Tier System

| Tier | Priority | Description |
|------|----------|-------------|
| MVP | 1st | Minimum viable, must implement |
| Core | 2nd | Core feature, first release |
| Product | 3rd | Product feature, later |
| RFP | 4th | Future proposal |

## Directory Structure

```
.gido/
├── specs/
│   └── {feature}/
│       ├── requirements.md   # EARS + RFC 2119 specs
│       ├── design.md         # Design document
│       └── tasks.md          # Implementation tasks
├── templates/                # Spec templates
└── config/
    └── constitution.toml     # Project rules
```

## Constitution Rules

| Rule | Description |
|------|-------------|
| TEST_001 | Write failing test before production code |
| TEST_002 | No merge without tests |
| SPEC_001 | No implementation without spec |
| SEC_001 | No hardcoded secrets |

## Integration with GIDO CLI

This plugin works alongside the GIDO CLI tool:

```bash
# Install GIDO CLI
cargo install gido

# CLI commands
gido spec list              # List all specs
gido spec parse <feature>   # Parse spec file
gido web start              # Start web dashboard
```

## License

MIT License - KLIC Engineering
