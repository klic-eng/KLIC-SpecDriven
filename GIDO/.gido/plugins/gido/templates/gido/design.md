---
template: gido/design
version: 1.0.0
format: architecture
description: GIDO 설계 템플릿 - 시스템 아키텍처
variables:
  - spec-name
  - date
  - Feature Name
---

# {{Feature Name}} Design

> Spec: {{spec-name}}
> Version: 1.0.0
> Created: {{date}}

## Architecture Overview

### System Context

```
┌─────────────────────────────────────────────────────────────┐
│                      System Boundary                        │
│  ┌─────────┐    ┌─────────┐    ┌─────────┐    ┌─────────┐  │
│  │   UI    │───▶│   API   │───▶│ Service │───▶│   DB    │  │
│  └─────────┘    └─────────┘    └─────────┘    └─────────┘  │
└─────────────────────────────────────────────────────────────┘
```

### Component Diagram

```
┌──────────────────────────────────────────┐
│              Presentation Layer          │
│  ┌────────────┐  ┌────────────────────┐  │
│  │ Components │  │      Pages         │  │
│  └────────────┘  └────────────────────┘  │
├──────────────────────────────────────────┤
│              Business Layer              │
│  ┌────────────┐  ┌────────────────────┐  │
│  │  Services  │  │     Validators     │  │
│  └────────────┘  └────────────────────┘  │
├──────────────────────────────────────────┤
│                Data Layer                │
│  ┌────────────┐  ┌────────────────────┐  │
│  │ Repository │  │      Models        │  │
│  └────────────┘  └────────────────────┘  │
└──────────────────────────────────────────┘
```

---

## Data Model

### Entities

```typescript
interface User {
  id: string;
  email: string;
  name: string;
  createdAt: Date;
  updatedAt: Date;
}
```

### Database Schema

```sql
CREATE TABLE users (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  email VARCHAR(255) UNIQUE NOT NULL,
  name VARCHAR(255) NOT NULL,
  created_at TIMESTAMP DEFAULT NOW(),
  updated_at TIMESTAMP DEFAULT NOW()
);
```

### Entity Relationships

```
User (1) ──────< Session (N)
User (1) ──────< Order (N)
Order (1) ─────< OrderItem (N)
```

---

## API Design

### Endpoints

| Method | Path | Description | Auth |
|--------|------|-------------|------|
| POST | /api/v1/users | Create user | No |
| GET | /api/v1/users/:id | Get user | Yes |
| PUT | /api/v1/users/:id | Update user | Yes |
| DELETE | /api/v1/users/:id | Delete user | Yes |

### Request/Response Examples

**POST /api/v1/users**

Request:
```json
{
  "email": "user@example.com",
  "name": "John Doe",
  "password": "securePassword123"
}
```

Response (201 Created):
```json
{
  "id": "uuid-here",
  "email": "user@example.com",
  "name": "John Doe",
  "createdAt": "2024-01-01T00:00:00Z"
}
```

### Error Responses

| Status | Code | Message |
|--------|------|---------|
| 400 | VALIDATION_ERROR | Invalid input |
| 401 | UNAUTHORIZED | Authentication required |
| 404 | NOT_FOUND | Resource not found |
| 500 | INTERNAL_ERROR | Server error |

---

## Sequence Diagrams

### User Registration Flow

```
Client          API           Service         DB
  │              │              │              │
  │─ POST /users ▶              │              │
  │              │─ validate ──▶│              │
  │              │              │─ check dup ─▶│
  │              │              │◀─ result ────│
  │              │              │─ hash pwd ──▶│
  │              │              │─ insert ────▶│
  │              │              │◀─ user ──────│
  │              │◀─ user ──────│              │
  │◀─ 201 ───────│              │              │
```

---

## Security Design

### Authentication

- Method: JWT Bearer Token
- Token Expiry: 1 hour
- Refresh Token: 7 days

### Authorization

| Role | Permissions |
|------|-------------|
| Admin | Full access |
| User | Own resources |
| Guest | Public only |

### Data Protection

- Passwords: bcrypt (cost 12)
- Sensitive data: AES-256 encryption
- Transport: TLS 1.2+

---

## Technology Stack

| Layer | Technology |
|-------|------------|
| Frontend | React, TypeScript |
| Backend | Node.js, Express |
| Database | PostgreSQL |
| Cache | Redis |
| Queue | Bull |

---

## Traceability

| Requirement | Design Component |
|-------------|------------------|
| G-SFR-XXX-001 | UserService.create() |
| G-SFR-XXX-002 | AuthMiddleware |
| G-SNR-PERF-001 | Redis caching |

---

## Open Questions

- [ ] Question 1?
- [ ] Question 2?

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | {{date}} | | Initial design |
