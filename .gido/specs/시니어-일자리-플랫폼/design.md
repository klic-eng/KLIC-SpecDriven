---
id: "시니어-일자리-플랫폼-design"
title: "시니어 일자리 플랫폼 설계"
version: "1.0.0"
type: design
status: draft
created: "2026-04-24"
updated: "2026-04-24"
spec_id: "시니어-일자리-플랫폼"
depends: ["시니어-일자리-플랫폼"]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  format: mermaid
tags: [design, architecture, 시니어-일자리-플랫폼]
---

# 시니어 일자리 플랫폼 설계

> 스펙: 시니어-일자리-플랫폼
> 버전: 1.0.0
> 작성일: 2026-04-24

---

## 1. 아키텍처 개요

### 1.1 시스템 컨텍스트

```mermaid
graph LR
    subgraph Mobile["모바일 앱 (시니어)"]
        UI_OLD["초간단 UI\n18px+ 폰트\n하단Tab + FAB"]
    end

    subgraph Web["웹 (가족/부양자)"]
        UI_FAM["가족 대시보드\n활동 요약\n건강/일정 관리"]
    end

    subgraph Backend["백엔드 (Rust/Axum)"]
        API["REST API"]
        AUTH["인증 서비스"]
        JOB["일자리 서비스"]
        AI["AI 도우미\n(External LLM)"]
        FAM["가족 연결 서비스"]
        COMM["커뮤니티 서비스"]
        WELF["복지 서비스"]
    end

    subgraph External["외부 연동"]
        LLM["AI/LLM API\n(Claude/GPT)"]
        SMS["문자발송\n서비스"]
        GOV["정부 API\n( 지자체복지API)"]
    end

    subgraph Data["데이터"]
        PG[(PostgreSQL)]
        RD[(Redis)]
    end

    UI_OLD --> API
    UI_FAM --> API
    API --> AUTH
    API --> JOB
    API --> AI
    API --> FAM
    API --> COMM
    API --> WELF
    AI --> LLM
    JOB --> SMS
    WELF --> GOV
    AUTH --> PG
    JOB --> PG
    FAM --> PG
    COMM --> PG
    WELF --> PG
    AUTH --> RD
    JOB --> RD
    FAM --> RD
```

### 1.2 모놀리식 아키텍처 (초기)

> MVP 단계에서는 모놀리식으로 시작하여 확장이 필요한 경우 MSA로 전환

```mermaid
graph TB
    subgraph Client["클라이언트"]
        MOBILE["모바일 앱\n(React Native\niOS/Android)"]
        WEB["웹\n(React\n가족 View)"]
    end

    subgraph Server["백엔드 (Rust/Axum)"]
        HANDLERS["HTTP Handlers\n(REST API)"]
        SERVICES["Services\n(도메인 로직)"]
        REPOS["Repositories\n(데이터 접근)"]
    end

    subgraph Infra["인프라"]
        PG[(PostgreSQL)]
        RD[(Redis)]
        LLM["AI/LLM API"]
    end

    MOBILE --> HANDLERS
    WEB --> HANDLERS
    HANDLERS --> SERVICES
    SERVICES --> REPOS
    REPOS --> PG
    REPOS --> RD
    SERVICES --> LLM
```

---

## 2. 데이터 모델

### 2.1 ERD

```mermaid
erDiagram
    USER ||--o{ SENIOR_PROFILE : has
    USER ||--o{ FAMILY_PROFILE : has
    USER ||--o{ JOB_APPLICATION : submits
    USER ||--o{ FAMILY_CONNECTION : links
    JOB ||--o{ JOB_APPLICATION : receives
    SENIOR_PROFILE ||--o{ WELLNESS_LOG : has
    SENIOR_PROFILE ||--o{ COMMUNITY_PARTICIPATION : joins
    FAMILY_PROFILE ||--o{ FAMILY_CONNECTION : initiates
    JOB ||--o{ WELLNESS_REMINDER : triggers
    WELFARE_INFO ||--o{ WELFARE_APPLICATION : applies_to

    USER {
        uuid id PK
        string name
        string phone
        date birth_date
        enum user_type "senior|family"
        timestamp created_at
    }

    SENIOR_PROFILE {
        uuid id PK
        uuid user_id FK
        int age
        string health_status
        string address
        json voice_preference
        timestamp last_active
    }

    FAMILY_PROFILE {
        uuid id PK
        uuid user_id FK
        string relation "자녀/형제/기타"
    }

    JOB {
        uuid id PK
        string title
        text description
        string location
        decimal pay_amount
        string pay_unit "일/시간/월"
        timestamp work_date
        int estimated_hours
        json requirements
        enum status "active|closed|filled"
        timestamp created_at
    }

    JOB_APPLICATION {
        uuid id PK
        uuid user_id FK
        uuid job_id FK
        enum status "pending|confirmed|completed|cancelled"
        timestamp applied_at
        timestamp updated_at
    }

    FAMILY_CONNECTION {
        uuid id PK
        uuid senior_user_id FK
        uuid family_user_id FK
        string connection_code UK
        enum status "pending|active|disconnected"
        timestamp created_at
    }

    WELLNESS_LOG {
        uuid id PK
        uuid senior_user_id FK
        timestamp check_in_time
        string health_note
        string mood_status
    }

    COMMUNITY_POST {
        uuid id PK
        uuid author_id FK
        string title
        text content
        enum category "모임|취미|산책|기타"
        timestamp created_at
    }

    COMMUNITY_PARTICIPATION {
        uuid id PK
        uuid user_id FK
        uuid post_id FK
        timestamp joined_at
    }

    WELFARE_INFO {
        uuid id PK
        string title
        text description
        decimal amount
        date apply_deadline
        enum status "active|closed"
        timestamp created_at
    }

    WELFARE_APPLICATION {
        uuid id PK
        uuid user_id FK
        uuid welfare_id FK
        enum status "applied|approved|rejected"
        timestamp applied_at
    }
```

### 2.2 주요 테이블 스키마

```sql
-- 시니어 프로필
CREATE TABLE senior_profiles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    age INTEGER NOT NULL CHECK (age >= 60),
    health_status VARCHAR(50) DEFAULT '양호',
    address VARCHAR(255),
    voice_preference JSONB DEFAULT '{}',
    last_active TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- 일자리
CREATE TABLE jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title VARCHAR(255) NOT NULL,
    description TEXT,
    location VARCHAR(255),
    pay_amount DECIMAL(10, 0) NOT NULL,
    pay_unit VARCHAR(20) NOT NULL CHECK (pay_unit IN ('일', '시간', '월')),
    work_date DATE NOT NULL,
    estimated_hours INTEGER DEFAULT 1,
    requirements JSONB DEFAULT '[]',
    status VARCHAR(20) DEFAULT 'active' CHECK (status IN ('active', 'closed', 'filled')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- 신청
CREATE TABLE job_applications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id),
    job_id UUID NOT NULL REFERENCES jobs(id),
    status VARCHAR(20) DEFAULT 'pending' CHECK (status IN ('pending', 'confirmed', 'completed', 'cancelled')),
    applied_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    UNIQUE(user_id, job_id)
);

-- 가족 연결
CREATE TABLE family_connections (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    senior_user_id UUID NOT NULL REFERENCES users(id),
    family_user_id UUID NOT NULL REFERENCES users(id),
    connection_code VARCHAR(10) UNIQUE NOT NULL,
    status VARCHAR(20) DEFAULT 'pending' CHECK (status IN ('pending', 'active', 'disconnected')),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- 안부 로그
CREATE TABLE wellness_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    senior_user_id UUID NOT NULL REFERENCES users(id),
    check_in_time TIMESTAMP WITH TIME ZONE NOT NULL,
    health_note TEXT,
    mood_status VARCHAR(50)
);

-- 복약 알림
CREATE TABLE wellness_reminders (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    senior_user_id UUID NOT NULL REFERENCES users(id),
    medicine_name VARCHAR(255) NOT NULL,
    reminder_time TIME NOT NULL,
    days_of_week VARCHAR(20)[] DEFAULT '{}',
    is_active BOOLEAN DEFAULT true
);
```

---

## 3. API 설계

### 3.1 REST API 엔드포인트

#### 인증 (Auth)

| 메서드 | 경로 | 설명 | 인증 |
|--------|------|------|------|
| POST | /api/v1/auth/senior/register | 시니어 회원가입 | 아니오 |
| POST | /api/v1/auth/family/register | 가족 회원가입 | 아니오 |
| POST | /api/v1/auth/login | 로그인 | 아니오 |
| POST | /api/v1/auth/otp/send | OTP 전송 | 아니오 |
| POST | /api/v1/auth/otp/verify | OTP 검증 | 아니오 |
| GET | /api/v1/auth/me | 내 정보 조회 | 예 |

#### 일자리 (Jobs)

| 메서드 | 경로 | 설명 | 인증 |
|--------|------|------|------|
| GET | /api/v1/jobs | 일자리 목록 (홈용 3건 + 전체) | 예 |
| GET | /api/v1/jobs/:id | 일자리 상세 | 예 |
| POST | /api/v1/jobs/:id/apply | 일자리 신청 | 예 |
| GET | /api/v1/jobs/applications | 내 신청 목록 | 예 |

#### 가족 연결 (Family)

| 메서드 | 경로 | 설명 | 인증 |
|--------|------|------|------|
| POST | /api/v1/family/connect | 연결 코드 생성 | 예 |
| POST | /api/v1/family/join | 코드 입력으로 연결 | 예 |
| GET | /api/v1/family/dashboard | 가족 대시보드 | 예 |
| POST | /api/v1/family/schedule | 가족이 일정 등록 | 예 |
| POST | /api/v1/family/health | 가족이 건강 상태 등록 | 예 |

#### AI 도우미 (AI)

| 메서드 | 경로 | 설명 | 인증 |
|--------|------|------|------|
| POST | /api/v1/ai/chat | 채팅 메시지 전송 | 예 |
| POST | /api/v1/ai/voice | 음성 STT 요청 | 예 |

#### 커뮤니티 (Community)

| 메서드 | 경로 | 설명 | 인증 |
|--------|------|------|------|
| GET | /api/v1/community/posts | 모임 목록 | 예 |
| GET | /api/v1/community/posts/:id | 모임 상세 | 예 |
| POST | /api/v1/community/posts/:id/join | 모임 참가 | 예 |

#### 복지 (Welfare)

| 메서드 | 경로 | 설명 | 인증 |
|--------|------|------|------|
| GET | /api/v1/welfare/list | 복지 목록 | 예 |
| GET | /api/v1/welfare/eligible | 내게 해당되는 지원금 | 예 |

### 3.2 요청/응답 예시

**POST /api/v1/jobs/apply**

요청:
```json
{
  "job_id": "uuid-here"
}
```

응답 (201 Created):
```json
{
  "id": "uuid-here",
  "job_id": "uuid-here",
  "status": "pending",
  "applied_at": "2026-04-24T17:00:00Z",
  "family_notified": true
}
```

**GET /api/v1/family/dashboard**

응답 (200 OK):
```json
{
  "senior": {
    "name": "김명수",
    "age": 72,
    "health_status": "양호"
  },
  "this_month": {
    "work_days": 5,
    "total_income": 280000
  },
  "recent_activity": {
    "date": "2026-04-24",
    "work": "주민센터급식",
    "check_in": "09:00",
    "check_out": "12:00",
    "wellness_logged": true
  },
  "upcoming_schedule": [
    {
      "date": "2026-04-25",
      "job": "공원환경미화",
      "time": "09:00~12:00"
    }
  ]
}
```

### 3.3 오류 응답

| 상태 | 코드 | 메시지 |
|------|------|--------|
| 400 | VALIDATION_ERROR | 잘못된 입력입니다 |
| 401 | UNAUTHORIZED | 인증이 필요합니다 |
| 403 | FORBIDDEN | 접근 권한이 없습니다 |
| 404 | NOT_FOUND | 정보를 찾을 수 없습니다 |
| 429 | RATE_LIMITED | 너무 많은 요청입니다 |
| 500 | INTERNAL_ERROR | 서버 오류가 발생했습니다 |

---

## 4. UI 설계 (모바일)

### 4.1 화면 구조 (Screen Map)

| # | 화면 ID | 화면명 | 유형 |
|---|---------|--------|------|
| 1 | home | 홈 (시니어) | Dashboard |
| 2 | jobs-list | 일자리 찾기 | List |
| 3 | job-detail | 일자리 상세 | Detail |
| 4 | apply-done | 신청 완료 | Success |
| 5 | ai-helper | AI 도우미 | Chat/Voice |
| 6 | my-page | 마이 (마이페이지) | Profile |
| 7 | family-sync | 가족 연결 | Family |
| 8 | community | 함께하기 (커뮤니티) | List |
| 9 | welfare |복지 알림 | List |
| 10 | settings | 설정 | Settings |

### 4.2 Layout 구조

```mermaid
graph TB
    subgraph App["앱 구조"]
        subgraph Header["헤더 (48px)"]
            LOGO["[로고] 마음+"]
            SETTINGS["⚙️ 설정"]
        end

        subgraph Content["메인 콘텐츠 (scroll)"]
            HOMEPAGE["홈 화면"]
            JOBLIST["일자리 목록"]
            JOBDEE["일자리 상세"]
            AI["AI 도우미"]
            MY["마이페이지"]
        end

        subgraph Nav["하단 내비게이션 (56px)"]
            TABBAR["[홈] [일자리] [AI] [MY]"]
            FAB["🎤 음성 버튼 (64px 원형)"]
        end
    end
```

### 4.3 디자인 시스템

#### 팔레트 (clean-mint)

| 토큰 | HEX | 용도 |
|------|-----|------|
| --color-primary | #0D9488 | CTA, 주요 액센트 |
| --color-primary-hover | #0F766E | Hover 상태 |
| --color-primary-light | #CCFBF1 | 배경 틴트 |
| --color-surface | #FFFFFF | 카드/패널 |
| --color-background | #F8FAFC | 페이지 배경 |
| --color-text | #0F172A | 기본 텍스트 |
| --color-text-secondary | #64748B | 보조 텍스트 |
| --color-border | #E2E8F0 | 테두리 |
| --color-success | #10B981 | 성공/완료 |
| --color-warning | #F59E0B | 경고/주의 |
| --color-error | #EF4444 | 오류 |

#### 타이포그래피

| 역할 | 크기 | weight | line-height |
|------|------|--------|------------|
| headline | 24-28px | 600 | 1.2 |
| body | 18px | 400 | 1.5 |
| caption | 14px | 400 | 1.4 |
| button | 18px | 500 | 1.0 |

#### 스페이싱 (8px 기준)

| 토큰 | 값 |
|------|-----|
| xs | 4px |
| sm | 8px |
| md | 16px |
| lg | 24px |
| xl | 32px |

#### 터치 영역

- 최소: 48px x 48px
- 버튼: 56px 높이
- 음성 버튼: 64px 원형

---

## 5. 시퀀스 다이어그램

### 5.1 일자리 신청 플로우

```mermaid
sequenceDiagram
    participant S as 시니어
    participant App as 모바일 앱
    participant API as REST API
    participant DB as PostgreSQL
    participant SMS as 문자서비스
    participant FAM as 가족

    S->>App: [신청할게요!] 버튼 클릭
    App->>API: POST /jobs/{id}/apply
    API->>DB: INSERT job_application
    DB-->>API: application created
    API->>SMS: 발송 (신청 완료 알림)
    SMS->>FAM: SMS 알림
    API->>DB: INSERT wellness_log (안부)
    DB-->>API: log created
    API-->>App: 201 Created
    App->>App: 신청 완료 화면 표시
```

### 5.2 AI 음성 채팅 플로우

```mermaid
sequenceDiagram
    participant S as 시니어
    participant App as 모바일 앱
    participant API as REST API
    participant STT as STT Service
    participant LLM as AI/LLM API
    participant TTS as TTS Service

    S->>App: 🎤 버튼 길게 누름
    App->>App: 녹음 시작
    S->>App: "올해 정부지원금 얼마나 받아볼 수 있어요?"
    App->>App: 녹음 종료
    App->>API: POST /ai/voice (audio blob)
    API->>STT: Speech to Text
    STT-->>API: "올해 정부지원금..."
    API->>LLM: Chat Completion
    LLM-->>API: "올해 사용 가능한..."
    API->>TTS: Text to Speech
    TTS-->>API: audio
    API-->>App: response + audio
    App->>App: 음성으로 안내
```

### 5.3 가족 연결 플로우

```mermaid
sequenceDiagram
    participant F as 가족
    participant FamApp as 가족 앱
    participant API as REST API
    participant DB as PostgreSQL

    F->>FamApp: "연결 코드 입력" 선택
    FamApp->>API: POST /family/join
    API->>DB: family_connection 검색
    DB-->>API: connection found
    API->>DB: UPDATE status = 'active'
    DB-->>API: updated
    API-->>FamApp: 200 OK
    FamApp->>FamApp: 연결 완료 화면
```

---

## 6. 보안 설계

### 6.1 인증

- 방식: JWT Bearer Token
- 토큰 만료: 24시간 (시니어를 고려하여 긴 만료)
- 갱신: OTP 재발급

### 6.2 권한

| 역할 | 접근 가능 |
|------|----------|
| 시니어 | 자신의 정보, 신청, 안부 |
| 가족 | 연결된 시니어의 활동 요약, 일정/건강 등록 |

### 6.3 프라이버시

- 위치 추적: **불허** (가족도 실시간 위치 불가)
- 건강 정보: 사전 동의 없이는 상세 정보 비공개
- 안부: "퇴근했어요" 등 기본 상태만 공유

---

## 7. 기술 스택

| 계층 | 기술 |
|-------|------|
| **모바일 (시니어)** | React Native (iOS/Android) |
| **웹 (가족)** | React + Vite |
| **백엔드** | Rust + Axum |
| **데이터베이스** | PostgreSQL 15+ |
| **캐시/세션** | Redis 7+ |
| **AI** | Anthropic Claude API 또는 OpenAI GPT |
| **문자발송** | AWS SES 또는 국내 SMS 게이트웨이 |
| **배포** | Docker + Kubernetes (확장 시) |

---

## 8. 추적 가능성

| 요구사항 | 설계 컴포넌트 |
|-------------|------------------|
| G-SFR-AUTH-001 | POST /auth/senior/register |
| G-SFR-JOB-001 | GET /jobs (홈 화면) |
| G-SFR-JOB-004 | POST /jobs/{id}/apply |
| G-SFR-SENIOR-AI-002 | POST /ai/chat |
| G-SFR-FAMILY-003 | GET /family/dashboard |
| G-SIR-SENIOR-UI-004 | TabBar 컴포넌트 |
| G-ACC-VIS-001 | --color-text vs --color-background |
| G-SER-PRIV-001 | 위치 추적 불가 정책 |

---

## 9. 미해결 과제

- [ ] AI/LLM API 연동 방식 확정 (비용 최적화 필요)
- [ ] 정부 지원금 API 연동 가능 여부 확인
- [ ] 복약 알림 Push Notification 방식 확정
- [ ] 오프라인 모드에서 기본 기능 범위 정의

---

## 10. 수정 이력

| 버전 | 날짜 | 작성자 | 변경사항 |
|---------|------|--------|---------|
| 1.0.0 | 2026-04-24 | FDE Agent | Initial design from FDE brainstorm |
