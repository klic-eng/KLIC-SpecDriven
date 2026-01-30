# GIDO Planning Guide

티어 기반 구현 계획 수립 가이드입니다.

## Planning Process

### 1. Load and Analyze Spec

```bash
# Load requirements from spec
.gido/specs/{feature}/requirements.md
```

### 2. Tier Classification

Group requirements by tier:

| Tier | Priority | Description |
|------|----------|-------------|
| MVP | 1st | Must implement immediately |
| Core | 2nd | After MVP completion |
| Product | 3rd | After Core completion |
| RFP | 4th | Future consideration |

### 3. Task Decomposition

Break each requirement into implementable tasks:

```markdown
## Phase 1: MVP

### 1.1 Data Model Definition (MUST)
- User schema
- Content schema
- Dependencies: None
- Estimate: 2 hours

### 1.2 API Scaffolding (MUST)
- Authentication endpoints
- Content CRUD
- Dependencies: 1.1
- Estimate: 4 hours

### 1.3 Login Implementation (MUST)
- JWT token generation
- Session management
- Dependencies: 1.2
- Estimate: 3 hours
```

### 4. Dependency Graph

```
Phase 1 (MVP)     Phase 2 (Core)    Phase 3 (Product)
1.1 -> 1.2 -> 1.3 -> 2.1 -> 2.2 -> ... -> 3.1 -> 3.2
```

## Output Format

```markdown
## Implementation Plan: {feature}

### Tier Summary
| Tier | Requirements | Tasks | Complexity |
|------|--------------|-------|------------|
| MVP | 3 | 5 | Medium |
| Core | 2 | 4 | Low |
| Product | 1 | 2 | High |
| RFP | 1 | - | TBD |

### Phase 1: MVP - Priority Implementation
| ID | Task | Priority | Dependencies |
|----|------|----------|--------------|
| 1.1 | Data model definition | MUST | - |
| 1.2 | API scaffolding | MUST | 1.1 |
| 1.3 | Login implementation | MUST | 1.2 |

### Phase 2: Core - After MVP
| ID | Task | Priority | Dependencies |
|----|------|----------|--------------|
| 2.1 | Markdown parsing | SHOULD | 1.3 |
| 2.2 | Auto-save | SHOULD | 1.3 |

### Risks
- External API dependency
- Potential performance bottleneck
```

## 21-Question Framework

For detailed planning, answer these questions:

1. What are we building?
2. Why is it needed?
3. Who will use it?
4. What are the core features? (-> MVP)
5. What are the extended features? (-> Core/Product)
6. What are future possibilities? (-> RFP)
7. What are the inputs/outputs?
8. What is the data model?
9. What API endpoints are needed?
10. What are the dependencies?
11. What are the constraints?
12. What are the security requirements?
13. What are the performance requirements?
14. How will it be tested?
15. How will it be deployed?
16. What monitoring is needed?
17. What documentation is required?
18. What are the edge cases?
19. What can go wrong?
20. What is the rollback plan?
21. What is the success criteria?
