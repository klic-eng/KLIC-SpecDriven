# 워크플랫폼 백엔드

---
spec_id: "workplatform-backend"
version: "1.0.0"
title: "워크플랫폼 백엔드"
title_en: "Workplatform Backend"
status: draft
priority: high
created_at: "2026-01-27 14:42:06"
updated_at: "2026-01-27 15:30:00"

# 자동화용 요구사항 테이블
requirements:
  functional:
    # 인증 및 사용자 관리 (4)
    - { id: G-SFR-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-003, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-004, tier: Core, priority: SHOULD, status: pending }
    # 업무일지 (6)
    - { id: G-SFR-005, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-006, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-007, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-008, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-009, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-010, tier: MVP, priority: MUST, status: pending }
    # 전자결재 (5)
    - { id: G-SFR-011, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-012, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-013, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-014, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-015, tier: MVP, priority: MUST, status: pending }
    # 게시판 (5)
    - { id: G-SFR-016, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-017, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-018, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-019, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-020, tier: Product, priority: MAY, status: pending }
    # AI 기능 (4)
    - { id: G-SFR-021, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-022, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-023, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-024, tier: Product, priority: MAY, status: pending }
    # 알림 시스템 (3)
    - { id: G-SFR-025, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-026, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-027, tier: Core, priority: SHOULD, status: pending }
    # 프로젝트 관리 (4)
    - { id: G-SFR-028, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-029, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-030, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-031, tier: Product, priority: MAY, status: pending }
    # 조직 및 연락처 (3)
    - { id: G-SFR-032, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-033, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-034, tier: Core, priority: SHOULD, status: pending }
    # 캘린더 및 일정 (2)
    - { id: G-SFR-035, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-036, tier: Core, priority: SHOULD, status: pending }
    # Google 연동 (2)
    - { id: G-SFR-037, tier: Product, priority: MAY, status: pending }
    - { id: G-SFR-038, tier: Product, priority: MAY, status: pending }
    # 파일 관리 (2)
    - { id: G-SFR-039, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-040, tier: Core, priority: SHOULD, status: pending }
  interface:
    - { id: G-INR-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-INR-002, tier: MVP, priority: MUST, status: pending }
  data:
    - { id: G-DAR-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-DAR-002, tier: Core, priority: SHOULD, status: pending }
  performance:
    - { id: G-PRR-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-PRR-002, tier: Core, priority: SHOULD, status: pending }
  security:
    - { id: G-SER-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SER-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SER-003, tier: Core, priority: SHOULD, status: pending }
  ai_compliance:
    - { id: G-AIC-001, tier: MVP, priority: MUST, status: pending }

# 메타데이터
tags: ["laravel", "php", "api", "approval-system", "todo", "ai", "workspace"]
estimation:
  complexity: "high"
  scope: "large"
quality_gates:
  test_coverage: 75
  lint_pass: true
related_files:
  - "backup/.workplatform-backend/app/"
  - "backup/.workplatform-backend/routes/"
dependencies:
  - "laravel/framework"
  - "php": ">=8.1"
---

## 1. 개요

### 1.1 배경

241개 PHP 소스 파일에서 역공학으로 자동 생성된 스펙입니다. 이 프로젝트는 Laravel 기반의 엔터프라이즈 워크플랫폼 백엔드로, 전자결재, 업무일지, 프로젝트 관리, AI 기능, 알림 시스템 등의 API를 제공합니다.

### 1.2 목표

- RESTful API 기반의 백엔드 서비스 제공
- 전자결재 워크플로우 지원 (결재, 반려, 승인)
- 업무일지 작성 및 결재 처리
- 프로젝트/작업/WBS 관리
- AI 챗봇 API (캐싱, 컨텍스트, Qdrant 벡터 검색)
- Gmail/Google Meet 연동
- 실시간 알림 및 채팅

### 1.2.1 대표 검증 시나리오

GIVEN 인증된 사용자가 업무일지 또는 결재 API를 호출하고,
WHEN 요청 데이터가 유효하면,
THEN THE SYSTEM SHALL 권한, 상태 전이, 감사 로그를 검증한 뒤 요청을 처리해야 한다 (**MUST**)

### 1.3 기술 스택

- **Language**: PHP 8.1+
- **Framework**: Laravel 10+
- **Database**: MySQL (추정)
- **Cache**: Redis
- **Queue**: Laravel Queue
- **Broadcasting**: Laravel Echo (WebSocket)
- **Storage**: Local/S3
- **AI**: Qdrant Vector DB, Gemini API

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 인증 및 사용자 관리

🟢 **[G-SFR-001]** MVP
WHEN 사용자가 로그인하면
THE SYSTEM SHALL JWT 토큰을 발급하고 인증 상태를 반환해야 한다 (**MUST**)

> Source: `routes/api/auth.php`, `app/Http/Controllers/Api/Auth/LoginController.php`

🟢 **[G-SFR-002]** MVP
WHEN 사용자가 회원가입하면
THE SYSTEM SHALL 사용자 정보를 저장하고 초기 권한을 할당해야 한다 (**MUST**)

> Source: `app/Http/Controllers/Api/Auth/RegisterController.php`

🟢 **[G-SFR-003]** MVP
WHEN 사용자가 SSO로 인증하면
THE SYSTEM SHALL Mattermost SSO 연동을 통해 인증을 처리해야 한다 (**MUST**)

> Source: `app/Http/Controllers/Api/Auth/SSOController.php`, `app/Http/Controllers/Api/Auth/MattermostAuthController.php`

🔵 **[G-SFR-004]** Core
WHEN 사용자 정보가 필요하면
THE SYSTEM SHOULD 사용자 프로필, 직급, 권한 정보를 반환해야 한다 (**SHOULD**)

> Source: `routes/api/users.php`

### 2.2 업무일지 (Todo)

🟢 **[G-SFR-005]** MVP
WHEN 사용자가 업무일지 목록을 조회하면
THE SYSTEM SHALL 페이지네이션된 목록과 필터링 옵션을 제공해야 한다 (**MUST**)

> Source: `routes/api/todo.php`, `API_DOCUMENTATION.md`

🟢 **[G-SFR-006]** MVP
WHEN 사용자가 업무일지를 등록하면
THE SYSTEM SHALL 오전/오후/야근 업무 데이터와 경비 데이터를 저장해야 한다 (**MUST**)

> Source: `routes/api/todo.php`

```yaml
# morning_data / afternoon_data / overtime_data 구조
WorkData:
  content: string (HTML)
  isFieldTrip: boolean
  location: string (optional)
```

🔵 **[G-SFR-007]** Core
WHEN 사용자가 업무일지를 수정하면
THE SYSTEM SHOULD 작성중 상태인 경우에만 수정을 허용해야 한다 (**SHOULD**)

> Source: `routes/api/todo.php`

🔵 **[G-SFR-008]** Core
WHEN 사용자가 결재를 요청하면
THE SYSTEM SHALL 조직도 기반으로 결재라인을 자동 생성하고 첫 결재자를 "결재중" 상태로 설정해야 한다 (**MUST**)

> Source: `routes/api/todo.php`

```yaml
# 결재라인 자동 생성 로직
ApprovalLine:
  - 팀장 → 본부장 → ... 순서로 자동 구성
  - 휴직자는 skip_flag = 1로 자동 설정
  - 경비내역이 있으면 전자결재 시스템에도 등록
```

🔵 **[G-SFR-009]** Core
WHEN 결재자가 승인하면
THE SYSTEM SHALL 다음 결재자를 "결재중" 상태로 변경하고, 마지막 결재자인 경우 전체를 완료 처리해야 한다 (**MUST**)

> Source: `routes/api/todo.php`

🟢 **[G-SFR-010]** MVP
WHEN 관리자가 직권 승인하면
THE SYSTEM SHALL 모든 결재자를 승인 상태로 변경하고 즉시 완료 처리해야 한다 (**MUST**)

> Source: `routes/api/todo.php`

### 2.3 전자결재 (Approval)

🟢 **[G-SFR-011]** MVP
WHEN 사용자가 결재 목록을 조회하면
THE SYSTEM SHALL 결재 상태별(대기, 진행, 완료, 반려, 참조) 목록을 제공해야 한다 (**MUST**)

> Source: `routes/api/approval.php`

```yaml
# approval_status 값
ApprovalStatus:
  0: 작성중 (Draft)
  1: 반려 (Rejected)
  2: 결재중 (Pending)
  3: 결재완료 (Approved)
```

🔵 **[G-SFR-012]** Core
WHEN 결재 요청이 발생하면
THE SYSTEM SHALL Approval, ApprovalExpense, ApprovalExpenseFuel, ApprovalExpenseCard 테이블에 상세 내역을 저장해야 한다 (**MUST**)

> Source: `routes/api/approval.php`, `app/Http/Controllers/Api/Approval/ExpenseController.php`

🔵 **[G-SFR-013]** Core
WHEN 결재가 반려되면
THE SYSTEM SHALL 현재 결재자를 반려 처리하고 이후 모든 결재자를 반려 상태로 변경해야 한다 (**MUST**)

> Source: `routes/api/approval.php`

🔵 **[G-SFR-014]** Core
[Expense] 시스템은 **SHOULD** 경비 내역(유류비, 개인카드, 법인카드)을 관리해야 한다

> Source: `app/Http/Controllers/Api/Approval/ExpenseController.php`

```yaml
# expense_data 구조
ExpenseData:
  fuel:
    departure: string
    arrival: string
    distance: number
    amount: number
  personalCard: array
    - paymentMethod: string
      reason: string
      category: string
      amount: number
  corporateCard: array
    - paymentMethod: string
      reason: string
      category: string
      amount: number
```

🟢 **[G-SFR-015]** MVP
[Dining] 시스템은 **MUST** 식대 결재 기능을 제공해야 한다

> Source: `app/Http/Controllers/Api/Approval/DiningController.php`

### 2.4 게시판 (Board)

🟢 **[G-SFR-016]** MVP
WHEN 사용자가 게시글 목록을 조회하면
THE SYSTEM SHALL 페이지네이션된 목록과 카테고리 필터링을 제공해야 한다 (**MUST**)

> Source: `routes/api/board.php`, `app/Http/Controllers/Api/BoardController.php`

🔵 **[G-SFR-017]** Core
WHEN 관리자가 게시판 설정을 변경하면
THE SYSTEM SHOULD 게시판별 설정(권한, 필드, 템플릿)을 저장해야 한다 (**SHOULD**)

> Source: `routes/api/boardSetup.php`, `app/Http/Controllers/Api/BoardSetupController.php`

🔵 **[G-SFR-018]** Core
WHEN 사용자가 카테고리를 관리하면
THE SYSTEM SHOULD 카테고리 생성, 수정, 삭제, 정렬 기능을 제공해야 한다 (**SHOULD**)

> Source: `routes/api/boardCategory.php`, `routes/api/boardIndexCategory.php`

🔵 **[G-SFR-019]** Core
WHEN 사용자가 댓글을 작성하면
THE SYSTEM SHOULD 댓글과 대댓글을 저장하고 알림을 발송해야 한다 (**SHOULD**)

> Source: `routes/api/comment.php`

🟡 **[G-SFR-020]** Product
[Optional] 시스템은 **MAY** 게시글 색인(Index) 기능을 제공할 수 있다

> Source: `routes/api/boardIndexCategory.php`

### 2.5 AI 기능

🔵 **[G-SFR-021]** Core
WHEN AI가 응답을 생성하면
THE SYSTEM SHOULD 응답을 캐싱하고 동일 요청에 대해 캐시를 반환해야 한다 (**SHOULD**)

> Source: `routes/api/ai.php`, `app/Http/Controllers/Api/AiCacheController.php`

🔵 **[G-SFR-022]** Core
WHEN AI 컨텍스트가 필요하면
THE SYSTEM SHOULD 대화 기록과 컨텍스트를 관리해야 한다 (**SHOULD**)

> Source: `app/Http/Controllers/Api/AiContextController.php`

🔵 **[G-SFR-023]** Core
WHEN 사용자가 AI 검색을 요청하면
THE SYSTEM SHOULD Qdrant 벡터 DB를 통해 유사 문서를 검색해야 한다 (**SHOULD**)

> Source: `app/Http/Controllers/Api/AiLogQdrantController.php`

🟡 **[G-SFR-024]** Product
[Optional] 시스템은 **MAY** AI 로그를 분석하여 사용 패턴을 추적할 수 있다

> Source: `app/Http/Controllers/Api/AiLogController.php`

### 2.6 알림 시스템

🟢 **[G-SFR-025]** MVP
WHEN 시스템 이벤트가 발생하면
THE SYSTEM SHALL 관련 사용자에게 실시간 알림을 발송해야 한다 (**MUST**)

> Source: `routes/api/notification.php`

🔵 **[G-SFR-026]** Core
WHEN 사용자가 알림을 조회하면
THE SYSTEM SHOULD 읽음/읽지 않음 상태와 알림 목록을 반환해야 한다 (**SHOULD**)

> Source: `routes/api/notification.php`

🔵 **[G-SFR-027]** Core
WHEN 사용자가 알림을 읽으면
THE SYSTEM SHOULD 알림 상태를 읽음으로 변경하고 새 알림 수를 갱신해야 한다 (**SHOULD**)

> Source: `routes/api/notification.php`

### 2.7 프로젝트 관리

🟢 **[G-SFR-028]** MVP
WHEN 사용자가 프로젝트 목록을 조회하면
THE SYSTEM SHALL 프로젝트 정보와 진행률을 반환해야 한다 (**MUST**)

> Source: `routes/api/projects.php`

🔵 **[G-SFR-029]** Core
WHEN 사용자가 간트 차트를 조회하면
THE SYSTEM SHOULD 작업 기간과 의존성 정보를 제공해야 한다 (**SHOULD**)

> Source: `routes/api/gantt.php`

🔵 **[G-SFR-030]** Core
WHEN 사용자가 WBS를 관리하면
THE SYSTEM SHOULD 작업 분류 구조를 저장하고 조회해야 한다 (**SHOULD**)

> Source: `routes/api/wbs.php`

🟡 **[G-SFR-031]** Product
[Optional] 시스템은 **MAY** 웹 시트(Websheet) 기능을 제공할 수 있다

> Source: `routes/api/websheet.php`

### 2.8 조직 및 연락처

🟢 **[G-SFR-032]** MVP
WHEN 사용자가 조직도를 조회하면
THE SYSTEM SHALL 부서, 직급, 사용자 계층 구조를 반환해야 한다 (**MUST**)

> Source: `routes/api/organization.php`

🔵 **[G-SFR-033]** Core
WHEN 사용자가 연락처를 검색하면
THE SYSTEM SHOULD 사용자 정보(이름, 이메일, 전화번호, 부서)를 제공해야 한다 (**SHOULD**)

> Source: `routes/api/contact.php`

🔵 **[G-SFR-034]** Core
WHEN 시스템이 직급 정보를 관리하면
THE SYSTEM SHOULD 직급별 권한 레벨을 설정해야 한다 (**SHOULD**)

> Source: `routes/api/position.php`

### 2.9 캘린더 및 일정

🔵 **[G-SFR-035]** Core
WHEN 사용자가 캘린더를 조회하면
THE SYSTEM SHOULD 일정, 알람, 반복 일정 정보를 제공해야 한다 (**SHOULD**)

> Source: `routes/api/calendar.php`

🔵 **[G-SFR-036]** Core
[Scheduling] 시스템은 **SHOULD** 일정 알람을 체크하고 알림을 발송해야 한다

> Source: `app/Console/Commands/CheckScheduleAlarms.php`

### 2.10 Google 연동

🟡 **[G-SFR-037]** Product
[Optional] 시스템은 **MAY** Gmail API를 통해 새 메일을 확인하고 알림을 발송할 수 있다

> Source: `routes/api/gmail.php`, `app/Console/Commands/CheckGmailNewMessages.php`

🟡 **[G-SFR-038]** Product
[Optional] 시스템은 **MAY** Google Meet 상태를 동기화할 수 있다

> Source: `routes/api/meet.php`, `app/Console/Commands/SyncGoogleMeetStatus.php`

### 2.11 파일 관리

🟢 **[G-SFR-039]** MVP
WHEN 사용자가 파일을 업로드하면
THE SYSTEM SHALL 파일을 저장하고 파일 경로를 반환해야 한다 (**MUST**)

> Source: `routes/api/storage.php`

🔵 **[G-SFR-040]** Core
WHEN 파일이 삭제되면
THE SYSTEM SHOULD 관련 레코드의 파일 참조를 정리하고 이벤트를 발송해야 한다 (**SHOULD**)

> Source: `app/Events/FileDelete.php`, `app/Events/FileRelation.php`

---

## 3. 인터페이스 요구사항 (G-INR-*)

### 3.1 API 엔드포인트 구조

🟢 **[G-INR-001]** MVP
시스템은 **MUST** RESTful API 구조를 준수해야 한다
- 기본 URL: `/api/{version}/{resource}`
- 버전 관리: URL 기반 (v4, v5)
- 인증: JWT Bearer Token

🟢 **[G-INR-002]** MVP
시스템은 **MUST** 다음 API 카테고리를 제공해야 한다

| 카테고리 | Prefix | 주요 기능 |
|---------|--------|----------|
| 인증 | `/api/v4/auth` | 로그인, 회원가입, SSO |
| 사용자 | `/api/v4/users` | 사용자 정보, 프로필 |
| 결재 | `/api/v4/approval` | 전자결재, 경비 |
| 업무일지 | `/api/v4/todo` | 업무일지 CRUD, 결재 |
| 게시판 | `/api/v4/board` | 게시글, 댓글 |
| AI | `/api/v4/ai` | AI 캐시, 컨텍스트 |
| 알림 | `/api/v4/notification` | 실시간 알림 |
| 프로젝트 | `/api/v4/projects` | 프로젝트, 간트, WBS |
| 조직 | `/api/v4/organization` | 조직도, 연락처 |
| 캘린더 | `/api/v4/calendar` | 일정, 알람 |
| 파일 | `/api/v4/storage` | 파일 업로드/다운로드 |

### 3.2 응답 포맷

🟢 **[G-INR-010]** MVP
시스템은 **MUST** 표준 JSON 응답 포맷을 준수해야 한다

```json
// 성공 응답
{
  "success": true,
  "message": "메시지",
  "data": { ... }
}

// 에러 응답
{
  "success": false,
  "message": "에러 메시지",
  "errors": { ... }
}

// 페이지네이션
{
  "data": [...],
  "current_page": 1,
  "total": 100,
  "per_page": 15
}
```

---

## 4. 데이터 요구사항 (G-DAR-*)

### 4.1 핵심 데이터 구조

🟢 **[G-DAR-001]** MVP
시스템은 **MUST** 다음 테이블 구조를 관리해야 한다

```yaml
# users 테이블
User:
  id: bigint (PK)
  name: string
  email: string (unique)
  password: string (hashed)
  position_id: bigint (FK)
  is_admin: tinyint
  created_at: datetime
  updated_at: datetime

# todos 테이블
Todo:
  id: bigint (PK)
  user_id: bigint (FK)
  title: date (YYYY-MM-DD)
  morning_data: json
  afternoon_data: json
  overtime_data: json
  is_holiwork: tinyint
  is_overtime: tinyint
  approval_status: tinyint
  expense_data: json
  submitted_at: datetime
  approved_at: datetime

# approvals 테이블
Approval:
  id: bigint (PK)
  approvable_type: string (polymorphic)
  approvable_id: bigint
  order_no: int
  approver_id: bigint (FK)
  approver_snapshot_name: string
  approver_snapshot_position: string
  status: tinyint
  comment: text
  skip_flag: tinyint
  approved_at: datetime
```

🔵 **[G-DAR-002]** Core
시스템은 **SHOULD** AI 관련 데이터를 관리해야 한다

```yaml
# ai_caches 테이블
AiCache:
  id: bigint (PK)
  input_hash: string (unique)
  response: text
  created_at: datetime

# ai_contexts 테이블
AiContext:
  id: bigint (PK)
  user_id: bigint (FK)
  session_id: string
  context: json
  created_at: datetime
```

### 4.2 데이터 검증

🟢 **[G-DAR-003]** MVP
시스템은 **MUST** 다음 검증 규칙을 적용해야 한다
- 이메일 형식 검증
- 비밀번호: 최소 8자
- 결재 상태: 0~3 범위
- 날짜 형식: YYYY-MM-DD

---

## 5. 성능 요구사항 (G-PRR-*)

🟢 **[G-PRR-001]** MVP
시스템은 **MUST** 다음 성능 기준을 충족해야 한다
- API 응답 시간: < 500ms (p95)
- DB 쿼리 시간: < 200ms (p95)
- 페이지네이션: 최대 100건/페이지

🔵 **[G-PRR-002]** Core
시스템은 **SHOULD** 캐싱 전략을 적용해야 한다
- AI 응답 캐싱 (Redis)
- 조직도 캐싱 (1시간)
- 권한 정보 캐싱 (30분)

---

## 6. 보안 요구사항 (G-SER-*)

🟢 **[G-SER-001]** MVP
시스템은 **MUST** JWT 기반 인증을 제공해야 한다
- Access Token 유효기간: 1시간
- Refresh Token 유효기간: 7일

🟢 **[G-SER-002]** MVP
시스템은 **MUST** API 요청 속도 제한(Rate Limiting)을 적용해야 한다
- 기본: 100 req/min
- 로그인: 10 req/min

🔵 **[G-SER-003]** Core
시스템은 **SHOULD** 권한 기반 접근 제어(RBAC)를 제공해야 한다
- 역할별 권한 관리
- 리소스 소유권 확인

---

## 7. 제약 조건 (G-CNR-*)

🟢 **[G-CNR-001]** MVP
시스템은 **MUST** Laravel Framework 구조를 준수해야 한다
- MVC 패턴
- Service Layer 사용
- Repository Pattern 사용 (권장)

🔵 **[G-CNR-002]** Core
시스템은 **SHOULD** PHP 8.1+ 이상을 사용해야 한다

---

## 8. 용어 정의

| 용어 | 정의 |
|------|------|
| 결재라인 (Approval Line) | 조직도 기반으로 자동 생성되는 결재 순서 (팀장 → 본부장 → ...) |
| 작성중 (Draft) | 결재 상태 0: 아직 결재 요청되지 않은 상태 |
| 결재중 (Pending) | 결재 상태 2: 결재 진행 중인 상태 |
| 반려 (Rejected) | 결재 상태 1: 결재가 반려된 상태 |
| 결재완료 (Approved) | 결재 상태 3: 모든 결재가 완료된 상태 |
| 직권 승인 | 관리자가 모든 결재 단계를 건너뛰고 즉시 승인하는 기능 |
| Polymorphic | 단일 테이블이 여러 모델 타입을 참조하는 관계 |
| Qdrant | 벡터 검색을 위한 데이터베이스 |

---

## 요약

| Metric | Value |
|--------|-------|
| Total Requirements | 48 |
| Functional Requirements | 40 |
| Interface Requirements | 3 |
| Data Requirements | 3 |
| Performance Requirements | 2 |
| Security Requirements | 3 |
| AI Compliance Requirements | 1 |
| Constraints | 2 |
| 🟢 MVP | 20 |
| 🔵 Core | 23 |
| 🟡 Product | 5 |
| Overall Confidence | 85.0% |
