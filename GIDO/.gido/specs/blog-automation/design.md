---
spec_id: "blog-automation"
version: "1.0.0"
---

# 블로그 자동화 시스템 - 설계 문서

## 1. 아키텍처

```mermaid
graph TD
    subgraph Frontend["GIDO Web Dashboard (React 19 + Vite)"]
        Accounts["/blog/accounts<br/>계정 연동 관리"]
        Editor["/blog/editor<br/>마크다운 에디터"]
        Publish["/blog/publish<br/>발행 (단일/크로스)"]
        Schedule["/blog/schedule<br/>예약 발행 관리"]
        History["/blog/history<br/>발행 이력"]
    end

    subgraph Backend["GIDO Axum Server (Rust Backend)"]
        AccountAPI["/api/blog/accounts<br/>OAuth 토큰 관리"]
        PostAPI["/api/blog/posts<br/>글 CRUD"]
        PublishAPI["/api/blog/publish<br/>발행 API"]
        ScheduleAPI["/api/blog/schedule<br/>예약 큐 관리"]

        subgraph Services["Internal Services"]
            Scheduler["Scheduler<br/>(Tokio)"]
            DB["SQLite DB"]
            OAuth["OAuth Client"]
        end
    end

    subgraph External["External APIs"]
        Naver["네이버 블로그 API<br/>(v3)"]
        Tistory["티스토리 API<br/>(v1)"]
    end

    Accounts --> AccountAPI
    Editor --> PostAPI
    Publish --> PublishAPI
    Schedule --> ScheduleAPI
    History --> PostAPI

    AccountAPI --> OAuth
    AccountAPI --> DB
    PostAPI --> DB
    PublishAPI --> OAuth
    PublishAPI --> Naver
    PublishAPI --> Tistory
    ScheduleAPI --> Scheduler
    ScheduleAPI --> DB
    Scheduler --> PublishAPI
```

## 2. 데이터 모델

### 2.1 BlogAccount (블로그 계정)

```rust
pub struct BlogAccount {
    pub id: i64,
    pub platform: Platform,        // Naver, Tistory
    pub blog_id: String,           // 블로그 식별자
    pub blog_name: String,         // 블로그 이름
    pub access_token: String,      // 암호화된 토큰
    pub refresh_token: Option<String>,
    pub token_expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub enum Platform {
    Naver,
    Tistory,
}
```

### 2.2 BlogPost (글)

```rust
pub struct BlogPost {
    pub id: i64,
    pub title: String,
    pub content: String,           // 마크다운
    pub status: PostStatus,        // Draft, Published, Scheduled
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub enum PostStatus {
    Draft,
    Published,
    Scheduled,
}
```

### 2.3 PublishRecord (발행 기록)

```rust
pub struct PublishRecord {
    pub id: i64,
    pub post_id: i64,
    pub platform: Platform,
    pub platform_post_id: String,  // 플랫폼별 글 ID
    pub url: String,               // 발행된 URL
    pub status: PublishStatus,     // Success, Failed
    pub error_message: Option<String>,
    pub published_at: DateTime<Utc>,
}

pub enum PublishStatus {
    Success,
    Failed,
    Pending,
}
```

### 2.4 ScheduleEntry (예약 항목)

```rust
pub struct ScheduleEntry {
    pub id: i64,
    pub post_id: i64,
    pub platforms: Vec<Platform>,  // 발행 대상 플랫폼
    pub scheduled_at: DateTime<Utc>,
    pub status: ScheduleStatus,    // Pending, Completed, Cancelled
    pub created_at: DateTime<Utc>,
}

pub enum ScheduleStatus {
    Pending,
    Completed,
    Cancelled,
    Failed,
}
```

## 3. API 엔드포인트

### 3.1 계정 관리

| Method | Path | 설명 |
|--------|------|------|
| GET | /api/blog/accounts | 연결된 계정 목록 |
| POST | /api/blog/accounts/naver/auth | 네이버 OAuth 시작 |
| GET | /api/blog/accounts/naver/callback | 네이버 OAuth 콜백 |
| POST | /api/blog/accounts/tistory/auth | 티스토리 OAuth 시작 |
| GET | /api/blog/accounts/tistory/callback | 티스토리 OAuth 콜백 |
| DELETE | /api/blog/accounts/:id | 계정 연결 해제 |

### 3.2 글 관리

| Method | Path | 설명 |
|--------|------|------|
| GET | /api/blog/posts | 글 목록 |
| POST | /api/blog/posts | 글 생성 |
| GET | /api/blog/posts/:id | 글 조회 |
| PUT | /api/blog/posts/:id | 글 수정 |
| DELETE | /api/blog/posts/:id | 글 삭제 |
| POST | /api/blog/posts/:id/autosave | 임시 저장 |

### 3.3 발행

| Method | Path | 설명 |
|--------|------|------|
| POST | /api/blog/publish | 즉시 발행 (단일/크로스) |
| GET | /api/blog/publish/history | 발행 이력 |
| POST | /api/blog/publish/:id/retry | 재시도 |

### 3.4 예약

| Method | Path | 설명 |
|--------|------|------|
| GET | /api/blog/schedule | 예약 목록 |
| POST | /api/blog/schedule | 예약 등록 |
| DELETE | /api/blog/schedule/:id | 예약 취소 |

## 4. 프론트엔드 컴포넌트

```
web/src/pages/blog/
├── index.tsx              # 블로그 대시보드 메인
├── AccountsPage.tsx       # 계정 연동 관리
├── EditorPage.tsx         # 마크다운 에디터
├── PublishPage.tsx        # 발행 설정
├── SchedulePage.tsx       # 예약 관리
└── HistoryPage.tsx        # 발행 이력

web/src/components/blog/
├── AccountCard.tsx        # 계정 카드
├── MarkdownEditor.tsx     # 마크다운 에디터
├── PlatformSelector.tsx   # 플랫폼 선택
├── SchedulePicker.tsx     # 예약 일시 선택
└── PublishStatusBadge.tsx # 발행 상태 배지
```

## 5. 백엔드 모듈

```
src/commands/blog/
├── mod.rs                 # 모듈 정의
├── types.rs               # 타입 정의
├── handlers/
│   ├── accounts.rs        # 계정 관리 핸들러
│   ├── posts.rs           # 글 관리 핸들러
│   ├── publish.rs         # 발행 핸들러
│   └── schedule.rs        # 예약 핸들러
├── services/
│   ├── naver.rs           # 네이버 API 클라이언트
│   ├── tistory.rs         # 티스토리 API 클라이언트
│   └── scheduler.rs       # 예약 스케줄러
└── db/
    ├── migrations/        # DB 마이그레이션
    └── queries.rs         # SQL 쿼리
```

## 6. 외부 API 연동

### 6.1 네이버 블로그 API

- 인증: OAuth 2.0
- Base URL: https://openapi.naver.com
- 문서: https://developers.naver.com/docs/blog/

### 6.2 티스토리 API

- 인증: OAuth 2.0
- Base URL: https://www.tistory.com/apis
- 문서: https://tistory.github.io/document-tistory-apis/

## 7. 요구사항 추적 매트릭스 (RTM)

> 요구사항-설계-코드-테스트 연결 추적표

| 요구사항 ID | 설계 섹션 | 코드 위치 | 테스트 케이스 | 상태 |
|-------------|----------|----------|--------------|------|
| G-SFR-AUTH-001 | #3.1 계정 관리 | src/commands/blog/handlers/accounts.rs | test_oauth_naver_flow | 대기 |
| G-SFR-AUTH-002 | #3.1 계정 관리 | src/commands/blog/handlers/accounts.rs | test_oauth_tistory_flow | 대기 |
| G-SFR-AUTH-003 | #3.1 계정 관리 | src/commands/blog/services/token.rs | test_token_refresh | 대기 |
| G-SFR-AUTH-004 | #3.1 계정 관리 | web/src/pages/blog/AccountsPage.tsx | test_connection_status | 대기 |
| G-SFR-EDIT-001 | #4 프론트엔드 | web/src/components/blog/MarkdownEditor.tsx | test_markdown_editor | 대기 |
| G-SFR-EDIT-002 | #4 프론트엔드 | web/src/components/blog/MarkdownEditor.tsx | test_realtime_preview | 대기 |
| G-SFR-EDIT-003 | #3.2 글 관리 | src/commands/blog/handlers/posts.rs | test_image_upload | 대기 |
| G-SFR-PUB-001 | #3.3 발행 | src/commands/blog/services/naver.rs | test_naver_publish | 대기 |
| G-SFR-PUB-002 | #3.3 발행 | src/commands/blog/services/tistory.rs | test_tistory_publish | 대기 |
| G-SFR-PUB-003 | #3.3 발행 | src/commands/blog/handlers/publish.rs | test_publish_url_return | 대기 |
| G-SFR-PUB-004 | #3.3 발행 | src/commands/blog/handlers/publish.rs | test_publish_error_retry | 대기 |
| G-SFR-CROSS-001 | #3.3 발행 | src/commands/blog/handlers/publish.rs | test_crossposting | 대기 |
| G-SFR-CROSS-002 | #3.3 발행 | src/commands/blog/services/markdown.rs | test_markdown_conversion | 대기 |
| G-SFR-CROSS-003 | #3.3 발행 | src/commands/blog/handlers/publish.rs | test_partial_failure | 대기 |
| G-SFR-SCHED-001 | #3.4 예약 | src/commands/blog/services/scheduler.rs | test_scheduled_publish | 대기 |
| G-SFR-SCHED-002 | #3.4 예약 | src/commands/blog/handlers/schedule.rs | test_schedule_queue | 대기 |
| G-SFR-SCHED-003 | #3.4 예약 | src/commands/blog/handlers/schedule.rs | test_schedule_cancel | 대기 |
| G-SFR-HIST-001 | #3.3 발행 | src/commands/blog/handlers/publish.rs | test_history_list | 대기 |
| G-SFR-HIST-002 | #3.3 발행 | src/commands/blog/handlers/publish.rs | test_history_filter | 대기 |

### RTM 범례
- **대기**: 구현 전
- **진행중**: 구현 중
- **완료**: 구현 및 테스트 완료
- **검증됨**: QA 검증 완료
