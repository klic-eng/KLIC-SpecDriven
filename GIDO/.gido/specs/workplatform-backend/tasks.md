# 워크플랫폼 백엔드: Implementation Plan & Tasks

---
spec_id: "workplatform-backend"
phase: "tasks"
version: "1.0.0"
created_at: "2026-01-27 15:30:00"
updated_at: "2026-01-27 15:30:00"

# 자동화용 마일스톤 테이블
milestones:
  - { id: M1, name: Foundation, type: primary, status: pending }
  - { id: M2, name: "Auth & Users", type: primary, status: pending, depends_on: [M1] }
  - { id: M3, name: "Todo & Approval", type: primary, status: pending, depends_on: [M2] }
  - { id: M4, name: "Board & Knowledge", type: secondary, status: pending, depends_on: [M3] }
  - { id: M5, name: "AI & Notification", type: secondary, status: pending, depends_on: [M4] }
  - { id: M6, name: Integration, type: optional, status: pending, depends_on: [M5] }

# 자동화용 작업 테이블
tasks:
  # M1: Foundation
  - { id: TASK-001, milestone: M1, reqs: [G-CNR-001], ac: [AC-001], status: pending }
  - { id: TASK-002, milestone: M1, reqs: [G-CNR-001], ac: [AC-001], status: pending, depends_on: [TASK-001] }
  - { id: TASK-003, milestone: M1, reqs: [G-INR-001], ac: [AC-002], status: pending, depends_on: [TASK-002] }

  # M2: Auth & Users
  - { id: TASK-010, milestone: M2, reqs: [G-SFR-001], ac: [AC-003], status: pending, depends_on: [TASK-003] }
  - { id: TASK-011, milestone: M2, reqs: [G-SFR-002], ac: [AC-003], status: pending, depends_on: [TASK-010] }
  - { id: TASK-012, milestone: M2, reqs: [G-SFR-003], ac: [AC-004], status: pending, depends_on: [TASK-011] }
  - { id: TASK-013, milestone: M2, reqs: [G-SFR-004, G-SFR-032], ac: [AC-005], status: pending, depends_on: [TASK-012] }

  # M3: Todo & Approval
  - { id: TASK-020, milestone: M3, reqs: [G-SFR-005, G-SFR-006], ac: [AC-006], status: pending, depends_on: [TASK-013] }
  - { id: TASK-021, milestone: M3, reqs: [G-SFR-008], ac: [AC-007], status: pending, depends_on: [TASK-020] }
  - { id: TASK-022, milestone: M3, reqs: [G-SFR-009, G-SFR-013], ac: [AC-008], status: pending, depends_on: [TASK-021] }
  - { id: TASK-023, milestone: M3, reqs: [G-SFR-010], ac: [AC-009], status: pending, depends_on: [TASK-022] }
  - { id: TASK-024, milestone: M3, reqs: [G-SFR-011, G-SFR-012], ac: [AC-010], status: pending, depends_on: [TASK-023] }
  - { id: TASK-025, milestone: M3, reqs: [G-SFR-014, G-SFR-015], ac: [AC-011], status: pending, depends_on: [TASK-024] }

  # M4: Board & Knowledge
  - { id: TASK-030, milestone: M4, reqs: [G-SFR-016], ac: [AC-012], status: pending, depends_on: [TASK-025] }
  - { id: TASK-031, milestone: M4, reqs: [G-SFR-017], ac: [AC-013], status: pending, depends_on: [TASK-030] }
  - { id: TASK-032, milestone: M4, reqs: [G-SFR-018], ac: [AC-014], status: pending, depends_on: [TASK-031] }
  - { id: TASK-033, milestone: M4, reqs: [G-SFR-019], ac: [AC-015], status: pending, depends_on: [TASK-032] }

  # M5: AI & Notification
  - { id: TASK-040, milestone: M5, reqs: [G-SFR-025], ac: [AC-016], status: pending, depends_on: [TASK-033] }
  - { id: TASK-041, milestone: M5, reqs: [G-SFR-026, G-SFR-027], ac: [AC-017], status: pending, depends_on: [TASK-040] }
  - { id: TASK-042, milestone: M5, reqs: [G-SFR-021, G-DAR-002], ac: [AC-018], status: pending, depends_on: [TASK-041] }
  - { id: TASK-043, milestone: M5, reqs: [G-SFR-022, G-SFR-023], ac: [AC-019], status: pending, depends_on: [TASK-042] }

  # M6: Integration
  - { id: TASK-050, milestone: M6, reqs: [G-SFR-028, G-SFR-029, G-SFR-030], ac: [AC-020], status: pending, depends_on: [TASK-043] }
  - { id: TASK-051, milestone: M6, reqs: [G-SFR-039], ac: [AC-021], status: pending, depends_on: [TASK-050] }
  - { id: TASK-052, milestone: M6, reqs: [G-SER-001, G-SER-002, G-SER-003], ac: [AC-022], status: pending, depends_on: [TASK-051] }
  - { id: TASK-053, milestone: M6, reqs: [G-PRR-001, G-PRR-002], ac: [AC-023], status: pending, depends_on: [TASK-052] }

# 의존성
dependencies:
  specs: []
  external:
    - { name: "laravel/framework", version: "10+" }
    - { name: "php", version: ">=8.1" }
    - { name: "mysql", version: "8.0+" }
    - { name: "redis", version: "7.0+" }

# 리스크
risks:
  - { id: RISK-001, impact: high, probability: medium, mitigation: "DB 쿼리 최적화 및 인덱싱" }
  - { id: RISK-002, impact: medium, probability: low, mitigation: "큐 시스템으로 비동기 처리" }
  - { id: RISK-003, impact: high, probability: low, mitigation: "결재 데이터 트랜잭션 처리" }
  - { id: RISK-004, impact: medium, probability: medium, mitigation: "AI API 레이트 리밋 및 폴백" }
---

## 1. Implementation Overview (구현 개요)

### 1.1 목표

Laravel 기반 워크플랫폼 백엔드 API를 구현하여 전자결재, 업무일지, 프로젝트 관리, AI 기능의 RESTful API를 제공합니다.

### 1.2 핵심 가치

- **RESTful API**: 표준 HTTP 메서드와 상태 코드
- **전자결재**: 조직도 기반 자동 결재라인 생성
- **업무일지**: 오전/오후/야근 업무 및 경비 처리
- **AI 통합**: 캐싱 및 컨텍스트 관리
- **실시간 알림**: WebSocket 기반 푸시 알림

---

## 2. Dependency Tree (의존성 트리)

### 2.1 SPEC 의존성

```mermaid
graph TD
    WP[workplatform-backend]

    classDef current fill:#4ade80,stroke:#166534
    class WP current
```

### 2.2 마일스톤 의존성

```mermaid
graph LR
    M1[M1: Foundation]
    M2[M2: Auth & Users]
    M3[M3: Todo & Approval]
    M4[M4: Board & Knowledge]
    M5[M5: AI & Notification]
    M6[M6: Integration]

    M1 --> M2
    M2 --> M3
    M3 --> M4
    M4 --> M5
    M5 --> M6

    classDef primary fill:#4ade80,stroke:#166534
    classDef secondary fill:#fbbf24,stroke:#b45309
    classDef optional fill:#94a3b8,stroke:#475569
    class M1,M2,M3 primary
    class M4,M5 secondary
    class M6 optional
```

### 2.3 태스크 의존성

```mermaid
graph TD
    T1[TASK-001: Project Setup]
    T2[TASK-002: Database]
    T3[TASK-003: API Structure]

    T10[TASK-010: Login]
    T11[TASK-011: Register]
    T12[TASK-012: SSO]
    T13[TASK-013: User Profile]

    T20[TASK-020: Todo CRUD]
    T21[TASK-021: Approval Line]
    T22[TASK-022: Approve/Reject]
    T23[TASK-023: Admin Approve]
    T24[TASK-024: Approval List]
    T25[TASK-025: Expense]

    T1 --> T2 --> T3
    T3 --> T10 --> T11 --> T12 --> T13
    T13 --> T20 --> T21 --> T22 --> T23 --> T24 --> T25

    T25 --> T30[TASK-030: Board List]
    T30 --> T31[TASK-031: Board Setup]
    T31 --> T32[TASK-032: Category]
    T32 --> T33[TASK-033: Comment]

    T33 --> T40[TASK-040: Notification Send]
    T40 --> T41[TASK-041: Notification Read]
    T41 --> T42[TASK-042: AI Cache]
    T42 --> T43[TASK-043: AI Context]

    T43 --> T50[TASK-050: Projects]
    T50 --> T51[TASK-051: Storage]
    T51 --> T52[TASK-052: Security]
    T52 --> T53[TASK-053: Performance]

    classDef m1 fill:#4ade80
    classDef m2 fill:#60a5fa
    classDef m3 fill:#fbbf24
    classDef m4 fill:#a78bfa
    classDef m5 fill:#f472b6
    classDef m6 fill:#94a3b8
    class T1,T2,T3 m1
    class T10,T11,T12,T13 m2
    class T20,T21,T22,T23,T24,T25 m3
    class T30,T31,T32,T33 m4
    class T40,T41,T42,T43 m5
    class T50,T51,T52,T53 m6
```

---

## 3. Milestones (마일스톤)

### Milestone 1: Foundation (필수)

**목표**: Laravel 프로젝트 초기화 및 기본 구조 설정

**구현 항목**:
- [ ] Laravel 프로젝트 생성
- [ ] 데이터베이스 마이그레이션
- [ ] API 라우팅 구조
- [ ] 모델/컨트롤러 스켈레톤

**완료 기준**:
- 기본 API 엔드포인트 응답
- DB 연결 정상
- 모델-컨트롤러 구조 완료

**품질 게이트**:
- PHPStan 정적 분석 통과
- Laravel 표준 준수

---

### Milestone 2: Auth & Users (필수)

**목표**: 인증 및 사용자 관리 구현

**구현 항목**:
- [ ] JWT 인증
- [ ] 로그인/회원가입
- [ ] SSO (Mattermost)
- [ ] 사용자 프로필

**완료 기준**:
- 로그인 시 JWT 발급
- 사용자 정보 조회
- SSO 연동 작동

**품질 게이트**:
- 인증 테스트 통과
- 비밀번호 해싱 검증

**의존성**: Milestone 1 완료 필수

---

### Milestone 3: Todo & Approval (필수)

**목표**: 업무일지 및 전자결재 구현

**구현 항목**:
- [ ] 업무일지 CRUD
- [ ] 결재라인 자동 생성
- [ ] 결재 승인/반려
- [ ] 관리자 직권 승인
- [ ] 경비 처리

**완료 기준**:
- 업무일지 작성 및 수정
- 결재 워크플로우 정상
- 경비 데이터 저장

**품질 게이트**:
- 결재 트랜잭션 테스트 통과
- 결재 상태 일관성 검증

**의존성**: Milestone 2 완료 필수

---

### Milestone 4: Board & Knowledge (선택)

**목표**: 게시판 및 지식관리 구현

**구현 항목**:
- [ ] 게시글 목록/상세
- [ ] 게시판 설정
- [ ] 카테고리 관리
- [ ] 댓글 시스템

**완료 기준**:
- 게시글 CRUD 작동
- 카테고리 정렬
- 댓글 및 대댓글

**품질 게이트**:
- 게시판 통합 테스트 통과

**의존성**: Milestone 3 완료 필수

---

### Milestone 5: AI & Notification (선택)

**목표**: AI 기능 및 알림 시스템 구현

**구현 항목**:
- [ ] 알림 발송
- [ ] 알림 조회 및 읽음
- [ ] AI 캐싱
- [ ] AI 컨텍스트

**완료 기준**:
- 실시간 알림 발송
- AI 응답 캐싱
- 대화 컨텍스트 관리

**품질 게이트**:
- 알림 지연 < 1s
- 캐시 적중률 > 30%

**의존성**: Milestone 4 완료 필수

---

### Milestone 6: Integration (선택)

**목표**: 프로젝트 관리, 파일, 보안, 성능

**구현 항목**:
- [ ] 프로젝트/간트/WBS API
- [ ] 파일 업로드/다운로드
- [ ] 보안 (JWT, Rate Limit, RBAC)
- [ ] 성능 최적화 (캐싱)

**완료 기준**:
- 프로젝트 정보 조회
- 파일 저장 정상
- 보안 규칙 적용
- API 응답 < 500ms

**품질 게이트**:
- E2E 테스트 통과
- 로드 테스트 통과

**의존성**: Milestone 5 완료 필수

---

## 4. Implementation Order (구현 순서)

```
Phase 1: Foundation (Milestone 1)
├── 1.1 프로젝트 설정
│   ├── Laravel 설치
│   ├── 환경 설정 (.env)
│   └── 데이터베이스 연결
├── 1.2 데이터베이스 스키마
│   ├── users 마이그레이션
│   ├── todos/approvals 마이그레이션
│   └── AI 테이블 마이그레이션
└── 1.3 API 구조
    ├── 라우팅 (routes/api.php)
    ├── 컨트롤러 스켈레톤
    └── 미들웨어 설정

Phase 2: Auth & Users (Milestone 2)
├── 2.1 JWT 인증
│   ├── 토큰 발급
│   ├── 토큰 검증 미들웨어
│   └── 토큰 갱신
├── 2.2 로그인/회원가입
│   ├── 로그인 API
│   ├── 회원가입 API
│   └── 비밀번호 재설정
├── 2.3 SSO
│   ├── Mattermost SSO
│   └── 사용자 정보 동기화
└── 2.4 사용자 프로필
    ├── 프로필 조회
    ├── 프로필 수정
    └── 권한 관리

Phase 3: Todo & Approval (Milestone 3)
├── 3.1 업무일지 CRUD
│   ├── 목록 조회 (페이지네이션)
│   ├── 상세 조회
│   ├── 등록 (morning/afternoon/overtime 데이터)
│   └── 수정/삭제
├── 3.2 결재라인
│   ├── 조직도 기반 자동 생성
│   ├── 휴직자 스킵
│   └── 결재자 스냅샷
├── 3.3 결재 처리
│   ├── 결재 요청
│   ├── 승인 처리
│   ├── 반려 처리
│   └── 상태 변경 로직
├── 3.4 관리자 직권 승인
│   ├── 전체 승인
│   └── 의견 접두사 추가
└── 3.5 경비 처리
    ├── 경비 데이터 저장
    ├── 유류비
    ├── 개인/법인카드
    └── 전자결재 연동

Phase 4: Board & Knowledge (Milestone 4)
├── 4.1 게시판
│   ├── 게시글 목록
│   ├── 게시글 상세
│   └── 게시글 CRUD
├── 4.2 게시판 설정
│   ├── 설정 저장
│   ├── 권한 관리
│   └── 필드 설정
├── 4.3 카테고리
│   ├── 카테고리 CRUD
│   └── 카테고리 정렬
└── 4.4 댓글
    ├── 댓글 CRUD
    └── 대댓글 지원

Phase 5: AI & Notification (Milestone 5)
├── 5.1 알림 시스템
│   ├── 알림 발송
│   ├── 실시간 알림 (Broadcasting)
│   └── 알림 조회 및 읽음
├── 5.2 AI 캐싱
│   ├── 입력 해싱
│   ├── 캐시 저장/조회
│   └── 캐시 만료
└── 5.3 AI 컨텍스트
    ├── 세션 관리
    ├── 컨텍스트 저장
    └── Qdrant 연동

Phase 6: Integration (Milestone 6)
├── 6.1 프로젝트 관리
│   ├── 프로젝트 API
│   ├── 간트 차트 API
│   └── WBS API
├── 6.2 파일 관리
│   ├── 파일 업로드
│   ├── 파일 다운로드
│   └── 파일 삭제 이벤트
├── 6.3 보안
│   ├── Rate Limiting
│   ├── RBAC 구현
│   └── 입력 검증
└── 6.4 성능
    ├── Redis 캐싱
    ├── 쿼리 최적화
    └── 응답 시간 모니터링
```

---

## 5. Task List (작업 목록)

### Phase 1: Foundation

- [ ] **TASK-001**: Laravel 프로젝트 설정
  - 설명: Laravel 설치, 환경 설정, 데이터베이스 연결
  - 관련: G-CNR-001
  - AC: AC-001

- [ ] **TASK-002**: 데이터베이스 스키마
  - 설명: users, todos, approvals, AI 테이블 마이그레이션
  - 관련: G-CNR-001
  - AC: AC-001
  - 선행: TASK-001

- [ ] **TASK-003**: API 구조 설정
  - 설명: 라우팅, 컨트롤러, 미들웨어 구조
  - 관련: G-INR-001
  - AC: AC-002
  - 선행: TASK-002

### Phase 2: Auth & Users

- [ ] **TASK-010**: 로그인 API
  - 설명: JWT 토큰 발급, 사용자 인증
  - 관련: G-SFR-001
  - AC: AC-003
  - 선행: TASK-003

- [ ] **TASK-011**: 회원가입 API
  - 설명: 사용자 등록, 초기 권한 할당
  - 관련: G-SFR-002
  - AC: AC-003
  - 선행: TASK-010

- [ ] **TASK-012**: SSO 연동
  - 설명: Mattermost SSO, 사용자 정보 동기화
  - 관련: G-SFR-003
  - AC: AC-004
  - 선행: TASK-011

- [ ] **TASK-013**: 사용자 프로필
  - 설명: 프로필 조회, 직급, 권한 정보
  - 관련: G-SFR-004, G-SFR-032
  - AC: AC-005
  - 선행: TASK-012

### Phase 3: Todo & Approval

- [ ] **TASK-020**: 업무일지 CRUD
  - 설명: 목록, 상세, 등록, 수정, 삭제
  - 관련: G-SFR-005, G-SFR-006
  - AC: AC-006
  - 선행: TASK-013

- [ ] **TASK-021**: 결재라인 자동 생성
  - 설명: 조직도 기반 결재 순서, 휴직자 스킵
  - 관련: G-SFR-008
  - AC: AC-007
  - 선행: TASK-020

- [ ] **TASK-022**: 결재 승인/반려
  - 설명: 결재 상태 변경, 다음 결재자 설정
  - 관련: G-SFR-009, G-SFR-013
  - AC: AC-008
  - 선행: TASK-021

- [ ] **TASK-023**: 관리자 직권 승인
  - 설명: 전체 결재자 승인, 즉시 완료
  - 관련: G-SFR-010
  - AC: AC-009
  - 선행: TASK-022

- [ ] **TASK-024**: 결재 목록 API
  - 설명: 상태별(대기/진행/완료/반려/참조) 목록
  - 관련: G-SFR-011, G-SFR-012
  - AC: AC-010
  - 선행: TASK-023

- [ ] **TASK-025**: 경비 처리
  - 설명: 유류비, 개인/법인카드, 식대
  - 관련: G-SFR-014, G-SFR-015
  - AC: AC-011
  - 선행: TASK-024

### Phase 4: Board & Knowledge

- [ ] **TASK-030**: 게시판 목록/상세
  - 설명: 페이지네이션, 카테고리 필터링
  - 관련: G-SFR-016
  - AC: AC-012
  - 선행: TASK-025

- [ ] **TASK-031**: 게시판 설정
  - 설명: 권한, 필드, 템플릿 설정
  - 관련: G-SFR-017
  - AC: AC-013
  - 선행: TASK-030

- [ ] **TASK-032**: 카테고리 관리
  - 설명: 카테고리 CRUD, 정렬
  - 관련: G-SFR-018
  - AC: AC-014
  - 선행: TASK-031

- [ ] **TASK-033**: 댓글 시스템
  - 설명: 댓글, 대댓글, 알림 발송
  - 관련: G-SFR-019
  - AC: AC-015
  - 선행: TASK-032

### Phase 5: AI & Notification

- [ ] **TASK-040**: 알림 발송
  - 설명: 알림 생성, Broadcasting
  - 관련: G-SFR-025
  - AC: AC-016
  - 선행: TASK-033

- [ ] **TASK-041**: 알림 조회 및 읽음
  - 설명: 알림 목록, 읽음 상태 변경
  - 관련: G-SFR-026, G-SFR-027
  - AC: AC-017
  - 선행: TASK-040

- [ ] **TASK-042**: AI 캐싱
  - 설명: 입력 해싱, 캐시 저장/조회
  - 관련: G-SFR-021, G-DAR-002
  - AC: AC-018
  - 선행: TASK-041

- [ ] **TASK-043**: AI 컨텍스트
  - 설명: 세션 관리, 컨텍스트 저장, Qdrant
  - 관련: G-SFR-022, G-SFR-023
  - AC: AC-019
  - 선행: TASK-042

### Phase 6: Integration

- [ ] **TASK-050**: 프로젝트 관리 API
  - 설명: 프로젝트, 간트, WBS
  - 관련: G-SFR-028, G-SFR-029, G-SFR-030
  - AC: AC-020
  - 선행: TASK-043

- [ ] **TASK-051**: 파일 관리
  - 설명: 업로드, 다운로드, 삭제 이벤트
  - 관련: G-SFR-039, G-SFR-040
  - AC: AC-021
  - 선행: TASK-050

- [ ] **TASK-052**: 보안 적용
  - 설명: JWT, Rate Limit, RBAC
  - 관련: G-SER-001, G-SER-002, G-SER-003
  - AC: AC-022
  - 선행: TASK-051

- [ ] **TASK-053**: 성능 최적화
  - 설명: 캐싱, 쿼리 최적화
  - 관련: G-PRR-001, G-PRR-002
  - AC: AC-023
  - 선행: TASK-052

---

## 6. Technical Approach (기술적 접근)

### 6.1 아키텍처 설계

```
┌─────────────────────────────────────────┐
│           Laravel Application            │
│  ┌─────────────────────────────────────┐ │
│  │        Routes (api.php)             │ │
│  │  /api/v4/{resource}                 │ │
│  └─────────────────────────────────────┘ │
│                    │                      │
│  ┌─────────────────────────────────────┐ │
│  │        Middleware Layer             │ │
│  │  ┌──────────┬──────────┬──────────┐ │ │
│  │  │   Auth   │ RateLimit│  RBAC    │ │ │
│  │  └──────────┴──────────┴──────────┘ │ │
│  └─────────────────────────────────────┘ │
│                    │                      │
│  ┌─────────────────────────────────────┐ │
│  │       Controller Layer              │ │
│  │  AuthController | TodoController   │ │
│  └─────────────────────────────────────┘ │
│                    │                      │
│  ┌─────────────────────────────────────┐ │
│  │        Service Layer                │ │
│  │  ┌──────────┬──────────┬──────────┐ │ │
│  │  │Approval  │  AI      │Notify    │ │ │
│  │  │Service   │Service   │Service   │ │ │
│  │  └──────────┴──────────┴──────────┘ │ │
│  └─────────────────────────────────────┘ │
│                    │                      │
│  ┌─────────────────────────────────────┐ │
│  │           Model Layer               │ │
│  │  User | Todo | Approval | AiCache  │ │
│  └─────────────────────────────────────┘ │
└─────────────────────────────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────┐
│            Data Layer                    │
│  ┌──────────┬──────────┬──────────┐     │
│  │  MySQL   │  Redis   │  Qdrant  │     │
│  └──────────┴──────────┴──────────┘     │
└─────────────────────────────────────────┘
```

### 6.2 핵심 컴포넌트

```php
// ApprovalService.php
class ApprovalService
{
    public function createApprovalLine(Todo $todo): Collection
    {
        // 조직도 기반 결재라인 자동 생성
        // 휴직자 스킵
        // 결재자 스냅샷 저장
    }

    public function approve(Approval $approval, string $comment): bool
    {
        // 현재 결재자 승인
        // 다음 결재자 상태 변경
        // 마지막 결재자인 경우 완료 처리
    }
}

// AiCacheService.php
class AiCacheService
{
    public function getCachedResponse(string $input): ?string
    {
        $hash = hash('sha256', $input);
        return Cache::get("ai:{$hash}");
    }

    public function saveCachedResponse(string $input, string $response): void
    {
        $hash = hash('sha256', $input);
        Cache::put("ai:{$hash}", $response, now()->addDays(7));
    }
}
```

### 6.3 디렉토리 구조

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
│   │       │   ├── ExpenseController.php
│   │       │   └── ...
│   │       ├── TodoController.php
│   │       ├── BoardController.php
│   │       └── AI/
│   │           ├── AiCacheController.php
│   │           └── AiContextController.php
│   └── Middleware/
│       ├── JwtAuthenticate.php
│       ├── RateLimit.php
│       └── CheckPermission.php
├── Models/
│   ├── User.php
│   ├── Todo.php
│   ├── Approval.php
│   └── AiCache.php
├── Services/
│   ├── ApprovalLineService.php
│   ├── AiCacheService.php
│   └── NotificationService.php
└── Events/
    ├── TodoSubmitted.php
    └── ApprovalCompleted.php

routes/
└── api/
    ├── auth.php
    ├── todo.php
    ├── approval.php
    └── ai.php

database/
└── migrations/
    ├── create_users_table.php
    ├── create_todos_table.php
    ├── create_approvals_table.php
    └── create_ai_caches_table.php
```

---

## 7. Risk Management (리스크 관리)

### 7.1 기술적 리스크

| ID | 리스크 | 확률 | 영향 | 완화 전략 |
|----|--------|------|------|-----------|
| RISK-001 | DB 쿼리 성능 | Medium | High | 인덱싱, 쿼리 최적화, 페이지네이션 |
| RISK-002 | 결재 트랜잭션 | Low | Medium | DB 트랜잭션, 롤백 처리 |
| RISK-003 | 큐 처리 실패 | Medium | Medium | 재시도 로직, 데드레터 큐 |
| RISK-004 | AI API 레이트 리밋 | Medium | Medium | 캐싱, 폴백 메시지 |

### 7.2 의존성 리스크

| 의존성 | 리스크 | 완화 전략 |
|--------|--------|-----------|
| MySQL | 연결 실패 | 커넥션 풀, 재시도 |
| Redis | 캐시 실패 | 폴백 to DB |
| Qdrant | 벡터 검색 실패 | 키워드 검색 폴백 |

---

## 8. Testing Strategy (테스트 전략)

### 8.1 단위 테스트

| 컴포넌트 | 테스트 범위 | 우선순위 |
|----------|-------------|----------|
| ApprovalService | 결재라인 생성, 승인/반려 로직 | High |
| AiCacheService | 캐시 저장/조회, 해싱 | High |
| TodoController | CRUD, 검증 | Medium |

### 8.2 통합 테스트

| 시나리오 | 테스트 범위 | 우선순위 |
|----------|-------------|----------|
| 업무일지 결재 플로우 | 작성 → 요청 → 승인 → 완료 | High |
| 결재 반려 플로우 | 반려 → 수정 → 재요청 | High |
| 경비 처리 | 경비 데이터 → 전자결재 연동 | Medium |

### 8.3 API 테스트

| 엔드포인트 | 테스트 케이스 | 우선순위 |
|-----------|--------------|----------|
| POST /api/v4/auth/login | 유효/무효 자격증명 | High |
| POST /api/v4/todo | CRUD 작업 | High |
| POST /api/v4/todo/{id}/submit | 결재 요청 | High |
| POST /api/v4/todo/{id}/approve | 승인/반려 | High |

---

## 9. Traceability (추적성)

| Phase | Tasks | Requirements | AC |
|-------|-------|--------------|-----|
| M1 | TASK-001, TASK-002, TASK-003 | G-CNR-001, G-INR-001 | AC-001, AC-002 |
| M2 | TASK-010, TASK-011, TASK-012, TASK-013 | G-SFR-001, G-SFR-002, G-SFR-003, G-SFR-004, G-SFR-032 | AC-003, AC-004, AC-005 |
| M3 | TASK-020, TASK-021, TASK-022, TASK-023, TASK-024, TASK-025 | G-SFR-005, G-SFR-006, G-SFR-008, G-SFR-009, G-SFR-010, G-SFR-011, G-SFR-012, G-SFR-013, G-SFR-014, G-SFR-015 | AC-006, AC-007, AC-008, AC-009, AC-010, AC-011 |
| M4 | TASK-030, TASK-031, TASK-032, TASK-033 | G-SFR-016, G-SFR-017, G-SFR-018, G-SFR-019 | AC-012, AC-013, AC-014, AC-015 |
| M5 | TASK-040, TASK-041, TASK-042, TASK-043 | G-SFR-021, G-SFR-022, G-SFR-023, G-SFR-025, G-SFR-026, G-SFR-027, G-DAR-002 | AC-016, AC-017, AC-018, AC-019 |
| M6 | TASK-050, TASK-051, TASK-052, TASK-053 | G-SFR-028, G-SFR-029, G-SFR-030, G-SFR-039, G-SFR-040, G-SER-001, G-SER-002, G-SER-003, G-PRR-001, G-PRR-002 | AC-020, AC-021, AC-022, AC-023 |

---

## Appendix: Acceptance Criteria (수락 기준)

### AC-001: 프로젝트 설정
- [ ] Laravel 10+ 설치
- [ ] .env 설정 완료
- [ ] MySQL 연결 정상
- [ ] Redis 연결 정상

### AC-002: API 구조
- [ ] /api/v4 프리픽스 설정
- [ ] 컨트롤러-모델 구조 완료
- [ ] 미들웨어 체인 설정

### AC-003: 인증
- [ ] 로그인 시 JWT 발급
- [ ] 회원가입 시 사용자 저장
- [ ] 비밀번호 bcrypt 해싱

### AC-004: SSO
- [ ] Mattermost SSO 연동
- [ ] 사용자 정보 동기화

### AC-005: 사용자 정보
- [ ] 프로필 조회 API
- [ ] 직급 정보 포함

### AC-006: 업무일지 CRUD
- [ ] 목록 페이지네이션 (15개/페이지)
- [ ] morning/afternoon/overtime JSON 저장
- [ ] 작성중 상태만 수정/삭제 가능

### AC-007: 결재라인 생성
- [ ] 조직도 기반 자동 생성
- [ ] 휴직자 skip_flag = 1
- [ ] 첫 결재자 status = 2 (결재중)

### AC-008: 결재 승인/반려
- [ ] 승인 시 다음 결재자 상태 변경
- [ ] 마지막 결재자 승인 시 approval_status = 3
- [ ] 반려 시 이후 모든 결재자 반려

### AC-009: 직권 승인
- [ ] 관리자만 사용 가능
- [ ] 모든 결재자 승인 처리
- [ ] 의견에 "[관리자 직권 승인]" 접두사

### AC-010: 결재 목록
- [ ] 상태별 필터링
- [ ] 페이지네이션

### AC-011: 경비 처리
- [ ] fuel, personalCard, corporateCard JSON 저장
- [ ] ApprovalExpense 테이블 연동

### AC-012: 게시판 목록
- [ ] 페이지네이션
- [ ] 카테고리 필터링

### AC-013: 게시판 설정
- [ ] 설정 저장/조회
- [ ] 권한 관리

### AC-014: 카테고리
- [ ] CRUD 작동
- [ ] 정렬 (order_no)

### AC-015: 댓글
- [ ] 댓글 CRUD
- [ ] 대댓글 지원 (parent_id)

### AC-016: 알림 발송
- [ ] Broadcasting으로 실시간 전송

### AC-017: 알림 조회
- [ ] 읽음/읽지 않음 상태
- [ ] 알림 읽기 시 상태 변경

### AC-018: AI 캐싱
- [ ] 입력 해싱 (SHA256)
- [ ] Redis 저장 (7일 TTL)

### AC-019: AI 컨텍스트
- [ ] 세션 ID로 컨텍스트 관리
- [ ] Qdrant 벡터 검색 연동

### AC-020: 프로젝트 관리
- [ ] 프로젝트 목록 API
- [ ] 간트 차트 데이터
- [ ] WBS 계층 구조

### AC-021: 파일 관리
- [ ] 업로드 시 파일 경로 반환
- [ ] 삭제 시 FileDelete 이벤트 발송

### AC-022: 보안
- [ ] JWT Access Token 1시간
- [ ] Rate Limit: 100 req/min
- [ ] RBAC 권한 체크

### AC-023: 성능
- [ ] API 응답 < 500ms (p95)
- [ ] DB 쿼리 < 200ms (p95)
- [ ] AI 응답 캐싱
- [ ] 조직도 캐싱 (1시간)
