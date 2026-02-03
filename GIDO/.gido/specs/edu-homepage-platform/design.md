# 교육기관 홈페이지 플랫폼 - 설계 문서

---

spec_id: "edu-homepage-platform"
version: "1.0.0"
title: "교육기관 홈페이지 플랫폼 설계"
status: draft
created_at: "2026-01-27"
updated_at: "2026-01-27"

---

## 1. 아키텍처 개요

### 1.1 시스템 아키텍처

```mermaid
graph TB
    subgraph "프레젠테이션 계층"
        A[React 19 UI]
        B[Tailwind CSS]
    end

    subgraph "API 게이트웨이"
        C[Spring Cloud Gateway]
    end

    subgraph "마이크로서비스"
        D[AuthService]
        E[MemberService]
        F[BoardService]
        G[MenuService]
        H[FileService]
    end

    subgraph "데이터 계층"
        I[(PostgreSQL)]
        J[(Redis)]
        K[(S3/NAS)]
    end

    A --> C
    C --> D
    C --> E
    C --> F
    C --> G
    C --> H

    D --> I
    E --> I
    F --> I
    G --> I
    H --> K

    D --> J
    E --> J
```

### 1.2 기술 스택

| 계층 | 기술 | 버전 |
|------|------|------|
| 프론트엔드 | React | 19 |
| 스타일링 | Tailwind CSS | 3.x |
| 빌드 | Vite | 5.x |
| 백엔드 | Spring Boot | 3.x |
| 프레임워크 | eGovFrame | 5.0.0 |
| 데이터베이스 | PostgreSQL | 15+ |
| 캐시 | Redis | 7.x |
| 스토리지 | S3 / NAS | - |

## 2. 컴포넌트 설계

### 2.1 프론트엔드 컴포넌트 구조

```
src/
├── pages/
│   ├── auth/
│   │   ├── LoginPage.tsx
│   │   └── PasswordResetPage.tsx
│   ├── admin/
│   │   ├── member/
│   │   │   ├── MemberListPage.tsx
│   │   │   ├── MemberDetailPage.tsx
│   │   │   └── MemberForm.tsx
│   │   ├── menu/
│   │   │   ├── MenuTreePage.tsx
│   │   │   └── MenuForm.tsx
│   │   └── board/
│   │       ├── BoardListPage.tsx
│   │       └── BoardForm.tsx
│   └── board/
│       ├── PostListPage.tsx
│       ├── PostDetailPage.tsx
│       └── PostForm.tsx
├── components/
│   ├── common/
│   │   ├── Button.tsx
│   │   ├── Input.tsx
│   │   └── Modal.tsx
│   └── layout/
│       ├── Header.tsx
│       ├── Sidebar.tsx
│       └── Footer.tsx
└── hooks/
    ├── useAuth.ts
    ├── useMember.ts
    └── useBoard.ts
```

### 2.2 백엔드 패키지 구조

```
src/main/java/egovframework/edu/
├── auth/
│   ├── controller/AuthController.java
│   ├── service/JwtTokenService.java
│   └── service/UserDetailsService.java
├── member/
│   ├── controller/MemberController.java
│   ├── service/MemberService.java
│   └── repository/MemberRepository.java
├── board/
│   ├── controller/BoardController.java
│   ├── service/BoardService.java
│   └── repository/BoardRepository.java
├── menu/
│   ├── controller/MenuController.java
│   ├── service/MenuService.java
│   └── repository/MenuRepository.java
└── file/
    ├── controller/FileController.java
    ├── service/FileStorageService.java
    └── service/S3StorageService.java
```

## 3. 데이터베이스 설계

### 3.1 ERD

```mermaid
erDiagram
    MEMBER ||--o{ MEMBER_ROLE : has
    ROLE ||--o{ MEMBER_ROLE : assigns
    MEMBER ||--o{ POST : writes
    BOARD ||--o{ POST : contains
    BOARD ||--o{ BOARD_PERMISSION : grants
    ROLE ||--o{ BOARD_PERMISSION : grants
    MENU ||--o{ MENU_PERMISSION : controls
    ROLE ||--o{ MENU_PERMISSION : assigns
    POST ||--o{ ATTACHMENT : has
    POST ||--o{ COMMENT : has

    MEMBER {
        bigint id PK
        string member_id UK
        string password
        string name
        string email
        string phone
        datetime created_at
        datetime updated_at
    }

    ROLE {
        bigint id PK
        string code UK
        string name
        string description
    }

    BOARD {
        bigint id PK
        string name
        string type
        bigint board_master_id
        datetime created_at
    }

    POST {
        bigint id PK
        bigint board_id FK
        bigint member_id FK
        string title
        string content
        int notice_yn
        datetime created_at
    }

    MENU {
        bigint id PK
        bigint parent_id
        string name
        string url
        int sort_order
        int use_yn
    }
```

### 3.2 테이블 정의

#### TB_MEMBER (회원)

| 컬럼 | 타입 | nullable | 설명 |
|------|------|----------|------|
| ID | BIGINT | N | 기본키 |
| MEMBER_ID | VARCHAR(50) | N | 회원 ID (유니크) |
| PASSWORD | VARCHAR(255) | N | 비밀번호 (SHA256+Salt) |
| NAME | VARCHAR(100) | N | 이름 |
| EMAIL | VARCHAR(100) | Y | 이메일 |
| PHONE | VARCHAR(20) | Y | 연락처 |
| LOCK_AT | DATETIME | Y | 계정 잠금일시 |
| CREATED_AT | DATETIME | N | 생성일시 |
| UPDATED_AT | DATETIME | N | 수정일시 |

#### TB_BOARD (게시판 마스터)

| 컬럼 | 타입 | nullable | 설명 |
|------|------|----------|------|
| ID | BIGINT | N | 기본키 |
| BOARD_NAME | VARCHAR(100) | N | 게시판명 |
| BOARD_TYPE | VARCHAR(20) | N | 게시판 유형 |
| USE_AT | CHAR(1) | N | 사용여부 |
| SORT_ORDER | INT | N | 정렬 순서 |
| CREATED_AT | DATETIME | N | 생성일시 |

#### TB_POST (게시글)

| 컬럼 | 타입 | nullable | 설명 |
|------|------|----------|------|
| ID | BIGINT | N | 기본키 |
| BOARD_ID | BIGINT | N | 게시판 ID |
| MEMBER_ID | BIGINT | N | 회원 ID |
| TITLE | VARCHAR(255) | N | 제목 |
| CONTENT | TEXT | N | 내용 |
| NOTICE_AT | CHAR(1) | Y | 공지여부 |
| HIT_CNT | INT | N | 조회수 |
| CREATED_AT | DATETIME | N | 생성일시 |

## 4. API 설계

### 4.1 인증 API

| Method | Endpoint | 설명 | 인증 |
|--------|----------|------|------|
| POST | `/api/v1/auth/login.do` | 로그인 | X |
| POST | `/api/v1/auth/logout.do` | 로그아웃 | O |
| POST | `/api/v1/auth/refresh.do` | 토큰 갱신 | O |
| POST | `/api/v1/auth/password/reset` | 비번 초기화 | X |

### 4.2 회원 API

| Method | Endpoint | 설명 | 인증 |
|--------|----------|------|------|
| GET | `/api/v1/mber/selectMberList.do` | 회원 목록 | O |
| POST | `/api/v1/mber/insertMber.do` | 회원 등록 | O |
| GET | `/api/v1/mber/selectMber.do` | 회원 상세 | O |
| PUT | `/api/v1/mber/updateMber.do` | 회원 수정 | O |
| DELETE | `/api/v1/mber/deleteMber.do` | 회원 삭제 | O |

### 4.3 게시판 API

| Method | Endpoint | 설명 | 인증 |
|--------|----------|------|------|
| GET | `/api/v1/bbs/selectBbsList.do` | 게시판 목록 | X |
| GET | `/api/v1/ntt/selectNttList.do` | 게시글 목록 | X |
| GET | `/api/v1/ntt/selectNtt.do` | 게시글 상세 | X |
| POST | `/api/v1/ntt/insertNtt.do` | 게시글 작성 | O |
| PUT | `/api/v1/ntt/updateNtt.do` | 게시글 수정 | O |
| DELETE | `/api/v1/ntt/deleteNtt.do` | 게시글 삭제 | O |

## 5. 보안 설계

### 5.1 인증 흐름

```mermaid
sequenceDiagram
    participant C as Client
    participant G as Gateway
    participant A as AuthService
    participant R as Redis

    C->>G: POST /auth/login
    G->>A: ID/PW 전달
    A->>A: 비밀번호 검증 (SHA256+Salt)
    A->>R: JWT 저장 (refresh token)
    A-->>G: Access Token 발급
    G-->>C: JWT + Refresh Token
```

### 5.2 보안 정책

| 항목 | 정책 | 구현 |
|------|------|------|
| 비밀번호 | SHA256 + Salt | BCrypt 해싱 |
| 세션 | JWT Access + Refresh | Redis 저장 |
| 권한 | RBAC | @PreAuthorize |
| SQL 인젝션 | JPA Parameterized | 위치 파라미터 |
| XSS | 입력 검증 | OWASP ESAPI |
| CSRF | 토큰 검증 | SameSite Cookie |

## 6. 배포 설계

### 6.1 환경 구성

```mermaid
graph TB
    LB[Nginx LB]
    W1[Web Server 1]
    W2[Web Server 2]
    DB[(Primary DB)]
    REPL[(Replica DB)]
    CACHE[(Redis Cluster)]

    LB --> W1
    LB --> W2
    W1 --> DB
    W2 --> DB
    DB --> REPL
    W1 --> CACHE
    W2 --> CACHE
```

### 6.2 인프라스트럭처

| 리소스 | 사양 |
|--------|------|
| Web Server | 4 Core, 8GB RAM |
| DB Server | 8 Core, 32GB RAM |
| Redis | 2 Core, 4GB RAM |
| 스토리지 | S3 1TB |
