---
id: context-engineering-design
title: "context-engineering 설계 문서"
version: "1.0.0"
type: design
status: draft
created: 2026-02-15
updated: 2026-02-15
spec_id: context-engineering
depends: [context-engineering]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  diagram_tool: mermaid
tags: [design, architecture, context-engineering]
---

---
id: "context-engineering-design"
title: "Context Engineering 설계"
version: "1.0.0"
type: design
status: draft
created: "2026-02-15"
updated: "2026-02-15"
spec_id: "context-engineering"
depends: ["context-engineering"]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  format: mermaid

context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"
      purpose: "에이전트별 역할과 협업 규칙"
    - path: "./.gido/specs/context-engineering/requirements.md"
      when: "before_design"
      purpose: "요구사항 확인"
  recommended:
    - path: "./.gido/specs/context-engineering/steering.md"
      when: "before_design"
      purpose: "프로젝트 방향 확인"

ai_instructions: |
  1. 설계 전: requirements.md에서 요구사항 ID 확인
  2. 아키텍처: Mermaid 다이어그램으로 시스템 구조 정의
  3. 컴포넌트: 각 컴포넌트의 책임과 인터페이스 명확히
  4. 일관성: 기존 프로젝트 아키텍처와 일치하는지 확인

tags: [design, architecture, "context-engineering"]
---

# Context Engineering 설계

> 스펙: context-engineering
> 버전: 1.0.0
> 작성일: 2026-02-15

## 아키텍처 개요

### 시스템 컨텍스트 (Mermaid)

```mermaid
graph LR
    subgraph System["시스템 경계"]
        UI[UI 계층]
        API[API 계층]
        SVC[서비스 계층]
        DB[(데이터베이스)]
    end

    User((사용자)) --> UI
    UI --> API
    API --> SVC
    SVC --> DB
    SVC --> EXT[외부 API]
```

### 컴포넌트 다이어그램 (Mermaid)

```mermaid
graph TB
    subgraph Presentation["프레젠테이션 계층"]
        COMP[컴포넌트]
        PAGES[페이지]
    end

    subgraph Business["비즈니스 계층"]
        SVC[서비스]
        VAL[검증기]
    end

    subgraph Data["데이터 계층"]
        REPO[리포지토리]
        MODEL[모델]
    end

    COMP --> SVC
    PAGES --> SVC
    SVC --> VAL
    SVC --> REPO
    REPO --> MODEL
```

---

## 데이터 모델

### ERD (Mermaid)

```mermaid
erDiagram
    USER ||--o{ SESSION : 보유
    USER ||--o{ ORDER : 생성
    ORDER ||--|{ ORDER_ITEM : 포함
    PRODUCT ||--o{ ORDER_ITEM : "주문됨"

    USER {
        uuid id PK
        string email UK
        string name
        timestamp created_at
    }

    SESSION {
        uuid id PK
        uuid user_id FK
        string token
        timestamp expires_at
    }

    ORDER {
        uuid id PK
        uuid user_id FK
        enum status
        decimal total
    }

    ORDER_ITEM {
        uuid id PK
        uuid order_id FK
        uuid product_id FK
        int quantity
    }
```

### 엔티티 (TypeScript)

```typescript
interface User {
  id: string;
  email: string;
  name: string;
  createdAt: Date;
  updatedAt: Date;
}
```

### 데이터베이스 스키마 (SQL)

```sql
CREATE TABLE users (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  email VARCHAR(255) UNIQUE NOT NULL,
  name VARCHAR(255) NOT NULL,
  created_at TIMESTAMP DEFAULT NOW(),
  updated_at TIMESTAMP DEFAULT NOW()
);
```

---

## API 설계

### 엔드포인트

| 메서드 | 경로 | 설명 | 인증 |
|--------|------|------|------|
| POST | /api/v1/users | 사용자 생성 | 아니오 |
| GET | /api/v1/users/:id | 사용자 조회 | 예 |
| PUT | /api/v1/users/:id | 사용자 수정 | 예 |
| DELETE | /api/v1/users/:id | 사용자 삭제 | 예 |

### 요청/응답 예시

**POST /api/v1/users**

요청:
```json
{
  "email": "user@example.com",
  "name": "홍길동",
  "password": "securePassword123"
}
```

응답 (201 Created):
```json
{
  "id": "uuid-here",
  "email": "user@example.com",
  "name": "홍길동",
  "createdAt": "2024-01-01T00:00:00Z"
}
```

### 오류 응답

| 상태 | 코드 | 메시지 |
|------|------|--------|
| 400 | VALIDATION_ERROR | 잘못된 입력 |
| 401 | UNAUTHORIZED | 인증 필요 |
| 404 | NOT_FOUND | 리소스를 찾을 수 없음 |
| 500 | INTERNAL_ERROR | 서버 오류 |

---

## 시퀀스 다이어그램

### 사용자 등록 플로우 (Mermaid)

```mermaid
sequenceDiagram
    participant C as 클라이언트
    participant A as API
    participant S as 서비스
    participant D as 데이터베이스

    C->>A: POST /users
    A->>S: validate(data)
    S->>D: checkDuplicate(email)
    D-->>S: result
    S->>S: hashPassword()
    S->>D: insert(user)
    D-->>S: user
    S-->>A: user
    A-->>C: 201 Created
```

### 인증 플로우 (Mermaid)

```mermaid
sequenceDiagram
    participant C as 클라이언트
    participant A as API
    participant Auth as AuthService
    participant D as 데이터베이스

    C->>A: POST /login
    A->>Auth: authenticate(credentials)
    Auth->>D: findUser(email)
    D-->>Auth: user
    Auth->>Auth: verifyPassword()
    Auth->>Auth: generateToken()
    Auth-->>A: token
    A-->>C: 200 OK + JWT
```

---

## 상태 다이어그램

### 주문 상태 (Mermaid)

```mermaid
stateDiagram-v2
    [*] --> 대기: 주문 생성
    대기 --> 확정: 결제 완료
    대기 --> 취소됨: 취소
    확정 --> 처리중: 처리 시작
    처리중 --> 배송중: 배송 시작
    배송중 --> 배송완료: 배송 완료
    배송완료 --> [*]

    확정 --> 환불됨: 환불 요청
    환불됨 --> [*]
```

---

## 클래스 다이어그램 (Mermaid)

```mermaid
classDiagram
    class User {
        +string id
        +string email
        +string name
        +Date createdAt
        +createSession()
        +placeOrder()
    }

    class Order {
        +string id
        +OrderStatus status
        +decimal total
        +addItem()
        +removeItem()
        +confirm()
        +cancel()
    }

    class OrderItem {
        +string id
        +int quantity
        +decimal price
    }

    User "1" --> "*" Order : 생성
    Order "1" --> "*" OrderItem : 포함
```

---

## 보안 설계

### 인증

- 방식: JWT Bearer Token
- 토큰 만료: 1시간
- 갱신 토큰: 7일

### 권한 부여

| 역할 | 권한 |
|------|------|
| 관리자 | 전체 접근 |
| 사용자 | 자신의 리소스 |
| 게스트 | 공개 리소스만 |

### 데이터 보호

- 비밀번호: bcrypt (cost 12)
- 민감 데이터: AES-256 암호화
- 전송: TLS 1.2+

---

## 기술 스택

| 계층 | 기술 |
|-------|------|
| 프론트엔드 | React, TypeScript |
| 백엔드 | Node.js, Express |
| 데이터베이스 | PostgreSQL |
| 캐시 | Redis |
| 큐 | Bull |

---

## 추적 가능성

| 요구사항 | 설계 컴포넌트 |
|-------------|------------------|
| G-SFR-XXX-001 | UserService.create() |
| G-SFR-XXX-002 | AuthMiddleware |
| G-SNR-PERF-001 | Redis 캐싱 |

---

## 미해결 과제

- [ ] 질문 1?
- [ ] 질문 2?

---

## 수정 이력

| 버전 | 날짜 | 작성자 | 변경사항 |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-15 | | 초기 설계 |