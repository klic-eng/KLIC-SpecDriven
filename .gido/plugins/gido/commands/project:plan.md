---
name: gido:project:plan
description: Use when creating tier-based implementation plans from validated specs, organizing requirements into phases
cli_command: gido project plan [feature]
category: project
arguments:
  - name: feature
    description: Feature or spec name to plan
    required: false
    type: string
  - name: --tier
    description: Target tier only (mvp, core, product, rfp)
    required: false
    type: string
  - name: --output
    description: Output format (tasks, markdown, json)
    required: false
    type: string
examples:
  - command: gido project plan user-auth
    description: Create full implementation plan for user-auth
  - command: gido project plan payment --tier mvp
    description: Plan MVP tier only
  - command: gido project plan --output json
    description: Export plan as JSON
related:
  - gido:project:init
  - gido:spec
  - gido:check:spec
  - gido:code:create
  - gido:tdd
workflows:
  - name: "Planning Workflow"
    steps:
      - gido:spec
      - gido:check:spec
      - gido:project:plan
      - gido:tdd
      - gido:code:create
---

# /gido:project:plan - Tier-Based Implementation Planning

## Overview

Create tier-based implementation plans from validated specs. Organizes requirements into phased development approach (MVP → Core → Product → RFP).

**Core principle**: Plan before code. Never start implementation without a plan.

## When to Use

**Use when:**
- After spec validation passes
- Before starting implementation
- When scoping feature work
- Creating sprint backlogs
- Estimating development effort

**Don't use when:**
- Spec not validated yet (use `/gido:check:spec` first)
- Just brainstorming (use `/gido:brainstorm` instead)
- Spec doesn't exist (use `/gido:project:init` first)

## CLI Command

```bash
gido project plan [feature] [options]
```

## Arguments

| Argument | Type | Required | Description |
|----------|------|----------|-------------|
| `feature` | string | No | Feature name to plan (uses current spec if omitted) |

## Options

| Option | Type | Description | Default |
|--------|------|-------------|---------|
| `--tier` | string | Target tier only (mvp, core, product, rfp) | all |
| `--output` | string | Output format (tasks, markdown, json) | markdown |

## Tier System

| Icon | Tier | Meaning | Priority | Implementation |
|------|------|---------|----------|----------------|
| ✅ | MVP | Minimum viable, must implement | 1st | Immediate |
| 🔵 | Core | Core functionality, first release | 2nd | After MVP |
| 🟡 | Product | Product enhancement, future | 3rd | After Core |
| 🔴 | RFP | Proposal level, future consideration | 4th | Review and defer |

## Planning Process

### 1. Spec Load & Tier Classification

```bash
# Loads .gido/specs/{feature}/requirements.md
```

```markdown
### Requirement Classification by Tier

✅ MVP (Must Implement)
- G-SFR-AUTH-001: User login with JWT (MUST)
- G-SFR-AUTH-002: Password hashing (MUST)
- G-SFR-API-001: Login endpoint (MUST)

🔵 Core (First Release)
- G-SFR-AUTH-003: Token refresh (SHOULD)
- G-SFR-API-002: Logout endpoint (SHOULD)

🟡 Product (Future Enhancement)
- G-SFR-AUTH-004: OAuth integration (SHOULD)
- G-SFR-AUTH-005: 2FA support (MAY)

🔴 RFP (Proposal Level)
- G-SFR-AUTH-006: Biometric auth (MAY)
```

### 2. Task Breakdown by Phase

```markdown
## Phase 1: MVP (✅)

### 1.1 Data Model (G-SFR-AUTH-001)
- User schema definition
- Password hashing (bcrypt)
- JWT token structure

### 1.2 Authentication Service (G-SFR-AUTH-002)
- Login validation
- Password verification
- Token generation

### 1.3 API Endpoints (G-SFR-API-001)
- POST /api/auth/login
- Request/response validation
- Error handling

---

## Phase 2: Core (🔵)

### 2.1 Token Refresh (G-SFR-AUTH-003)
- Refresh token rotation
- Token revocation
- Session management

### 2.2 Logout API (G-SFR-API-002)
- Token invalidation
- Cleanup operations
```

### 3. Dependency Analysis

```
1.1 Data Model
    ↓
1.2 Auth Service
    ↓
1.3 Login API ──────┐
    ↓                │
2.1 Token Refresh   │
    ↓                │
2.2 Logout API ◄────┘
```

### 4. TDD Cycle Planning

Each task follows TDD:
1. **RED**: Write failing test
2. **GREEN**: Minimal implementation
3. **REFACTOR**: Quality improvement

## Usage Examples

### Full Feature Plan

```bash
gido project plan user-auth
```

**Output:**
```markdown
## Implementation Plan: user-auth

### Tier Overview
| Tier | Requirements | Tasks | Est. Complexity |
|------|--------------|-------|-----------------|
| ✅ MVP | 3 | 5 | Medium |
| 🔵 Core | 2 | 4 | Low |
| 🟡 Product | 2 | 3 | High |
| 🔴 RFP | 1 | - | TBD |

### Implementation Sequence
```
Phase 1 (MVP)         Phase 2 (Core)       Phase 3 (Product)
1.1 → 1.2 → 1.3 →  2.1 → 2.2 → ... →   3.1 → 3.2
```

### Phase 1: MVP (✅) - Immediate Implementation
| ID | Task | Priority | Dependencies |
|----|------|----------|--------------|
| 1.1 | Data Model | MUST | - |
| 1.2 | Auth Service | MUST | 1.1 |
| 1.3 | Login API | MUST | 1.2 |
| 1.4 | Tests | MUST | 1.3 |
| 1.5 | Documentation | MUST | 1.3 |

### Phase 2: Core (🔵) - After MVP
| ID | Task | Priority | Dependencies |
|----|------|----------|--------------|
| 2.1 | Token Refresh | SHOULD | 1.3 |
| 2.2 | Logout API | SHOULD | 2.1 |
| 2.3 | Session Management | SHOULD | 2.1 |
| 2.4 | Tests | SHOULD | 2.2 |

### Phase 3: Product (🟡) - Future Enhancement
| ID | Task | Priority | Dependencies |
|----|------|----------|--------------|
| 3.1 | OAuth Integration | SHOULD | 2.2 |
| 3.2 | 2FA Support | MAY | 3.1 |

### Risks & Mitigations
| Risk | Impact | Mitigation |
|------|--------|------------|
| JWT secret exposure | Critical | Use env vars, rotation |
| Token storage | Medium | HttpOnly cookies |
| Performance | Low | Caching layer |
```

### MVP-Only Plan

```bash
gido project plan user-auth --tier mvp
```

Only plans MVP requirements, ignores Core/Product/RFP.

### Export as Tasks

```bash
gido project plan user-auth --output tasks
```

**Output:**
```markdown
- [ ] 1.1 Data Model (G-SFR-AUTH-001)
- [ ] 1.2 Auth Service (G-SFR-AUTH-002)
- [ ] 1.3 Login API (G-SFR-API-001)
- [ ] 1.4 Tests
- [ ] 1.5 Documentation
```

### Export as JSON

```bash
gido project plan user-auth --output json
```

**Output:**
```json
{
  "feature": "user-auth",
  "phases": [
    {
      "tier": "mvp",
      "icon": "✅",
      "requirements": 3,
      "tasks": [
        { "id": "1.1", "name": "Data Model", "priority": "MUST" },
        { "id": "1.2", "name": "Auth Service", "priority": "MUST", "deps": ["1.1"] },
        { "id": "1.3", "name": "Login API", "priority": "MUST", "deps": ["1.2"] }
      ]
    }
  ]
}
```

## Constitution Compliance

| Rule | Severity | Description |
|------|----------|-------------|
| **K-SPEC-001** | CRITICAL | Only plan features in requirements.md |
| **K-SPEC-003** | HIGH | Scope limited to target tier |
| **K-TDD-001** | CRITICAL | Each task includes TDD cycle |
| **K-SEC-001** | CRITICAL | Security considered in planning |

## Task Template

Each planned task includes:

```markdown
## Task X.Y: [Task Name] (G-XXX-YYY-ZZZ)

### Requirement
WHEN [condition]
THE SYSTEM SHALL [behavior] (MUST/SHOULD/MAY)

### Acceptance Criteria
- [ ] Test written (RED)
- [ ] Implementation passes test (GREEN)
- [ ] Code refactored (REFACTOR)
- [ ] Coverage ≥ 80%

### Dependencies
- Prerequisite tasks: [list]
- Required modules: [list]

### Estimated Effort
- Complexity: Low/Medium/High
- Time estimate: [hours]

### Deliverables
- [ ] Production code
- [ ] Test code
- [ ] Documentation
```

## Related Commands

| Command | Purpose |
|---------|---------|
| `/gido:project:init` | Create new spec |
| `/gido:spec` | Write requirements |
| `/gido:check:spec` | Validate spec format |
| `/gido:tdd` | Execute TDD cycle |
| `/gido:code:create` | Generate code from plan |

## Workflow Context

```mermaid
graph LR
    A["/gido:project:init"] --> B["/gido:spec"]
    B --> C["/gido:check:spec"]
    C -->|PASS| D["/gido:project:plan"]
    C -->|FAIL| B
    D --> E["/gido:tdd"]
    E --> F["/gido:code:create"]
```

## Planning Best Practices

### 1. Start with MVP

Always implement MVP first. Add Core/Product features incrementally.

**Good:**
```bash
# MVP first, validate, then expand
gido project plan feature --tier mvp
gido tdd feature  # Implement MVP
gido project plan feature --tier core  # Add Core
```

**Bad:**
```bash
# Everything at once = overwhelm
gido project plan feature  # Plans all tiers
```

### 2. Respect Dependencies

Plan tasks respecting dependency order. Don't schedule API before data model.

### 3. Estimate Realistically

Consider:
- Complexity (Low/Medium/High)
- Dependencies (blockers)
- Testing effort (TDD adds time)
- Documentation

### 4. Plan Testing

Each task includes:
- Unit tests
- Integration tests
- Coverage measurement

### 5. Document Decisions

Plan includes:
- Architecture decisions
- Technology choices
- Risk mitigations

## Tips

- **Validate First**: Always run `/gido:check:spec` before planning
- **Start Small**: MVP first, add features iteratively
- **Consider Dependencies**: Order tasks by dependency graph
- **Include Testing**: Every task has TDD cycle
- **Document Decisions**: Record architecture choices
- **Review Risks**: Identify blockers early

## Troubleshooting

| Issue | Solution |
|-------|----------|
| "Spec not found" | Check `.gido/specs/{name}/requirements.md` exists |
| "No MVP requirements" | Add at least one ✅ tier requirement |
| "Circular dependencies" | Reorder tasks to break cycles |
| "Missing acceptance criteria" | Add criteria to each task |
| "Can't estimate complexity" | Use "Medium" as default, adjust later |

## Exit Codes

| Code | Meaning | Action |
|------|---------|--------|
| 0 | Plan created | Ready for implementation |
| 1 | Spec not found | Create spec first |
| 2 | Validation failed | Run `/gido:check:spec` |
| 3 | No requirements | Add requirements to spec |
| 4 | Invalid tier | Use mvp, core, product, or rfp |

## Planning Checklist

Before implementation starts:

- [ ] Spec validated (`/gido:check:spec` passes)
- [ ] MVP requirements identified (at least 1 ✅)
- [ ] Tasks broken down by tier
- [ ] Dependencies mapped
- [ ] Estimates added
- [ ] TDD cycles planned
- [ ] Risks identified
- [ ] Constitution compliance checked

## Next Steps After Planning

1. **Start MVP**: `gido tdd feature` (TDD cycle)
2. **Generate Code**: `gido code create feature`
3. **Track Progress**: Check off tasks in plan
4. **Validate**: `gido verify feature` (when complete)
