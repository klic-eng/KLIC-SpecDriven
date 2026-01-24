# User Authentication - 설계 문서

## 1. 시스템 아키텍처

```mermaid
graph TB
    subgraph Client
        WEB[Web App]
        MOB[Mobile App]
    end

    subgraph API Gateway
        GW[Kong/Nginx]
        RL[Rate Limiter]
    end

    subgraph Auth Service
        AUTH[Auth API]
        JWT[JWT Manager]
        HASH[Password Hasher]
    end

    subgraph Data Layer
        PG[(PostgreSQL)]
        REDIS[(Redis Cache)]
    end

    subgraph External
        MAIL[Email Service]
    end

    WEB --> GW
    MOB --> GW
    GW --> RL --> AUTH
    AUTH --> JWT
    AUTH --> HASH
    AUTH --> PG
    AUTH --> REDIS
    AUTH --> MAIL
```

## 2. API 설계

### 2.1 엔드포인트 목록

| Method | Endpoint | 설명 | 관련 요구사항 |
|--------|----------|------|--------------|
| POST | `/auth/register` | 회원가입 | G-FUN-AUTH-001~003 |
| POST | `/auth/login` | 로그인 | G-FUN-AUTH-010~012 |
| POST | `/auth/logout` | 로그아웃 | G-FUN-AUTH-021 |
| POST | `/auth/refresh` | 토큰 갱신 | G-FUN-AUTH-020 |
| POST | `/auth/password/reset-request` | 비밀번호 재설정 요청 | G-FUN-AUTH-030 |
| POST | `/auth/password/reset` | 비밀번호 재설정 | G-FUN-AUTH-031 |

### 2.2 API 상세

#### POST /auth/register

**Request:**
```json
{
  "email": "user@example.com",
  "password": "SecurePass123!",
  "name": "홍길동"
}
```

**Response (201 Created):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com",
  "name": "홍길동",
  "status": "active",
  "created_at": "2026-01-25T10:00:00Z"
}
```

**Error (400 Bad Request):**
```json
{
  "error": "VALIDATION_ERROR",
  "message": "비밀번호는 8자 이상, 숫자와 특수문자를 포함해야 합니다",
  "code": "G-FUN-AUTH-003"
}
```

#### POST /auth/login

**Request:**
```json
{
  "email": "user@example.com",
  "password": "SecurePass123!"
}
```

**Response (200 OK):**
```json
{
  "access_token": "eyJhbGciOiJSUzI1NiIs...",
  "refresh_token": "dGhpcyBpcyBhIHJlZnJl...",
  "token_type": "Bearer",
  "expires_in": 900
}
```

## 3. 데이터 모델

### 3.1 ERD

```mermaid
erDiagram
    USER ||--o{ REFRESH_TOKEN : has
    USER ||--o{ AUDIT_LOG : generates

    USER {
        uuid id PK
        varchar email UK
        varchar password_hash
        varchar name
        enum role
        enum status
        timestamp created_at
        timestamp updated_at
        timestamp last_login_at
        int login_attempts
    }

    REFRESH_TOKEN {
        uuid id PK
        uuid user_id FK
        varchar token_hash
        timestamp expires_at
        timestamp revoked_at
        timestamp created_at
    }

    AUDIT_LOG {
        uuid id PK
        uuid user_id FK
        varchar action
        varchar ip_address
        text user_agent
        jsonb details
        timestamp created_at
    }
```

### 3.2 인덱스 전략

```sql
-- 성능 최적화 인덱스 (G-OPS-PERF-001)
CREATE INDEX idx_user_email ON users(email);
CREATE INDEX idx_refresh_token_user ON refresh_tokens(user_id, revoked_at);
CREATE INDEX idx_audit_user_action ON audit_logs(user_id, action, created_at);

-- 휴면 계정 조회용 (G-BIZ-POLICY-001)
CREATE INDEX idx_user_last_login ON users(last_login_at) WHERE status = 'active';
```

## 4. 보안 설계

### 4.1 JWT 구조

```
Header:
{
  "alg": "RS256",
  "typ": "JWT"
}

Payload:
{
  "sub": "user-uuid",
  "email": "user@example.com",
  "role": "user",
  "iat": 1706176800,
  "exp": 1706177700
}
```

### 4.2 비밀번호 정책 (G-FUN-AUTH-003)

```typescript
interface PasswordPolicy {
  minLength: 8;
  requireUppercase: true;
  requireLowercase: true;
  requireNumber: true;
  requireSpecial: true;
  specialChars: "!@#$%^&*()_+-=[]{}|;:,.<>?";
}
```

### 4.3 Rate Limiting (G-OPS-SEC-004)

| 엔드포인트 | 제한 | 윈도우 |
|-----------|------|--------|
| `/auth/login` | 10회 | 1분 |
| `/auth/register` | 5회 | 1분 |
| `/auth/password/*` | 3회 | 1분 |
| 기타 | 60회 | 1분 |

## 5. 시퀀스 다이어그램

### 5.1 로그인 흐름

```mermaid
sequenceDiagram
    participant C as Client
    participant G as API Gateway
    participant A as Auth Service
    participant R as Redis
    participant D as PostgreSQL

    C->>G: POST /auth/login
    G->>G: Rate Limit Check
    G->>A: Forward Request
    A->>D: Find User by Email
    D-->>A: User Data
    A->>A: Verify Password (bcrypt)
    A->>A: Check Login Attempts
    alt Valid Credentials
        A->>A: Generate JWT
        A->>D: Create Refresh Token
        A->>D: Update last_login_at
        A->>D: Log Audit Event
        A->>R: Cache Session
        A-->>C: 200 OK + Tokens
    else Invalid Credentials
        A->>D: Increment login_attempts
        A->>D: Log Failed Attempt
        A-->>C: 401 Unauthorized
    end
```

## 6. 기술 스택

| 레이어 | 기술 | 버전 |
|--------|------|------|
| Runtime | Node.js | 22 LTS |
| Framework | Fastify | 5.x |
| ORM | Prisma | 6.x |
| Database | PostgreSQL | 16 |
| Cache | Redis | 7.x |
| JWT | jose | 5.x |
| Hash | bcrypt | 5.x |

## 7. 환경 변수

```env
# Database
DATABASE_URL=postgresql://user:pass@localhost:5432/auth

# Redis
REDIS_URL=redis://localhost:6379

# JWT
JWT_PRIVATE_KEY_PATH=/secrets/jwt-private.pem
JWT_PUBLIC_KEY_PATH=/secrets/jwt-public.pem
JWT_ACCESS_EXPIRES_IN=15m
JWT_REFRESH_EXPIRES_IN=7d

# Security
BCRYPT_ROUNDS=12
RATE_LIMIT_WINDOW_MS=60000
RATE_LIMIT_MAX=60

# Email
SMTP_HOST=smtp.example.com
SMTP_PORT=587
SMTP_USER=noreply@example.com
```

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 |
|------|------|----------|
| 1.0 | 2026-01-25 | 초안 작성 |
