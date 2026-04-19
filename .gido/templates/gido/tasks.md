---
template: gido/tasks
version: 1.0.0
format: tiered
description: GIDO 작업 템플릿 - 티어별 분류 (MVP/Core/Product/RFP)
variables:
  - spec-name
  - date
  - Feature Name
---

# {{Feature Name}} Tasks

> Spec: {{spec-name}}
> Version: 1.0.0
> Created: {{date}}

## Progress Summary

| Tier | Total | Done | Progress |
|------|-------|------|----------|
| MVP | 0 | 0 | 0% |
| Core | 0 | 0 | 0% |
| Product | 0 | 0 | 0% |
| RFP | 0 | 0 | 0% |
| **Total** | **0** | **0** | **0%** |

---

## MVP Tier

> Minimum Viable Product - Must ship first

### 1. Setup & Infrastructure

- [ ] **1.1** Project scaffolding
  - Requirement: G-SFR-XXX-001
  - Est: 2h
  - Deps: None

- [ ] **1.2** Database schema
  - Requirement: G-SFR-XXX-002
  - Est: 1h
  - Deps: 1.1

### 2. Core Features

- [ ] **2.1** Feature implementation
  - Requirement: G-SFR-XXX-003
  - Est: 4h
  - Deps: 1.2
  - TDD: Write test first

- [ ] **2.2** API endpoints
  - Requirement: G-SFR-XXX-004
  - Est: 3h
  - Deps: 2.1

### 3. Testing

- [ ] **3.1** Unit tests
  - Coverage: 80%+
  - Est: 2h
  - Deps: 2.1, 2.2

- [ ] **3.2** Integration tests
  - Est: 2h
  - Deps: 3.1

---

## Core Tier

> Essential features for production use

### 4. Enhanced Features

- [ ] **4.1** Feature enhancement
  - Requirement: G-SFR-YYY-001
  - Est: 3h
  - Deps: MVP complete

- [ ] **4.2** Error handling
  - Requirement: G-SNR-REL-001
  - Est: 2h
  - Deps: 4.1

### 5. Performance

- [ ] **5.1** Caching implementation
  - Requirement: G-SNR-PERF-001
  - Est: 2h
  - Deps: 4.1

---

## Product Tier

> Polish and user experience

### 6. UX Improvements

- [ ] **6.1** UI polish
  - Est: 4h
  - Deps: Core complete

- [ ] **6.2** Accessibility
  - Requirement: G-UIR-002
  - Est: 2h

---

## RFP Tier (Future)

> Request for Proposal - Future consideration

### 7. Future Features

- [ ] **7.1** Advanced feature
  - Status: Backlog
  - Priority: Low

---

## Task Dependencies

```
1.1 ──▶ 1.2 ──▶ 2.1 ──▶ 2.2 ──▶ 3.1 ──▶ 3.2
                 │
                 └──▶ 4.1 ──▶ 4.2 ──▶ 5.1
                              │
                              └──▶ 6.1 ──▶ 6.2
```

---

## TDD Checklist

For each implementation task:

1. [ ] Read requirement from requirements.md
2. [ ] Write failing test (RED)
3. [ ] Write minimum code to pass (GREEN)
4. [ ] Refactor if needed (REFACTOR)
5. [ ] Update task status

---

## Blockers & Risks

| Issue | Impact | Mitigation | Status |
|-------|--------|------------|--------|
| | | | |

---

## Work Log

| Date | Task | Status | Notes |
|------|------|--------|-------|
| {{date}} | Initial planning | 🟢 | |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | {{date}} | | Initial tasks |
