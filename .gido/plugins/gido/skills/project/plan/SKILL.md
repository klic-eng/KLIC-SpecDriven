---
name: project:plan
description: 티어별 계획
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

## Planning Rules

계획은 자유로운 서술보다 구조화된 작업 분해를 우선한다.
각 단계는 목표, 선행조건, 완료 기준이 분명해야 하며, 요청 범위를 넘어선 확장은 포함하지 않는다.

## Structure First

작업 순서, 단계 경계, 검증 기준이 먼저 보이지 않는 계획은 유효한 계획으로 간주하지 않는다.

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

## Output Format

계획 결과는 다음 순서를 따른다:

1. **Evidence** — 어떤 스펙, 요구사항, 제약, 또는 현재 상태를 기준으로 계획을 세우는지
2. **Risks / Limits** — 막힐 수 있는 조건, 선행 확인 필요 사항, 범위 경계
3. **Plan** — 단계별 작업, 완료 기준, 검증 순서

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

**출력:**
```markdown
## 구현 계획: user-auth

### 티어 개요
| 티어 | 요구사항 | 작업 | 예상 복잡도 |
|------|--------------|-------|-----------------|
| ✅ MVP | 3 | 5 | 중간 |
| 🔵 Core | 2 | 4 | 낮음 |
| 🟡 Product | 2 | 3 | 높음 |
| 🔴 RFP | 1 | - | TBD |

### 구현 순서
```
Phase 1 (MVP)         Phase 2 (Core)       Phase 3 (Product)
1.1 → 1.2 → 1.3 →  2.1 → 2.2 → ... →   3.1 → 3.2
```

### Phase 1: MVP (✅) - 즉시 구현
| ID | 작업 | 우선순위 | 의존성 |
|----|------|----------|--------------|
| 1.1 | 데이터 모델 | MUST | - |
| 1.2 | 인증 서비스 | MUST | 1.1 |
| 1.3 | 로그인 API | MUST | 1.2 |
| 1.4 | 테스트 | MUST | 1.3 |
| 1.5 | 문서화 | MUST | 1.3 |

### Phase 2: Core (🔵) - MVP 이후
| ID | 작업 | 우선순위 | 의존성 |
|----|------|----------|--------------|
| 2.1 | 토큰 갱신 | SHOULD | 1.3 |
| 2.2 | 로그아웃 API | SHOULD | 2.1 |
| 2.3 | 세션 관리 | SHOULD | 2.1 |
| 2.4 | 테스트 | SHOULD | 2.2 |

### Phase 3: Product (🟡) - 향후 개선
| ID | 작업 | 우선순위 | 의존성 |
|----|------|----------|--------------|
| 3.1 | OAuth 연동 | SHOULD | 2.2 |
| 3.2 | 2FA 지원 | MAY | 3.1 |

### 리스크 조사 (이중 시점 검색)

각 기술 선택에 대해 이중 시점 웹 검색을 수행:
- **실무적**: "{기술} production deployment best practices {년도}"
- **비판적**: "{기술} CVE vulnerability incident postmortem {년도}"

검색 결과를 리스크 테이블에 반영:

### 리스크 및 완화 방안
| 리스크 | 출처 | 영향 | 완화 방안 |
|------|------|--------|------------|
| JWT 시크릿 노출 | CVE-2024-XXXX | 치명적 | 환경변수 사용, 교체 |
| 토큰 저장 | OWASP A02 | 중간 | HttpOnly 쿠키 |
| 성능 | 벤치마크 결과 | 낮음 | 캐싱 계층 |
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

**출력:**
```markdown
- [ ] 1.1 데이터 모델 (G-SFR-AUTH-001)
- [ ] 1.2 인증 서비스 (G-SFR-AUTH-002)
- [ ] 1.3 로그인 API (G-SFR-API-001)
- [ ] 1.4 테스트
- [ ] 1.5 문서화
```

### Export as JSON

```bash
gido project plan user-auth --output json
```

**출력:**
```json
{
  "feature": "user-auth",
  "phases": [
    {
      "tier": "mvp",
      "icon": "✅",
      "requirements": 3,
      "tasks": [
        { "id": "1.1", "name": "데이터 모델", "priority": "MUST" },
        { "id": "1.2", "name": "인증 서비스", "priority": "MUST", "deps": ["1.1"] },
        { "id": "1.3", "name": "로그인 API", "priority": "MUST", "deps": ["1.2"] }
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
