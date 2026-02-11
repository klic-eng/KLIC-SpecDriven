# 워크플랫폼 프론트엔드: Technical Design

---
spec_id: "workplatform-frontend"
phase: "design"
version: "1.0.0"
created_at: "2026-01-27 16:00:00"
updated_at: "2026-01-27 16:00:00"

# 자동화용 컴포넌트 테이블
components:
  - { id: COMP-001, name: AuthProvider, type: context, status: pending }
  - { id: COMP-002, name: AIChatbot, type: component, status: pending }
  - { id: COMP-003, name: NotificationService, type: service, status: pending }
  - { id: COMP-004, name: ApprovalUI, type: component, status: pending }
  - { id: COMP-005, name: KnowledgeBoard, type: component, status: pending }
  - { id: COMP-006, name: ExcelExport, type: util, status: pending }

# 파일 매핑
file_mapping:
  - { component: COMP-001, path: "app/(main)/components/contexts/AuthContext.js" }
  - { component: COMP-002, path: "components/AIChatbot/index.js" }
  - { component: COMP-003, path: "app/(main)/components/layout/actions/index.js" }
  - { component: COMP-004, path: "app/(main)/approval/page.js" }
  - { component: COMP-005, path: "app/(main)/knowledge/page.js" }
  - { component: COMP-006, path: "app/api/xlsx/sheet/sheet.js" }

# 의존성
dependencies:
  external:
    - { name: "next", version: "13.4+" }
    - { name: "react", version: "18+" }
    - { name: "@google/generative-ai", version: "latest" }
    - { name: "axios", version: "latest" }
  internal: []
---

## 1. Architecture Overview (아키텍처 개요)

### 1.1 시스템 컨텍스트

```mermaid
graph TB
    User[사용자]
    FE[워크플랫폼 프론트엔드]
    BE[워크플랫폼 백엔드]
    AI[Gemini API]
    Qdrant[Qdrant Vector DB]

    User --> FE
    FE --> BE
    FE --> AI
    BE --> Qdrant
```

### 1.2 고수준 설계

```
┌─────────────────────────────────────────────────────────────┐
│                   Presentation Layer                         │
│  ┌─────────────────┐  ┌─────────────────┐  ┌───────────────┐ │
│  │   Pages         │  │   UI Components │  │   Effects     │ │
│  │  (App Router)   │  │  (Client/Server)│  │  (AI Anim)    │ │
│  └─────────────────┘  └─────────────────┘  └───────────────┘ │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      State Management                        │
│  ┌─────────────────┐  ┌─────────────────┐  ┌───────────────┐ │
│  │  React Context  │  │   Server Actions│  │   Hooks       │ │
│  │  (Auth, User)   │  │  (Direct DB)     │  │  (Custom)     │ │
│  └─────────────────┘  └─────────────────┘  └───────────────┘ │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Service Layer                            │
│  ┌─────────────────┐  ┌─────────────────┐  ┌───────────────┐ │
│  │   API Client    │  │  AI Service     │  │  Notification  │ │
│  │  (axios)        │  │  (Gemini)       │  │  (WebSocket)  │ │
│  └─────────────────┘  └─────────────────┘  └───────────────┘ │
└─────────────────────────────────────────────────────────────┘
                              │
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                      Data Layer                               │
│  ┌─────────────────┐  ┌─────────────────┐  ┌───────────────┐ │
│  │  Backend API    │  │  AI Cache       │  │  Session Store │ │
│  │  (REST)         │  │  (Local/Session)│  │  (Cookie)     │ │
│  └─────────────────┘  └─────────────────┘  └───────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

---

## 2. Component Design (컴포넌트 설계)

### 2.1 핵심 컴포넌트

```mermaid
classDiagram
    class AuthProvider {
        +user: User
        +token: string
        +login(credentials)
        +logout()
        +subscribeUser()
        +unsubscribeUser()
    }

    class AIChatbot {
        +messages: Message[]
        +isProcessing: boolean
        +effects: Effects
        +executeAIResponse(action)
        +startHyperSpaceEffect()
        +stopHyperSpaceEffect()
        +toggleGoldenCursor()
    }

    class NotificationService {
        +menuNewDataCount()
        +notyNewDataCount()
        +sendNotification(notification)
    }

    class ApprovalUI {
        +approvals: Approval[]
        +status: ApprovalStatus
        +approve(id, comment)
        +reject(id, comment)
    }

    class KnowledgeBoard {
        +categories: Category[]
        +posts: Post[]
        +createCategory(name)
        +updateCategory(id, data)
        +movePosts(ids, categoryId)
    }

    class ExcelExport {
        +createCover(data)
        +createSheet(data)
        +createSummary(requirements)
    }

    AuthProvider --> NotificationService
    AIChatbot --> NotificationService
    ApprovalUI --> NotificationService
    KnowledgeBoard --> NotificationService
```

### 2.2 컴포넌트 설명

| ID | 컴포넌트 | 책임 | 의존성 |
|----|----------|------|--------|
| COMP-001 | AuthProvider | JWT 인증, 사용자 세션 관리 | NotificationService |
| COMP-002 | AIChatbot | AI 응답, 시각적 효과, 프롬프트 생성 | Gemini API, Cache |
| COMP-003 | NotificationService | 알림 발송, 카운트 관리 | WebSocket |
| COMP-004 | ApprovalUI | 결재 목록, 상세, 액션 | Backend API |
| COMP-005 | KnowledgeBoard | 게시판, 카테고리, 게시물 이동 | Backend API |
| COMP-006 | ExcelExport | 엑셀 리포트 생성 | xlsx 라이브러리 |

---

## 3. Data Model (데이터 모델)

### 3.1 엔티티 설계

```mermaid
erDiagram
    User {
        bigint id PK
        string name
        string email
        bigint position_id FK
        boolean is_admin
    }

    Todo {
        bigint id PK
        bigint user_id FK
        date title
        json morning_data
        json afternoon_data
        json overtime_data
        tinyint approval_status
    }

    Approval {
        bigint id PK
        bigint approvable_id FK
        int order_no
        bigint approver_id FK
        string approver_snapshot_name
        tinyint status
        text comment
    }

    AiCache {
        bigint id PK
        string input_hash UK
        text response
        datetime created_at
    }

    User ||--o{ Todo : creates
    Todo ||--o{ Approval : has
```

### 3.2 데이터 스키마

```typescript
// 인증 컨텍스트
interface AuthContext {
  user: User | null;
  token: string | null;
  login: (credentials: LoginCredentials) => Promise<void>;
  logout: () => void;
  subscribeUser: () => void;
  unsubscribeUser: () => void;
}

// 사용자
interface User {
  id: number;
  name: string;
  email: string;
  position: Position;
  is_admin: boolean;
}

// AI 챗봇 상태
interface AIChatbotState {
  messages: Message[];
  isProcessing: boolean;
  effects: {
    hyperSpace: boolean;
    matrix: boolean;
    goldenCursor: boolean;
  };
}

// 업무일지
interface Todo {
  id: number;
  user_id: number;
  title: string; // YYYY-MM-DD
  morning_data: WorkData;
  afternoon_data: WorkData;
  overtime_data: WorkData;
  is_holiwork: boolean;
  is_overtime: boolean;
  approval_status: ApprovalStatus;
  expense_data: ExpenseData;
  submitted_at: string;
  approved_at: string;
}

// 결재 상태
enum ApprovalStatus {
  DRAFT = 0,
  REJECTED = 1,
  PENDING = 2,
  APPROVED = 3
}
```

---

## 4. API Design (API 설계)

### 4.1 Backend API 연동

```yaml
# 인증
POST /api/v4/auth/login
Request:
  email: string
  password: string
Response:
  token: string
  user: User

# 업무일지
GET /api/v4/todo?page=1&pageSize=15
Response:
  data: Todo[]
  current_page: number
  total: number

POST /api/v4/todo
Request:
  title: string
  morning_data: string (JSON)
  afternoon_data: string (JSON)
  overtime_data: string (JSON)
Response:
  id: number

# 결재
POST /api/v4/todo/{id}/submit
Response:
  success: boolean
  message: string
  data: Todo

POST /api/v4/todo/{id}/approve
Request:
  comment: string
Response:
  success: boolean
```

### 4.2 Gemini API

```typescript
// AI 응답 전송
interface SendMessageRequest {
  message: string;
  sessionId: string;
  context?: Message[];
}

interface SendMessageResponse {
  response: string;
  cached: boolean;
}
```

---

## 5. Flow Design (플로우 설계)

### 5.1 인증 플로우

```mermaid
sequenceDiagram
    participant User
    participant Login
    participant Backend
    participant AuthProvider

    User->>Login: 이메일/비밀번호 입력
    Login->>Backend: POST /api/v4/auth/login
    Backend-->>Login: JWT 토큰, 사용자 정보
    Login->>AuthProvider: setToken, setUser
    AuthProvider->>User: 대시보드로 이동
```

### 5.2 업무일지 결재 플로우

```mermaid
sequenceDiagram
    participant User
    participant TodoPage
    participant Backend
    participant Notification

    User->>TodoPage: 업무일지 작성
    TodoPage->>Backend: POST /api/v4/todo
    Backend-->>TodoPage: 생성된 ID
    User->>TodoPage: 결재 요청
    TodoPage->>Backend: POST /api/v4/todo/{id}/submit
    Backend->>Backend: 결재라인 생성
    Backend->>Notification: 알림 발송
    Notification-->>User: 알림 수신
```

### 5.3 AI 챗봇 플로우

```mermaid
sequenceDiagram
    participant User
    participant AIChatbot
    participant Cache
    participant Gemini

    User->>AIChatbot: 메시지 입력
    AIChatbot->>Cache: 캐시 확인
    alt 캐시 히트
        Cache-->>AIChatbot: 캐시된 응답
        AIChatbot-->>User: 응답 표시
    else 캐시 미스
        AIChatbot->>Gemini: API 요청
        Gemini-->>AIChatbot: 응답
        AIChatbot->>Cache: 캐시 저장
        AIChatbot-->>User: 응답 표시
    end
```

---

## 6. Directory Structure (디렉토리 구조)

```
app/
├── (main)/
│   ├── layout.js                   # 루트 레이아웃
│   ├── page.js                     # 대시보드
│   ├── approval/                   # 결재 페이지
│   │   ├── (status)/
│   │   │   ├── completed/page.js
│   │   │   ├── decided/page.js
│   │   │   ├── denied/page.js
│   │   │   ├── reference/page.js
│   │   │   ├── reports/page.js
│   │   │   ├── stanby/page.js
│   │   │   └── undecided/page.js
│   │   └── [id]/page.js           # 결재 상세
│   ├── knowledge/                  # 지식관리
│   │   ├── page.js
│   │   └── actions/
│   │       └── index.js
│   └── components/
│       ├── layout/
│       │   ├── Header.js
│       │   ├── Sidebar.js
│       │   └── actions/
│       │       └── index.js       # subscribeUser, unsubscribeUser
│       └── AIChatbot/
│           ├── index.js           # 메인 컴포넌트
│           ├── action-executor.js # 액션 실행
│           ├── ai-system-prompt.js
│           ├── pre-processor.js
│           └── text-format-mapper.js
├── api/
│   └── xlsx/
│       └── sheet/
│           ├── cover.js           # 커버 생성
│           ├── sheet.js           # 시트 생성
│           └── summary/
│               ├── requirements.js
│               └── wbs.js
├── manifest.js                     # PWA 매니페스트
└── lib/
    └── api/
        └── gemini.js              # Gemini API 클라이언트

components/
├── AIChatbot/
│   ├── ai-data.js                 # 세션 데이터 관리
│   └── example-usage.js

hooks/
├── useAiIndexing.js
└── usePermission.js
```

---

## 7. Technology Decisions (기술 결정)

| 결정 | 선택 | 대안 | 선택 이유 |
|------|------|------|-----------|
| 프레임워크 | Next.js 13.4+ | Remix, Vite | App Router, Server Components |
| 상태 관리 | React Context | Redux, Zustand | 간단한 상태, 내장 |
| UI 라이브러리 | 없음 (순수 CSS) | Material-UI, Ant Design | 커스터마이징 |
| HTTP 클라이언트 | axios | fetch, ky | 인터셉터, 타임아웃 |
| AI API | Gemini | OpenAI, Claude | Google 생태계 |
| 스타일링 | CSS Modules | Tailwind, styled-components | Next.js 기본 지원 |

---

## 8. Security Considerations (보안 고려사항)

| 위협 | 완화 방안 |
|------|-----------|
| XSS | React 자동 이스케이프, dangerouslySetInnerHTML 사용 제한 |
| CSRF | SameSite 쿠키, CSRF 토큰 |
| JWT 노출 | localStorage 대신 httpOnly 쿠키 사용 권장 |
| API 키 노출 | 서버사이드 프록시, 환경 변수 |
| 무단 접근 | usePermission 훅으로 권한 체크 |

---

## 9. Performance Considerations (성능 고려사항)

| 지표 | 목표 | 측정 방법 |
|------|------|-----------|
| 페이지 로딩 | < 2s (p95) | Lighthouse |
| AI 응답 캐시 조회 | < 100ms | Performance API |
| 첫 페인트 | < 1s | Lighthouse FCP |
| TTI | < 3s | Lighthouse TTI |
| 번들 크기 | < 500KB | webpack-bundle-analyzer |
