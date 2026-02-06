# Phase 1: 인증/권한 시스템 - 기술 설계서

---
spec_id: "edu-homepage-platform/phase-1-auth"
phase: "design"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 컴포넌트 테이블
components:
  # Backend
  - { id: COMP-BE-001, name: AuthService, type: service, status: pending }
  - { id: COMP-BE-002, name: MemberService, type: service, status: pending }
  - { id: COMP-BE-003, name: AuthorityService, type: service, status: pending }
  - { id: COMP-BE-004, name: JwtTokenProvider, type: util, status: pending }
  - { id: COMP-BE-005, name: SecurityConfig, type: config, status: pending }
  - { id: COMP-BE-006, name: AuthController, type: controller, status: pending }
  - { id: COMP-BE-007, name: MemberController, type: controller, status: pending }
  - { id: COMP-BE-008, name: AuthorityController, type: controller, status: pending }
  # Frontend
  - { id: COMP-FE-001, name: LoginPage, type: page, status: pending }
  - { id: COMP-FE-002, name: MemberListPage, type: page, status: pending }
  - { id: COMP-FE-003, name: AuthorityListPage, type: page, status: pending }
  - { id: COMP-FE-004, name: useAuth, type: hook, status: pending }
  - { id: COMP-FE-005, name: authStore, type: store, status: pending }

# 파일 매핑
file_mapping:
  # Backend
  - { component: COMP-BE-001, path: "src/main/java/egovframework/edu/auth/service/AuthService.java" }
  - { component: COMP-BE-002, path: "src/main/java/egovframework/edu/member/service/MemberService.java" }
  - { component: COMP-BE-003, path: "src/main/java/egovframework/edu/authority/service/AuthorityService.java" }
  - { component: COMP-BE-004, path: "src/main/java/egovframework/edu/auth/util/JwtTokenProvider.java" }
  - { component: COMP-BE-005, path: "src/main/java/egovframework/edu/config/SecurityConfig.java" }
  - { component: COMP-BE-006, path: "src/main/java/egovframework/edu/auth/web/AuthController.java" }
  - { component: COMP-BE-007, path: "src/main/java/egovframework/edu/member/web/MemberController.java" }
  - { component: COMP-BE-008, path: "src/main/java/egovframework/edu/authority/web/AuthorityController.java" }
  # Frontend
  - { component: COMP-FE-001, path: "frontend/src/pages/auth/LoginPage.tsx" }
  - { component: COMP-FE-002, path: "frontend/src/pages/admin/member/MemberListPage.tsx" }
  - { component: COMP-FE-003, path: "frontend/src/pages/admin/authority/AuthorityListPage.tsx" }
  - { component: COMP-FE-004, path: "frontend/src/hooks/useAuth.ts" }
  - { component: COMP-FE-005, path: "frontend/src/stores/authStore.ts" }

# 의존성
dependencies:
  external:
    - "egovframework:egovframe-web-boot:5.0.0"
    - "org.springframework.boot:spring-boot-starter-security:3.x"
    - "io.jsonwebtoken:jjwt-api:0.12.x"
    - "org.postgresql:postgresql:42.x"
  internal: []
---

## 1. Architecture Overview (아키텍처 개요)

### 1.1 시스템 컨텍스트

```mermaid
graph TB
    subgraph Users["사용자"]
        Admin[관리자]
        User[일반 사용자]
    end

    subgraph System["인증/권한 시스템"]
        AuthModule[인증 모듈]
        MemberModule[회원 모듈]
        AuthorityModule[권한 모듈]
    end

    subgraph External["외부 시스템"]
        DB[(PostgreSQL/Tibero)]
        Redis[(Redis - Token Cache)]
        SMTP[메일 서버]
    end

    Admin --> AuthModule
    User --> AuthModule
    Admin --> MemberModule
    Admin --> AuthorityModule

    AuthModule --> DB
    AuthModule --> Redis
    MemberModule --> DB
    MemberModule --> SMTP
    AuthorityModule --> DB
```

### 1.2 고수준 설계

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                          Presentation Layer                                  │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐              │
│  │   React 19 UI   │  │   REST API      │  │   Swagger UI    │              │
│  │  (Tailwind CSS) │  │   (JSON)        │  │   (문서화)      │              │
│  └─────────────────┘  └─────────────────┘  └─────────────────┘              │
└─────────────────────────────────────────────────────────────────────────────┘
                                    │
                    ┌───────────────┼───────────────┐
                    ▼               ▼               ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                          Security Layer                                      │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐              │
│  │  JWT Filter     │  │  RBAC Check     │  │  CORS Config    │              │
│  └─────────────────┘  └─────────────────┘  └─────────────────┘              │
└─────────────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                          Business Layer (Service)                            │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐              │
│  │   AuthService   │  │  MemberService  │  │ AuthorityService│              │
│  │  - login()      │  │  - create()     │  │  - grant()      │              │
│  │  - logout()     │  │  - update()     │  │  - revoke()     │              │
│  │  - refresh()    │  │  - approve()    │  │  - list()       │              │
│  └─────────────────┘  └─────────────────┘  └─────────────────┘              │
└─────────────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                          Data Layer (Repository)                             │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────────┐              │
│  │  MemberMapper   │  │  AuthorMapper   │  │  TokenMapper    │              │
│  │  (MyBatis)      │  │  (MyBatis)      │  │  (MyBatis)      │              │
│  └─────────────────┘  └─────────────────┘  └─────────────────┘              │
└─────────────────────────────────────────────────────────────────────────────┘
                                    │
                                    ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                          Storage Layer                                       │
│  ┌─────────────────┐  ┌─────────────────┐                                   │
│  │   PostgreSQL    │  │     Redis       │                                   │
│  │   (영속 데이터)  │  │  (토큰 캐시)    │                                   │
│  └─────────────────┘  └─────────────────┘                                   │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Component Design (컴포넌트 설계)

### 2.1 Backend 컴포넌트

```mermaid
classDiagram
    class AuthController {
        +login(LoginRequest): ResponseEntity~TokenResponse~
        +logout(HttpServletRequest): ResponseEntity~Void~
        +refresh(RefreshRequest): ResponseEntity~TokenResponse~
        +changePassword(PasswordChangeRequest): ResponseEntity~Void~
    }

    class AuthService {
        -memberMapper: MemberMapper
        -tokenProvider: JwtTokenProvider
        -passwordEncoder: PasswordEncoder
        +authenticate(loginId, password): TokenVO
        +logout(accessToken): void
        +refreshToken(refreshToken): TokenVO
        +validatePassword(memberId, password): boolean
    }

    class JwtTokenProvider {
        -secretKey: String
        -accessExpiration: long
        -refreshExpiration: long
        +createAccessToken(memberId, authorities): String
        +createRefreshToken(memberId): String
        +validateToken(token): boolean
        +getClaims(token): Claims
    }

    class MemberService {
        -memberMapper: MemberMapper
        -passwordEncoder: PasswordEncoder
        +selectMemberList(searchVO): List~MemberVO~
        +selectMember(memberId): MemberVO
        +insertMember(memberVO): void
        +updateMember(memberVO): void
        +approveMember(memberId): void
        +resetPassword(memberId): String
        +unlockAccount(memberId): void
    }

    class AuthorityService {
        -authorityMapper: AuthorityMapper
        +selectAuthorityList(): List~AuthorityVO~
        +insertAuthority(authorityVO): void
        +grantAuthority(memberId, authorityCode): void
        +revokeAuthority(memberId, authorityCode): void
    }

    AuthController --> AuthService
    AuthService --> JwtTokenProvider
    AuthService --> MemberMapper
    MemberService --> MemberMapper
    AuthorityService --> AuthorityMapper
```

### 2.2 Frontend 컴포넌트

```mermaid
classDiagram
    class authStore {
        +accessToken: string
        +user: UserInfo
        +isAuthenticated: boolean
        +login(credentials): Promise
        +logout(): void
        +refreshToken(): Promise
    }

    class useAuth {
        +user: UserInfo
        +isAuthenticated: boolean
        +login(id, password): Promise
        +logout(): void
        +hasRole(role): boolean
    }

    class LoginPage {
        +handleSubmit(): void
        +handleFindId(): void
        +handleFindPassword(): void
    }

    class MemberListPage {
        +members: Member[]
        +fetchMembers(): void
        +handleSearch(): void
        +handleApprove(id): void
    }

    class AuthorityListPage {
        +authorities: Authority[]
        +fetchAuthorities(): void
        +handleGrant(): void
        +handleRevoke(): void
    }

    LoginPage --> useAuth
    MemberListPage --> useAuth
    AuthorityListPage --> useAuth
    useAuth --> authStore
```

### 2.3 컴포넌트 설명

| ID | 컴포넌트 | 책임 | 의존성 |
|----|----------|------|--------|
| COMP-BE-001 | AuthService | 인증 로직 (로그인/로그아웃/토큰) | JwtTokenProvider, MemberMapper |
| COMP-BE-002 | MemberService | 회원 CRUD, 상태 관리 | MemberMapper, PasswordEncoder |
| COMP-BE-003 | AuthorityService | 권한 CRUD, 매핑 관리 | AuthorityMapper |
| COMP-BE-004 | JwtTokenProvider | JWT 생성/검증 | 없음 |
| COMP-BE-005 | SecurityConfig | Spring Security 설정 | JwtTokenProvider |
| COMP-FE-001 | LoginPage | 로그인 UI | useAuth |
| COMP-FE-004 | useAuth | 인증 훅 | authStore |
| COMP-FE-005 | authStore | 인증 상태 관리 (Zustand) | API Client |

---

## 3. Data Model (데이터 모델)

### 3.1 엔티티 관계도

```mermaid
erDiagram
    COMTN_MBER {
        varchar MBER_ID PK "회원 ID"
        varchar PASSWORD "암호화된 비밀번호"
        varchar PW_SALT "비밀번호 Salt"
        varchar MBER_NM "회원명"
        varchar MBER_EMAIL UK "이메일"
        varchar MBTLNUM "휴대폰"
        varchar INSTT_CODE FK "소속기관"
        varchar MBER_STTUS "상태 (P/A/L/W)"
        int LOGIN_FAIL_CNT "로그인 실패 횟수"
        timestamp LAST_LOGIN_DT "마지막 로그인"
        timestamp PW_CHANGE_DT "비밀번호 변경일"
        timestamp FRST_REGIST_DT "등록일"
        timestamp LAST_UPDT_DT "수정일"
        timestamp SECSN_DT "탈퇴일"
    }

    COMTN_AUTHOR {
        varchar AUTHOR_CODE PK "권한 코드"
        varchar AUTHOR_NM "권한명"
        varchar AUTHOR_DC "설명"
        timestamp AUTHOR_CREAT_DT "등록일"
        timestamp AUTHOR_UPDT_DT "수정일"
    }

    COMTN_MBER_AUTHOR {
        varchar MBER_ID PK,FK "회원 ID"
        varchar AUTHOR_CODE PK,FK "권한 코드"
        timestamp GRANT_DT "부여일"
        varchar GRANT_USER_ID "부여자"
    }

    COMTN_REFRESH_TOKEN {
        varchar TOKEN_ID PK "토큰 ID"
        varchar MBER_ID FK "회원 ID"
        varchar TOKEN_VALUE "토큰 값"
        timestamp EXPIRES_AT "만료일시"
        timestamp CREATED_AT "생성일시"
    }

    COMTN_LOGIN_HIST {
        bigint HIST_ID PK "이력 ID"
        varchar MBER_ID FK "회원 ID"
        timestamp LOGIN_DT "로그인 일시"
        varchar LOGIN_IP "IP 주소"
        varchar LOGIN_RESULT "결과"
        varchar FAIL_REASON "실패 사유"
        varchar USER_AGENT "User Agent"
    }

    COMTN_MBER ||--o{ COMTN_MBER_AUTHOR : "has"
    COMTN_AUTHOR ||--o{ COMTN_MBER_AUTHOR : "has"
    COMTN_MBER ||--o{ COMTN_REFRESH_TOKEN : "has"
    COMTN_MBER ||--o{ COMTN_LOGIN_HIST : "has"
```

### 3.2 VO 클래스 설계

```java
// MemberVO.java
@Data
public class MemberVO {
    private String mberId;           // 회원 ID
    private String password;         // 비밀번호 (암호화)
    private String pwSalt;           // Salt
    private String mberNm;           // 이름
    private String mberEmail;        // 이메일
    private String mbtlnum;          // 휴대폰
    private String insttCode;        // 소속기관
    private String mberSttus;        // 상태
    private int loginFailCnt;        // 실패 횟수
    private LocalDateTime lastLoginDt;
    private LocalDateTime pwChangeDt;
    private LocalDateTime frstRegistDt;
    private LocalDateTime lastUpdtDt;

    // 추가 정보 (조인)
    private List<String> authorities;  // 권한 목록
}

// TokenVO.java
@Data
public class TokenVO {
    private String accessToken;
    private String refreshToken;
    private String tokenType = "Bearer";
    private long expiresIn;          // 초 단위
}

// AuthorityVO.java
@Data
public class AuthorityVO {
    private String authorCode;       // 권한 코드
    private String authorNm;         // 권한명
    private String authorDc;         // 설명
    private int memberCount;         // 회원 수
    private LocalDateTime authorCreatDt;
}
```

---

## 4. API Design (API 설계)

### 4.1 인증 API 상세

```yaml
# POST /api/v1/auth/login.do
Request:
  Content-Type: application/json
  Body:
    mberId: string (required)
    password: string (required)
    rememberMe: boolean (optional)

Response (200):
  Body:
    accessToken: string
    refreshToken: string
    tokenType: "Bearer"
    expiresIn: 900

Response (401):
  Body:
    error: "AUTH_FAILED"
    message: "아이디 또는 비밀번호가 일치하지 않습니다"
    loginFailCnt: 3

Response (423):
  Body:
    error: "ACCOUNT_LOCKED"
    message: "계정이 잠겼습니다. 관리자에게 문의하세요"
```

```yaml
# POST /api/v1/auth/refresh.do
Request:
  Content-Type: application/json
  Body:
    refreshToken: string (required)

Response (200):
  Body:
    accessToken: string
    tokenType: "Bearer"
    expiresIn: 900

Response (401):
  Body:
    error: "TOKEN_EXPIRED"
    message: "세션이 만료되었습니다. 다시 로그인하세요"
```

### 4.2 회원관리 API 상세

```yaml
# GET /api/v1/mber/selectMberList.do
Request:
  Headers:
    Authorization: Bearer {accessToken}
  Query:
    pageNo: number (default: 1)
    pageSize: number (default: 20)
    searchType: string (mberId | mberNm | mberEmail)
    searchKeyword: string
    mberSttus: string (P | A | L | W)
    sortColumn: string (default: frstRegistDt)
    sortDirection: string (ASC | DESC, default: DESC)

Response (200):
  Body:
    list: MemberVO[]
    totalCount: number
    pageNo: number
    pageSize: number
```

```yaml
# POST /api/v1/mber/insertMber.do
Request:
  Headers:
    Authorization: Bearer {accessToken}
  Body:
    mberId: string (required, 4-20자, 영문+숫자)
    password: string (required, 8자 이상)
    mberNm: string (required, 2-50자)
    mberEmail: string (required, 이메일 형식)
    mbtlnum: string (optional, 휴대폰 형식)
    insttCode: string (optional)

Response (201):
  Body:
    success: true
    mberId: string

Response (400):
  Body:
    error: "VALIDATION_ERROR"
    message: "아이디가 이미 존재합니다"
    field: "mberId"
```

### 4.3 공통 에러 응답

```yaml
# 400 Bad Request
Body:
  error: string        # 에러 코드
  message: string      # 사용자 메시지
  field: string        # 필드명 (validation error)
  details: object[]    # 상세 정보

# 401 Unauthorized
Body:
  error: "UNAUTHORIZED"
  message: "인증이 필요합니다"

# 403 Forbidden
Body:
  error: "ACCESS_DENIED"
  message: "접근 권한이 없습니다"

# 500 Internal Server Error
Body:
  error: "INTERNAL_ERROR"
  message: "서버 오류가 발생했습니다"
  traceId: string      # 추적 ID
```

---

## 5. Flow Design (플로우 설계)

### 5.1 로그인 플로우

```mermaid
sequenceDiagram
    participant User
    participant Frontend
    participant AuthController
    participant AuthService
    participant JwtProvider
    participant MemberMapper
    participant Redis

    User->>Frontend: ID/PW 입력
    Frontend->>AuthController: POST /api/v1/auth/login.do
    AuthController->>AuthService: authenticate(id, pw)

    AuthService->>MemberMapper: selectMemberById(id)
    MemberMapper-->>AuthService: MemberVO

    alt 계정 잠금
        AuthService-->>AuthController: throw AccountLockedException
        AuthController-->>Frontend: 423 ACCOUNT_LOCKED
    end

    AuthService->>AuthService: validatePassword(pw, hash, salt)

    alt 비밀번호 불일치
        AuthService->>MemberMapper: updateLoginFailCnt(id)
        AuthService-->>AuthController: throw BadCredentialsException
        AuthController-->>Frontend: 401 AUTH_FAILED
    end

    AuthService->>MemberMapper: resetLoginFailCnt(id)
    AuthService->>MemberMapper: updateLastLoginDt(id)
    AuthService->>JwtProvider: createAccessToken(id, roles)
    JwtProvider-->>AuthService: accessToken
    AuthService->>JwtProvider: createRefreshToken(id)
    JwtProvider-->>AuthService: refreshToken
    AuthService->>MemberMapper: insertRefreshToken(token)

    AuthService-->>AuthController: TokenVO
    AuthController-->>Frontend: 200 {accessToken, refreshToken}
    Frontend->>Frontend: Store tokens
    Frontend-->>User: 로그인 성공
```

### 5.2 토큰 갱신 플로우

```mermaid
sequenceDiagram
    participant Frontend
    participant JwtFilter
    participant AuthController
    participant AuthService
    participant JwtProvider
    participant MemberMapper

    Frontend->>JwtFilter: API 요청 (expired token)
    JwtFilter-->>Frontend: 401 TOKEN_EXPIRED

    Frontend->>AuthController: POST /api/v1/auth/refresh.do
    AuthController->>AuthService: refreshToken(token)

    AuthService->>MemberMapper: selectRefreshToken(token)
    MemberMapper-->>AuthService: RefreshTokenVO

    alt 토큰 없음 또는 만료
        AuthService-->>AuthController: throw InvalidTokenException
        AuthController-->>Frontend: 401 REFRESH_TOKEN_EXPIRED
        Frontend-->>Frontend: Redirect to login
    end

    AuthService->>JwtProvider: createAccessToken(memberId)
    JwtProvider-->>AuthService: newAccessToken

    AuthService-->>AuthController: TokenVO
    AuthController-->>Frontend: 200 {accessToken}
    Frontend->>Frontend: Update token
    Frontend->>JwtFilter: Retry original request
```

### 5.3 회원 승인 플로우

```mermaid
sequenceDiagram
    participant Admin
    participant Frontend
    participant MemberController
    participant MemberService
    participant MemberMapper
    participant SMTP

    Admin->>Frontend: 승인 버튼 클릭
    Frontend->>MemberController: POST /api/v1/mber/approveMber.do
    MemberController->>MemberService: approveMember(memberId)

    MemberService->>MemberMapper: selectMember(memberId)
    MemberMapper-->>MemberService: MemberVO

    alt 이미 승인됨
        MemberService-->>MemberController: throw IllegalStateException
        MemberController-->>Frontend: 400 ALREADY_APPROVED
    end

    MemberService->>MemberMapper: updateMemberStatus(memberId, 'A')
    MemberService->>SMTP: sendApprovalEmail(member)

    MemberService-->>MemberController: success
    MemberController-->>Frontend: 200 OK
    Frontend-->>Admin: 승인 완료 메시지
```

---

## 6. Directory Structure (디렉토리 구조)

### 6.1 Backend 구조

```
src/main/java/egovframework/edu/
├── auth/
│   ├── web/
│   │   └── AuthController.java
│   ├── service/
│   │   ├── AuthService.java
│   │   └── AuthServiceImpl.java
│   ├── mapper/
│   │   └── TokenMapper.java
│   ├── vo/
│   │   ├── LoginRequest.java
│   │   ├── TokenVO.java
│   │   └── RefreshTokenVO.java
│   └── util/
│       └── JwtTokenProvider.java
├── member/
│   ├── web/
│   │   └── MemberController.java
│   ├── service/
│   │   ├── MemberService.java
│   │   └── MemberServiceImpl.java
│   ├── mapper/
│   │   └── MemberMapper.java
│   └── vo/
│       ├── MemberVO.java
│       ├── MemberSearchVO.java
│       └── PasswordChangeRequest.java
├── authority/
│   ├── web/
│   │   └── AuthorityController.java
│   ├── service/
│   │   ├── AuthorityService.java
│   │   └── AuthorityServiceImpl.java
│   ├── mapper/
│   │   └── AuthorityMapper.java
│   └── vo/
│       ├── AuthorityVO.java
│       └── MemberAuthorityVO.java
├── config/
│   ├── SecurityConfig.java
│   ├── JwtConfig.java
│   └── CorsConfig.java
├── filter/
│   └── JwtAuthenticationFilter.java
└── common/
    ├── exception/
    │   ├── AuthException.java
    │   └── GlobalExceptionHandler.java
    └── util/
        ├── SHA256Util.java
        └── SecureRandomUtil.java

src/main/resources/
├── mapper/
│   ├── auth/
│   │   └── TokenMapper.xml
│   ├── member/
│   │   └── MemberMapper.xml
│   └── authority/
│       └── AuthorityMapper.xml
└── application.yml
```

### 6.2 Frontend 구조

```
frontend/src/
├── pages/
│   ├── auth/
│   │   ├── LoginPage.tsx
│   │   ├── FindIdPage.tsx
│   │   ├── FindPwPage.tsx
│   │   └── ResetPwPage.tsx
│   └── admin/
│       ├── member/
│       │   ├── MemberListPage.tsx
│       │   ├── MemberDetailPage.tsx
│       │   └── MemberFormPage.tsx
│       └── authority/
│           ├── AuthorityListPage.tsx
│           └── AuthorityFormPage.tsx
├── components/
│   ├── auth/
│   │   ├── LoginForm.tsx
│   │   └── PasswordChangeModal.tsx
│   └── admin/
│       ├── MemberTable.tsx
│       ├── MemberSearchForm.tsx
│       ├── MemberStatusBadge.tsx
│       └── AuthorityTree.tsx
├── hooks/
│   ├── useAuth.ts
│   └── useMember.ts
├── stores/
│   └── authStore.ts
├── api/
│   ├── authApi.ts
│   ├── memberApi.ts
│   └── authorityApi.ts
├── types/
│   ├── auth.ts
│   ├── member.ts
│   └── authority.ts
└── utils/
    ├── tokenUtils.ts
    └── validation.ts
```

---

## 7. Technology Decisions (기술 결정)

| 결정 | 선택 | 대안 | 선택 이유 |
|------|------|------|-----------|
| 프레임워크 | eGovFrame 5.0 + Spring Boot 3.x | Spring Boot 단독 | 전자정부 표준 준수 |
| 인증 | JWT (Access + Refresh) | Session | Stateless, 확장성 |
| 비밀번호 암호화 | Salt + SHA-256 | bcrypt | 레거시 호환성 |
| 토큰 저장 | DB + Redis 캐시 | Redis 단독 | 영속성 보장 |
| 프론트엔드 | React 19 + Zustand | Redux, Recoil | 경량, 간결함 |
| API 통신 | Fetch + React Query | Axios | 내장 기능, 캐시 |
| ORM | MyBatis | JPA | eGovFrame 호환성 |

---

## 8. Security Considerations (보안 고려사항)

| 위협 | 완화 방안 |
|------|-----------|
| 브루트포스 공격 | 로그인 실패 5회 시 계정 잠금 |
| 토큰 탈취 | Access Token 15분 만료, Refresh Token HttpOnly Cookie |
| XSS | React 자동 이스케이프, HttpOnly Cookie |
| CSRF | SameSite Cookie, CSRF Token |
| SQL Injection | MyBatis Prepared Statement |
| 비밀번호 노출 | Salt + SHA-256 해시, 로그 필터링 |
| 권한 상승 | RBAC, @PreAuthorize 검증 |

---

## 9. Performance Considerations (성능 고려사항)

| 지표 | 목표 | 측정 방법 |
|------|------|-----------|
| 로그인 응답 시간 | < 300ms (p95) | JMeter 부하 테스트 |
| 토큰 검증 시간 | < 10ms | Redis 캐시 활용 |
| 회원 목록 조회 | < 200ms (p95) | 페이징, 인덱스 최적화 |
| 동시 접속 | 1,000명 | 커넥션 풀 설정 |

---

## 10. Requirements Traceability Matrix (요구사항 추적 매트릭스)

### 10.1 RTM 개요

| 구분 | 전체 | 완료 | 진행 중 | 미완료 | 완료율 |
|------|------|------|---------|--------|--------|
| 기능 요구사항 (G-SFR-*) | 23 | 0 | 0 | 23 | 0% |
| 인터페이스 (G-INR-*) | 5 | 0 | 0 | 5 | 0% |
| 데이터 (G-DAR-*) | 4 | 0 | 0 | 4 | 0% |
| 보안 (G-SER-*) | 5 | 0 | 0 | 5 | 0% |
| 헌법 (G-COR-*) | 2 | 0 | 0 | 2 | 0% |
| **합계** | **39** | **0** | **0** | **39** | **0%** |

### 10.2 요구사항 → 컴포넌트 매핑

| 요구사항 ID | 컴포넌트 | 상태 |
|-------------|---------|------|
| G-SFR-LO-001 | COMP-FE-001 (LoginPage) | pending |
| G-SFR-LO-002 | COMP-BE-001 (AuthService) | pending |
| G-SFR-LO-003 | COMP-BE-004 (JwtTokenProvider) | pending |
| G-SFR-LO-004 | COMP-BE-001 (AuthService) | pending |
| G-SFR-LO-005 | COMP-BE-001 (AuthService) | pending |
| G-SFR-LO-006 | COMP-FE-001 (FindIdPage) | pending |
| G-SFR-LO-007 | COMP-FE-001 (FindPwPage) | pending |
| G-SFR-LO-008 | COMP-FE-001 (PasswordChangeModal) | pending |
| G-SFR-LO-009 | COMP-BE-001 (AuthService) | pending |
| G-SFR-MM-001 | COMP-BE-002 (MemberService), COMP-FE-002 (MemberListPage) | pending |
| G-SFR-MM-002 | COMP-BE-002 (MemberService) | pending |
| G-SFR-MM-003 | COMP-BE-002 (MemberService) | pending |
| G-SFR-MM-004 | COMP-BE-002 (MemberService) | pending |
| G-SFR-MM-005 | COMP-BE-002 (MemberService) | pending |
| G-SFR-MM-006 | COMP-BE-002 (MemberService) | pending |
| G-SFR-MM-007 | COMP-BE-002 (MemberService) | pending |
| G-SFR-MM-008 | COMP-BE-002 (MemberService) | pending |
| G-SFR-MM-009 | COMP-BE-002 (MemberService) | pending |
| G-SFR-AU-001 | COMP-BE-003 (AuthorityService), COMP-FE-003 (AuthorityListPage) | pending |
| G-SFR-AU-002 | COMP-BE-003 (AuthorityService) | pending |
| G-SFR-AU-003 | COMP-BE-003 (AuthorityService) | pending |
| G-SFR-AU-004 | COMP-BE-003 (AuthorityService) | pending |
| G-SFR-AU-005 | COMP-BE-003 (AuthorityService) | pending |
| G-INR-001 | COMP-BE-006 (AuthController) | pending |
| G-INR-002 | COMP-BE-007 (MemberController) | pending |
| G-INR-003 | COMP-BE-008 (AuthorityController) | pending |
| G-INR-004 | COMP-FE-001, COMP-FE-004, COMP-FE-005 | pending |
| G-INR-005 | COMP-FE-002, COMP-FE-003 | pending |
| G-DAR-001 | MemberMapper, AuthorityMapper | pending |
| G-DAR-002 | MemberMapper, AuthorityMapper | pending |
| G-DAR-003 | MemberMapper, AuthorityMapper | pending |
| G-DAR-004 | TokenMapper | pending |
| G-SER-001 | SHA256Util, SecureRandomUtil | pending |
| G-SER-002 | JwtTokenProvider, SecurityConfig | pending |
| G-SER-003 | SecurityConfig, @PreAuthorize | pending |
| G-SER-004 | JwtTokenProvider | pending |
| G-SER-005 | AuditService | pending |
| G-COR-CONST-001 | ServiceTest, ControllerTest | pending |
| G-COR-CONST-002 | EnvConfig, VaultConfig | pending |

### 10.3 컴포넌트 → 요구사항 역매핑

| 컴포넌트 | 구현 요구사항 |
|----------|---------------|
| AuthService | G-SFR-LO-002, G-SFR-LO-003, G-SFR-LO-004, G-SFR-LO-005, G-SFR-LO-009, G-SER-002, G-SER-003, G-SER-004 |
| MemberService | G-SFR-MM-001, G-SFR-MM-002, G-SFR-MM-003, G-SFR-MM-004, G-SFR-MM-005, G-SFR-MM-006, G-SFR-MM-007, G-SFR-MM-008, G-SFR-MM-009 |
| AuthorityService | G-SFR-AU-001, G-SFR-AU-002, G-SFR-AU-003, G-SFR-AU-004, G-SFR-AU-005 |
| JwtTokenProvider | G-SFR-LO-003, G-SER-002, G-SER-004 |
| SecurityConfig | G-SER-003 |
| AuthController | G-INR-001 |
| MemberController | G-INR-002 |
| AuthorityController | G-INR-003 |
| LoginPage | G-SFR-LO-001, G-INR-004 |
| MemberListPage | G-SFR-MM-001, G-INR-005 |
| AuthorityListPage | G-SFR-AU-001, G-INR-005 |

### 10.4 데이터 모델 → 요구사항 매핑

| 테이블 | 관련 요구사항 |
|--------|---------------|
| COMTN_MBER | G-SFR-MM-*, G-DAR-001, G-SER-001 |
| COMTN_AUTHOR | G-SFR-AU-*, G-DAR-002 |
| COMTN_MBER_AUTHOR | G-SFR-AU-004, G-DAR-003, G-SER-003 |
| COMTN_REFRESH_TOKEN | G-SFR-LO-003, G-SFR-LO-005, G-DAR-004, G-SER-002 |
| COMTN_LOGIN_HIST | G-SFR-LO-002, G-SFR-LO-004, G-DAR-004, G-SER-005 |

---

## 11. Design Review Checklist (설계 검토 체크리스트)

### 11.1 아키텍처 검토

- [ ] 계층형 아키텍처 적용 (Presentation, Business, Data, Storage)
- [ ] 관심사 분리 (Separation of Concerns)
- [ ] 의존성 역전 (Dependency Inversion) 준수
- [ ] 단일 책임 원칙 (Single Responsibility) 준수

### 11.2 보안 설계 검토

- [ ] JWT Secret 관리 방안 수립
- [ ] 비밀번호 Salt+SHA-256 적용
- [ ] RBAC 정책 설계 완료
- [ ] XSS/CSRF 방어책 수립
- [ ] SQL Injection 방어 (Prepared Statement)

### 11.3 성능 설계 검토

- [ ] 인덱스 설계 (IDX_MBER_EMAIL, IDX_MBER_STTUS, IDX_LOGIN_HIST_MBER)
- [ ] 캐시 전략 (Redis 토큰 캐시)
- [ ] 페이징 처리 (20건/페이지)
- [ ] 커넥션 풀 설정 (1,000명 동시 접속)

### 11.4 운영성 검토

- [ ] 로그 백업/보관 정책
- [ ] 모니터링 지표 정의
- [ ] 롤백/복구 전략 수립
- [ ] 배포 파이프라인 정의

---

## 12. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-27 | 초안 작성 | GIDO |

