# 워크플랫폼 백엔드: Technical Design

---
spec_id: "workplatform-backend"
phase: "design"
version: "1.0.0"
created_at: "2026-01-27 16:00:00"
updated_at: "2026-01-27 16:00:00"

# 자동화용 컴포넌트 테이블
components:
  - { id: COMP-001, name: AuthController, type: controller, status: pending }
  - { id: COMP-002, name: ApprovalService, type: service, status: pending }
  - { id: COMP-003, name: ApprovalLineService, type: service, status: pending }
  - { id: COMP-004, name: TodoController, type: controller, status: pending }
  - { id: COMP-005, name: AiCacheService, type: service, status: pending }
  - { id: COMP-006, name: NotificationService, type: service, status: pending }

# 파일 매핑
file_mapping:
  - { component: COMP-001, path: "app/Http/Controllers/Api/Auth/LoginController.php" }
  - { component: COMP-002, path: "app/Services/ApprovalService.php" }
  - { component: COMP-003, path: "app/Services/ApprovalLineService.php" }
  - { component: COMP-004, path: "app/Http/Controllers/Api/TodoController.php" }
  - { component: COMP-005, path: "app/Services/AiCacheService.php" }
  - { component: COMP-006, path: "app/Services/NotificationService.php" }

# 의존성
dependencies:
  external:
    - { name: "laravel/framework", version: "10+" }
    - { name: "php", version: ">=8.1" }
    - { name: "mysql", version: "8.0+" }
    - { name: "redis", version: "7.0+" }
    - { name: "qdrant/qdrant", version: "latest" }
  internal: []
---

## 1. Architecture Overview (아키텍처 개요)

### 1.1 시스템 컨텍스트

```mermaid
graph TB
    User[사용자/프론트엔드]
    BE[워크플랫폼 백엔드]
    DB[(MySQL)]
    Cache[(Redis)]
    Qdrant[Qdrant Vector DB]
    AI[Gemini API]

    User --> BE
    BE --> DB
    BE --> Cache
    BE --> Qdrant
    BE --> AI
```

### 1.2 고수준 설계

```
┌─────────────────────────────────────────────────────────────┐
│                    Presentation Layer                         │
│  ┌─────────────────────────────────────────────────────────┐ │
│  │              Routes (routes/api/)                       │ │
│  │  auth.php │ todo.php │ approval.php │ ai.php │ board.php │ │
│  └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    Middleware Layer                          │
│  ┌─────────────────┬─────────────────┬─────────────────────┐ │
│  │   JWT Auth      │   Rate Limit     │      RBAC          │ │
│  │   Middleware    │   Middleware     │    Middleware       │ │
│  └─────────────────┴─────────────────┴─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    Controller Layer                          │
│  ┌─────────────────┬─────────────────┬─────────────────────┐ │
│  │  AuthController │ TodoController  │ ApprovalController  │ │
│  │  BoardController│ AIController    │ NotificationControl │ │
│  └─────────────────┴─────────────────┴─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                     Service Layer                             │
│  ┌─────────────────┬─────────────────┬─────────────────────┐ │
│  │ApprovalLineSvc  │  AiCacheService  │ NotificationService │ │
│  │ApprovalService  │  AiContextService│                   │ │
│  └─────────────────┴─────────────────┴─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Model Layer                              │
│  ┌─────────────────┬─────────────────┬─────────────────────┐ │
│  │     User        │      Todo       │     Approval        │ │
│  │   AiCache       │      Board      │    Notification     │ │
│  └─────────────────┴─────────────────┴─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Data Layer                               │
│  ┌─────────────────┬─────────────────┬─────────────────────┐ │
│  │     MySQL       │     Redis       │      Qdrant        │ │
│  │   (Eloquent)    │    (Cache)      │   (Vector DB)       │ │
│  └─────────────────┴─────────────────┴─────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

---

## 2. Component Design (컴포넌트 설계)

### 2.1 핵심 컴포넌트

```mermaid
classDiagram
    class AuthController {
        +login(Request)
        +register(Request)
        +logout(Request)
        +me(Request)
    }

    class ApprovalService {
        +approve(approval, comment)
        +reject(approval, comment)
        +adminApprove(todo, comment)
        +createApproval(approvable)
    }

    class ApprovalLineService {
        +generateApprovalLine(user)
        +getNextApprover(approval)
        +skipInactiveApprovers(line)
        +createSnapshot(user)
    }

    class TodoController {
        +index(Request)
        +show(Request, id)
        +store(Request)
        +update(Request, id)
        +destroy(Request, id)
        +submit(Request, id)
    }

    class AiCacheService {
        +getCachedResponse(input)
        +saveCachedResponse(input, response)
        +isCached(input)
        +invalidate(input)
    }

    class NotificationService {
        +sendNotification(user, notification)
        +markAsRead(notification)
        +getUnreadCount(user)
        +broadcast(notification)
    }

    AuthController --> NotificationService
    TodoController --> ApprovalService
    TodoController --> ApprovalLineService
    ApprovalService --> NotificationService
    AiCacheService --> Cache
    NotificationService --> Broadcast
```

### 2.2 컴포넌트 설명

| ID | 컴포넌트 | 책임 | 의존성 |
|----|----------|------|--------|
| COMP-001 | AuthController | 로그인, 회원가입, JWT 발급 | NotificationService |
| COMP-002 | ApprovalService | 결재 승인/반려 로직 | NotificationService |
| COMP-003 | ApprovalLineService | 결재라인 생성, 조직도 조회 | User 모델 |
| COMP-004 | TodoController | 업무일지 CRUD, 결재 요청 | ApprovalService, ApprovalLineService |
| COMP-005 | AiCacheService | AI 응답 캐싱 | Redis |
| COMP-006 | NotificationService | 알림 발송, Broadcasting | Redis Broadcasting |

---

## 3. Data Model (데이터 모델)

### 3.1 엔티티 설계

```mermaid
erDiagram
    User {
        bigint id PK
        string name
        string email UK
        string password
        bigint position_id FK
        tinyint is_admin
        timestamp created_at
        timestamp updated_at
    }

    Todo {
        bigint id PK
        bigint user_id FK
        date title
        json morning_data
        json afternoon_data
        json overtime_data
        tinyint is_holiwork
        tinyint is_overtime
        tinyint approval_status
        json expense_data
        timestamp submitted_at
        timestamp approved_at
        timestamp created_at
        timestamp updated_at
    }

    Approval {
        bigint id PK
        string approvable_type
        bigint approvable_id
        int order_no
        bigint approver_id FK
        string approver_snapshot_name
        string approver_snapshot_position
        tinyint status
        tinyint skip_flag
        text comment
        timestamp approved_at
        timestamp created_at
        timestamp updated_at
    }

    ApprovalExpense {
        bigint id PK
        bigint approval_id FK
        tinyint payment_method
        string reason
        string category
        decimal amount
        string usage
        timestamp created_at
    }

    AiCache {
        bigint id PK
        string input_hash UK
        text response
        timestamp created_at
        timestamp expires_at
    }

    User ||--o{ Todo : creates
    Todo ||--o{ Approval : has
    Approval ||--o{ ApprovalExpense : contains
    User ||--o{ Approval : approves
```

### 3.2 데이터 스키마

```php
// User 모델
class User extends Authenticatable
{
    protected $fillable = [
        'name', 'email', 'password', 'position_id', 'is_admin'
    ];

    protected $hidden = [
        'password', 'remember_token'
    ];

    public function todos()
    {
        return $this->hasMany(Todo::class);
    }

    public function approvals()
    {
        return $this->hasMany(Approval::class, 'approver_id');
    }
}

// Todo 모델
class Todo extends Model
{
    protected $fillable = [
        'user_id', 'title', 'morning_data', 'afternoon_data',
        'overtime_data', 'is_holiwork', 'is_overtime',
        'approval_status', 'expense_data', 'submitted_at', 'approved_at'
    ];

    protected $casts = [
        'morning_data' => 'array',
        'afternoon_data' => 'array',
        'overtime_data' => 'array',
        'expense_data' => 'array',
        'submitted_at' => 'datetime',
        'approved_at' => 'datetime',
    ];

    public function user()
    {
        return $this->belongsTo(User::class);
    }

    public function approvals()
    {
        return $this->morphMany(Approval::class, 'approvable');
    }
}

// Approval 모델
class Approval extends Model
{
    protected $fillable = [
        'approvable_type', 'approvable_id', 'order_no',
        'approver_id', 'approver_snapshot_name', 'approver_snapshot_position',
        'status', 'skip_flag', 'comment', 'approved_at'
    ];

    public function approvable()
    {
        return $this->morphTo();
    }

    public function approver()
    {
        return $this->belongsTo(User::class, 'approver_id');
    }

    public function expenses()
    {
        return $this->hasMany(ApprovalExpense::class);
    }
}

// AiCache 모델
class AiCache extends Model
{
    protected $fillable = [
        'input_hash', 'response', 'created_at', 'expires_at'
    ];

    protected $casts = [
        'created_at' => 'datetime',
        'expires_at' => 'datetime',
    ];
}
```

---

## 4. API Design (API 설계)

### 4.1 REST API 엔드포인트

```yaml
# 인증
POST /api/v4/auth/login
Request:
  email: string
  password: string
Response:
  token: string
  user: User

POST /api/v4/auth/register
Request:
  name: string
  email: string
  password: string
Response:
  user: User

GET /api/v4/auth/user
Response:
  user: User

# 업무일지
GET /api/v4/todo?page=1&pageSize=15&keyword=&complete=
Response:
  data: Todo[]
  current_page: number
  total: number
  per_page: number

POST /api/v4/todo
Request:
  title: string (YYYY-MM-DD)
  morning_data: string (JSON)
  afternoon_data: string (JSON)
  overtime_data: string (JSON)
  is_holiwork: boolean
  expense_data: string (JSON)
Response:
  id: number

PUT /api/v4/todo/{id}
Request: (same as POST)
Response:
  id: number

DELETE /api/v4/todo/{id}
Response:
  success: boolean

POST /api/v4/todo/{id}/submit
Response:
  success: boolean
  message: string
  data: Todo

# 결재
POST /api/v4/todo/{id}/approve
Request:
  comment: string
Response:
  success: boolean
  message: string
  data: Todo

POST /api/v4/todo/{id}/reject
Request:
  comment: string
Response:
  success: boolean
  message: string
  data: Todo

POST /api/v4/todo/{id}/admin-approve
Request:
  comment: string
Response:
  success: boolean
  message: string
  data: Todo

# AI
GET /api/v4/ai/cache?input=
Response:
  cached: boolean
  response: string

POST /api/v4/ai/cache
Request:
  input: string
  response: string
Response:
  success: boolean

# 알림
GET /api/v4/notification
Response:
  data: Notification[]
  unread_count: number

POST /api/v4/notification/{id}/read
Response:
  success: boolean
```

### 4.2 내부 서비스 인터페이스

```php
// ApprovalService 인터페이스
interface ApprovalServiceInterface
{
    public function approve(Approval $approval, string $comment): bool;
    public function reject(Approval $approval, string $comment): bool;
    public function adminApprove(Todo $todo, string $comment): bool;
    public function createApproval(Approvable $model): Collection;
}

// ApprovalLineService 인터페이스
interface ApprovalLineServiceInterface
{
    public function generateApprovalLine(User $user): Collection;
    public function getNextApprover(Approval $approval): ?User;
    public function skipInactiveApprovers(Collection $line): Collection;
    public function createSnapshot(User $user): array;
}

// AiCacheService 인터페이스
interface AiCacheServiceInterface
{
    public function getCachedResponse(string $input): ?string;
    public function saveCachedResponse(string $input, string $response): void;
    public function isCached(string $input): bool;
    public function invalidate(string $input): bool;
}
```

---

## 5. Flow Design (플로우 설계)

### 5.1 업무일지 결재 플로우

```mermaid
sequenceDiagram
    participant User
    participant TodoController
    participant ApprovalLineService
    participant ApprovalService
    participant NotificationService
    participant DB

    User->>TodoController: POST /api/v4/todo/{id}/submit
    TodoController->>DB: todo 조회 (approval_status = 0 확인)
    TodoController->>ApprovalLineService: generateApprovalLine(user)
    ApprovalLineService->>DB: 조직도 조회
    ApprovalLineService->>DB: 결재자 생성 (휴직자 스킵)
    ApprovalLineService-->>TodoController: 결재라인 반환
    TodoController->>DB: todo.approval_status = 2
    TodoController->>DB: approvals 저장
    TodoController->>NotificationService: 알림 발송
    NotificationService->>User: WebSocket 푸시
    TodoController-->>User: 200 OK
```

### 5.2 결재 승인 플로우

```mermaid
sequenceDiagram
    participant Approver
    participant TodoController
    participant ApprovalService
    participant NotificationService
    participant DB

    Approver->>TodoController: POST /api/v4/todo/{id}/approve
    TodoController->>DB: 결재 조회 (status = 2 확인)
    TodoController->>ApprovalService: approve(approval, comment)
    ApprovalService->>DB: 현재 결재 status = 3
    ApprovalService->>ApprovalService: 다음 결재자 확인
    alt 다음 결재자 있음
        ApprovalService->>DB: 다음 결재자 status = 2
    else 마지막 결재자
        ApprovalService->>DB: todo.approval_status = 3
    end
    ApprovalService->>NotificationService: 완료 알림
    NotificationService->>User: WebSocket 푸시
    ApprovalService-->>TodoController: true
    TodoController-->>Approver: 200 OK
```

### 5.3 AI 캐싱 플로우

```mermaid
sequenceDiagram
    participant User
    participant AIController
    participant AiCacheService
    participant Redis
    participant Gemini

    User->>AIController: GET /api/v4/ai/cache?input=xxx
    AIController->>AiCacheService: getCachedResponse(input)
    AiCacheService->>Redis: GET ai:{hash}
    alt 캐시 히트
        Redis-->>AiCacheService: 캐시된 응답
        AiCacheService-->>AIController: response
    else 캐시 미스
        AiCacheService-->>AIController: null
        AIController->>Gemini: API 요청
        Gemini-->>AIController: 응답
        AIController->>AiCacheService: saveCachedResponse(input, response)
        AiCacheService->>Redis: SET ai:{hash} (TTL 7일)
    end
    AIController-->>User: response
```

---

## 6. Directory Structure (디렉토리 구조)

```
app/
├── Http/
│   ├── Controllers/
│   │   └── Api/
│   │       ├── Auth/
│   │       │   ├── LoginController.php
│   │       │   ├── RegisterController.php
│   │       │   └── SSOController.php
│   │       ├── Approval/
│   │       │   ├── CompletedController.php
│   │       │   ├── DecidedController.php
│   │       │   ├── DeniedController.php
│   │       │   ├── ExpenseController.php
│   │       │   ├── ReferenceController.php
│   │       │   ├── StanbyController.php
│   │       │   └── UndecidedController.php
│   │       ├── AiCacheController.php
│   │       ├── AiContextController.php
│   │       ├── BoardController.php
│   │       ├── BoardSetupController.php
│   │       ├── NotificationController.php
│   │       └── TodoController.php
│   ├── Middleware/
│   │   ├── JwtAuthenticate.php
│   │   ├── RateLimit.php
│   │   └── CheckPermission.php
│   └── Requests/
│       ├── LoginRequest.php
│       ├── TodoStoreRequest.php
│       └── ApprovalRequest.php
├── Models/
│   ├── User.php
│   ├── Todo.php
│   ├── Approval.php
│   ├── ApprovalExpense.php
│   ├── Board.php
│   ├── AiCache.php
│   └── Notification.php
├── Services/
│   ├── ApprovalService.php
│   ├── ApprovalLineService.php
│   ├── AiCacheService.php
│   ├── AiContextService.php
│   └── NotificationService.php
├── Events/
│   ├── TodoSubmitted.php
│   ├── ApprovalCompleted.php
│   └── NotificationCreated.php
└── Listeners/
    ├── SendApprovalNotification.php
    └── UpdateNotificationCount.php

routes/
└── api/
    ├── auth.php
    ├── todo.php
    ├── approval.php
    ├── ai.php
    ├── board.php
    └── notification.php

database/
├── migrations/
│   ├── 2024_01_01_000001_create_users_table.php
│   ├── 2024_01_01_000002_create_todos_table.php
│   ├── 2024_01_01_000003_create_approvals_table.php
│   ├── 2024_01_01_000004_create_approval_expenses_table.php
│   ├── 2024_01_01_000005_create_ai_caches_table.php
│   └── 2024_01_01_000006_create_notifications_table.php
└── seeders/
    └── DatabaseSeeder.php
```

---

## 7. Technology Decisions (기술 결정)

| 결정 | 선택 | 대안 | 선택 이유 |
|------|------|------|-----------|
| 언어 | PHP 8.1+ | Python, Node.js | Laravel 생태계, 엔터프라이즈 지원 |
| 프레임워크 | Laravel 10+ | Symfony, Lumen | 풍부한 기능, 쉬운 개발 |
| 데이터베이스 | MySQL 8.0+ | PostgreSQL, MongoDB | RDBMS 안정성, JSON 지원 |
| 캐시 | Redis 7.0+ | Memcached | 풍부한 데이터 구조 |
| 인증 | JWT | Session, OAuth | 무상태, 프론트엔드 분리 |
| API 스타일 | RESTful | GraphQL | 단순성, 표준화 |
| WebSocket | Laravel Echo | Pusher, Socket.io | Laravel 통합 |

---

## 8. Security Considerations (보안 고려사항)

| 위협 | 완화 방안 |
|------|-----------|
| SQL 인젝션 | Eloquent ORM, 파라미터 바인딩 |
| XSS | 입력 이스케이프, CSP 헤더 |
| CSRF | CSRF 토큰, SameSite 쿠키 |
| 무단 접근 | JWT 미들웨어, RBAC |
| Brute Force | Rate Limiting, 로그인 시도 제한 |
| 민감 정보 노출 | 로그 필터링, 비밀번호 해싱 (bcrypt) |
| API 키 노출 | 환경 변수, .gitignore |

---

## 9. Performance Considerations (성능 고려사항)

| 지표 | 목표 | 측정 방법 |
|------|------|-----------|
| API 응답 시간 | < 500ms (p95) | Laravel Telescope |
| DB 쿼리 시간 | < 200ms (p95) | 쿼리 로그 |
| 캐시 적중률 | > 30% | Redis 모니터링 |
| 동시 접속자 | 1000+ | 부하 테스트 |
| 메모리 사용량 | < 512MB | Laravel Horizon |
