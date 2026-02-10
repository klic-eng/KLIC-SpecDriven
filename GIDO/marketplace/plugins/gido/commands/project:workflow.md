---
name: gido:project:workflow
description: Use when managing project workflows with parallel agent orchestration
cli_command: gido project workflow <action> [args]
category: project
arguments:
  - name: action
    description: Workflow action (start, plan, feature, bugfix, list)
    required: true
    type: string
  - name: --args
    description: Additional workflow arguments
    required: false
    type: string
  - name: --parallel
    description: Number of parallel agents
    required: false
    type: number
examples:
  - command: gido project workflow feature "payment system"
    description: Implement feature with parallel agents
  - command: gido project workflow bugfix "login error"
    description: Fix bug with systematic debugging
  - command: gido project workflow list
    description: List active workflows
related:
  - gido:flow
  - gido:project:plan
  - gido:debug
workflows:
  - name: "Workflow Orchestration"
    steps:
      - gido:project:workflow plan
      - gido:project:workflow feature
      - Review results
      - Verify
---

# /gido:project:workflow - Workflow Management

## Overview

Manage complex development workflows with parallel agent orchestration. Coordinate multiple agents for efficient feature development, bug fixing, and planning.

**Core principle**: Parallel execution. Multiple agents working independently = faster delivery.

## When to Use

**Use when:**
- Implementing complex features
- Fixing multi-faceted bugs
- Coordinating parallel work
- Running systematic analysis
- Managing team workflows

**Don't use when:**
- Simple tasks (use direct commands instead)
- Single-file changes (use editor)
- Quick fixes (use `gido fix` instead)

## CLI Command

```bash
gido project workflow <action> [args]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `action` | string | Yes | Action: start, plan, feature, bugfix, list |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--args` | string | Additional workflow arguments | - |
| `--parallel` | number | Number of parallel agents | 3 |
| `--dry-run` | flag | Preview workflow without execution | false |
| `--verbose` | flag | Detailed workflow output | false |

## Workflow Actions

### 1. Plan (`plan`)

Create implementation plan with analysis:

```bash
gido project workflow plan "user authentication system"
```

**Workflow:**
```
planner agent → Analyze requirements → Create tier-based plan → Present for approval
```

**Output:**
```markdown
## Implementation Plan: user authentication system

### MVP Tier (Priority 1)
- User registration
- Email/password login
- JWT token generation
- Session management

### Core Tier (Priority 2)
- Password reset
- OAuth integration
- 2FA support
- Session refresh

### Product Tier (Priority 3)
- Social login
- SSO integration
- Biometric auth

### Estimated Effort
- MVP: 2 weeks
- Core: 1 week
- Product: 1 week

### Risks
- Security: High (authentication requires proper security)
- Complexity: Medium (OAuth integration)
```

### 2. Feature (`feature`)

Implement feature with parallel agents:

```bash
gido project workflow feature "payment processing"
```

**Workflow:**
```
planner → [tdd ║ security ║ tests] → review → verify
          ↑ parallel execution
```

**Parallel Agents:**
- **tdd**: Test-driven implementation
- **security**: Security analysis and requirements
- **tests**: E2E test coverage

**Output:**
```markdown
## Feature Workflow: payment processing

### Agents Launched: 3
1. tdd - TDD Implementation
2. security - Security Analysis
3. tests - E2E Tests

### Parallel Execution
```
┌─────────────────────────────────────────┐
│ planner                                   │
│   ↓ Creates plan                          │
├─────────────────────────────────────────┤
│ [tdd ║ security ║ tests] ← Parallel     │
│   ↓   ↓    ↓       ↓                     │
│ implementation │ analysis │ e2e          │
├─────────────────────────────────────────┤
│ review → Consolidate results            │
│   ↓                                       │
│ verify → Final verification               │
└─────────────────────────────────────────┘
```

### Results
- ✅ Implementation complete
- ✅ Security verified
- ✅ E2E tests passing
- ⚠️ 1 security recommendation implemented

### Total Time: 45 minutes (parallel) vs 2 hours (sequential)
```

### 3. Bugfix (`bugfix`)

Systematic bug fixing workflow:

```bash
gido project workflow bugfix "login fails with special characters"
```

**Workflow:**
```
debug → analyze → hypothesis → verify → fix → test
```

**Stages:**
1. **Reproduce** - Recreate the bug
2. **Analyze** - Root cause analysis
3. **Hypothesize** - Generate possible causes
4. **Verify** - Test each hypothesis
5. **Fix** - Apply minimal fix
6. **Test** - Verify fix works

### 4. List (`list`)

List active workflows:

```bash
gido project workflow list
```

**Output:**
```markdown
## Active Workflows

| ID | Type | Target | Status | Agents |
|----|------|--------|--------|--------|
| wf-001 | feature | payment processing | 🔄 Running | 3 |
| wf-002 | bugfix | login error | ✅ Complete | 1 |
| wf-003 | plan | notifications | 📋 Planned | 0 |

### wf-001 Details
- Type: Feature Implementation
- Target: payment processing
- Agents: tdd, security, tests
- Progress: 60%
- ETA: 20 minutes
```

## Parallel Execution

### Configure Parallelism

```bash
gido project workflow feature "api" --parallel 5
```

Launches 5 parallel agents.

### Agent Types

| Agent | Purpose | When to Use |
|-------|---------|-------------|
| planner | Create plans | New features |
| tdd | TDD implementation | All features |
| security | Security analysis | User data, payments |
| tests | E2E tests | Critical flows |
| review | Code review | Before merge |
| debug | Systematic debugging | Bug fixing |

## Workflow Templates

### Feature Development

```bash
gido project workflow feature "<name>" --parallel 3
```

Default agents: tdd, tests, review

### Security Review

```bash
gido project workflow feature "<name>" --parallel security,tdd,tests
```

Security-focused workflow.

### Bug Investigation

```bash
gido project workflow bugfix "<description>"
```

Sequential debugging workflow.

### Quick Plan

```bash
gido project workflow plan "<feature>"
```

Fast planning without execution.

## Usage Examples

### Implement Payment Feature

```bash
gido project workflow feature "payment gateway"
```

Parallel implementation with default agents.

### Fix Login Bug

```bash
gido project workflow bugfix "login timeout after 30s"
```

Systematic debugging and fix.

### Plan Feature

```bash
gido project workflow plan "multi-tenant support"
```

Creates implementation plan.

### Custom Parallel Agents

```bash
gido project workflow feature "api" --parallel 5 --agents tdd,security,performance,tests,review
```

Custom agent configuration.

## Workflow Output

### Real-time Updates

```bash
gido project workflow feature "api" --verbose
```

Shows:
- Agent launch status
- Progress updates
- Intermediate results
- Final consolidation

### Results Summary

```markdown
## Workflow Results: api feature

### Execution Summary
- Total Time: 38 minutes
- Agents Used: 3 (tdd, security, tests)
- Parallel Efficiency: 2.5x faster

### Agent Results
| Agent | Status | Output |
|-------|--------|--------|
| tdd | ✅ Complete | 8 functions implemented |
| security | ✅ Complete | 3 security findings addressed |
| tests | ✅ Complete | 15 E2E tests passing |

### Consolidated Results
- Implementation: ✅ Complete
- Security: ✅ Verified
- Tests: ✅ All passing
- Recommendations: 2 suggestions

### Artifacts
- Code: src/api/
- Tests: tests/api_test.rs
- Report: workflow-report.md
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:flow` | Detailed flow orchestration |
| `/gido:project:plan` | Create implementation plan |
| `/gido:debug` | Systematic debugging |

## Tips

- **Start with Plan**: Use `plan` action to create strategy
- **Use Parallel**: Leverage multiple agents for speed
- **Customize Agents**: Choose agents for specific needs
- **Review Output**: Check consolidated results
- **Dry Run First**: Use `--dry-run` to preview workflow

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Agent launch failed" | Check agent availability |
| "Workflow timeout" | Reduce `--parallel` count |
| "Conflict in results" | Manual resolution needed |
| "Dry-run shows errors" | Fix before actual execution |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Workflow complete | Review results |
| 1 | Workflow failed | Check error output |
| 2 | Invalid action | Use valid action |
| 3 | Agent error | Check agent configuration |

## Parallel Efficiency

```
Sequential:  120 minutes
Parallel:    45 minutes (3 agents)
Efficiency:  2.7x faster
```

Speed gains depend on:
- Task independence
- Agent availability
- Resource constraints
