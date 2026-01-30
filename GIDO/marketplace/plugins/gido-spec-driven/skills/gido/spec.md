# GIDO Spec Writing Guide

EARS + RFC 2119 형식으로 스펙(기도)을 작성하는 상세 가이드입니다.

## EARS (Easy Approach to Requirements Syntax)

### Pattern Templates

1. **Ubiquitous Requirements** (항상 적용)
   ```
   THE SYSTEM SHALL [action]
   ```

2. **Event-Driven Requirements** (이벤트 발생 시)
   ```
   WHEN [event] THE SYSTEM SHALL [action]
   ```

3. **State-Driven Requirements** (상태 조건)
   ```
   WHILE [state] THE SYSTEM SHALL [action]
   ```

4. **Optional Features** (선택적 기능)
   ```
   WHERE [feature enabled] THE SYSTEM SHALL [action]
   ```

5. **Complex Requirements** (복합 조건)
   ```
   WHILE [state] WHEN [event] THE SYSTEM SHALL [action]
   ```

## RFC 2119 Keywords

| Keyword | Usage | Example |
|---------|-------|---------|
| MUST/SHALL | Absolute requirement | System MUST validate input |
| MUST NOT | Absolute prohibition | System MUST NOT store plaintext passwords |
| SHOULD | Strong recommendation | System SHOULD cache results |
| SHOULD NOT | Strong discourage | System SHOULD NOT block UI thread |
| MAY | Optional | System MAY provide export feature |

## Tier System

- **MVP**: Minimum viable product (MUST implement)
- **Core**: Core features (first release)
- **Product**: Product features (later phases)
- **RFP**: Request for proposal (future consideration)

## Spec Template

```markdown
---
id: feature-name
title: Feature Title
version: 1.0.0
status: draft | review | approved | implemented
---

# {Feature} Requirements

## 1. Overview
- **Purpose**: Why this feature exists
- **Scope**: What is included/excluded
- **Stakeholders**: Who uses this

## 2. Functional Requirements

### 2.1 MVP (Must Have)

**[G-SFR-001]** User Authentication
- WHEN user submits valid credentials
- THE SYSTEM SHALL issue JWT token and return user profile (MUST)
- **Acceptance**: Token expires in 24 hours

**[G-SFR-002]** Input Validation
- THE SYSTEM SHALL validate all user input before processing (MUST)
- **Acceptance**: Invalid input returns 400 with error details

### 2.2 Core (Should Have)

**[G-SFR-003]** Caching
- WHEN same request is made within 5 minutes
- THE SYSTEM SHOULD return cached response (SHOULD)

### 2.3 Product (Nice to Have)

**[G-SFR-004]** Export
- THE SYSTEM MAY provide CSV export functionality (MAY)

## 3. Non-Functional Requirements

**[G-NFR-001]** Performance
- Response time MUST be under 200ms for 95th percentile

**[G-NFR-002]** Availability
- System SHOULD maintain 99.9% uptime

## 4. Constraints
- Node.js 18+ required
- PostgreSQL 14+ for database
- Maximum payload size: 10MB

## 5. Dependencies
- Auth service for token validation
- Storage service for file uploads
```

## Best Practices

1. **One requirement per statement** - Keep each requirement atomic
2. **Measurable criteria** - Include acceptance criteria
3. **Avoid ambiguity** - Use precise language
4. **Traceability** - Assign unique IDs to all requirements
5. **Prioritization** - Use tier system consistently
