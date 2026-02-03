---
template: gido/requirements
version: 1.0.0
format: ears-rfc2119
description: GIDO 요구사항 템플릿 - EARS + RFC 2119 형식
variables:
  - spec-name
  - date
  - Feature Name
---

# {{Feature Name}} Requirements

> Spec: {{spec-name}}
> Version: 1.0.0
> Created: {{date}}
> Status: Draft

## Overview

### Purpose

[Brief description of the feature purpose]

### Scope

- **In Scope**: [What is included]
- **Out of Scope**: [What is excluded]

### Stakeholders

| Role | Name | Responsibility |
|------|------|----------------|
| Product Owner | | Approval |
| Tech Lead | | Architecture |
| Developer | | Implementation |

---

## Functional Requirements

### {{Domain 1}}

(MVP) **[G-SFR-XXX-001]** {{Requirement Title}}
- WHEN {{trigger condition}}
  THE SYSTEM SHALL {{action}} (MUST)
- **Acceptance Criteria**:
  - [ ] {{criterion 1}}
  - [ ] {{criterion 2}}

(MVP) **[G-SFR-XXX-002]** {{Requirement Title}}
- WHEN {{trigger condition}}
  THE SYSTEM SHALL {{action}} (MUST)
  AND SHALL {{additional action}} (SHOULD)

(Core) **[G-SFR-XXX-003]** {{Requirement Title}}
- IF {{condition}}
  WHEN {{trigger}}
  THE SYSTEM SHALL {{action}} (MUST)

### {{Domain 2}}

(Product) **[G-SFR-YYY-001]** {{Requirement Title}}
- THE SYSTEM SHALL {{action}} (SHOULD)

---

## Non-Functional Requirements

### Performance

(MVP) **[G-SNR-PERF-001]** Response Time
- THE SYSTEM SHALL respond to user requests within 2 seconds (MUST)

(Core) **[G-SNR-PERF-002]** Concurrent Users
- THE SYSTEM SHALL support 100 concurrent users (SHOULD)

### Security

(MVP) **[G-SNR-SEC-001]** Data Encryption
- THE SYSTEM SHALL encrypt all sensitive data in transit using TLS 1.2+ (MUST)

(MVP) **[G-SNR-SEC-002]** Authentication
- THE SYSTEM SHALL require authentication for all protected endpoints (MUST)

### Reliability

(Core) **[G-SNR-REL-001]** Availability
- THE SYSTEM SHALL maintain 99.9% uptime (SHOULD)

---

## Interface Requirements

### UI Requirements

(MVP) **[G-UIR-001]** Responsive Design
- THE SYSTEM SHALL support screen widths from 320px to 1920px (MUST)

### API Requirements

(MVP) **[G-BIR-API-001]** REST API
- THE SYSTEM SHALL expose RESTful endpoints (MUST)
- THE SYSTEM SHALL return JSON responses (MUST)

---

## Constraints

### Technical Constraints

- {{constraint 1}}
- {{constraint 2}}

### Business Constraints

- {{constraint 1}}

---

## Assumptions

- {{assumption 1}}
- {{assumption 2}}

---

## RFC 2119 Keyword Reference

| Keyword | Meaning |
|---------|---------|
| MUST | Absolute requirement |
| SHALL | Required action |
| SHOULD | Recommended |
| MAY | Optional |
| MUST NOT | Prohibition |

## EARS Pattern Reference

| Pattern | Format |
|---------|--------|
| Ubiquitous | THE SYSTEM SHALL [action] |
| Event-driven | WHEN [trigger] THE SYSTEM SHALL [action] |
| State-driven | WHILE [state] THE SYSTEM SHALL [action] |
| Conditional | IF [condition] THEN THE SYSTEM SHALL [action] |
| Optional | WHERE [feature] THE SYSTEM SHALL [action] |
| Complex | IF [condition] WHEN [trigger] THE SYSTEM SHALL [action] |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | {{date}} | | Initial draft |
