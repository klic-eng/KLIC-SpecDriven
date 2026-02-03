# 워크플랫폼 프론트엔드: Implementation Plan & Tasks

---
spec_id: "workplatform-frontend"
phase: "tasks"
version: "1.0.0"
created_at: "2026-01-27 15:30:00"
updated_at: "2026-01-27 15:30:00"

# 자동화용 마일스톤 테이블
milestones:
  - { id: M1, name: Foundation, type: primary, status: pending }
  - { id: M2, name: "UI Components", type: primary, status: pending, depends_on: [M1] }
  - { id: M3, name: "AI Integration", type: primary, status: pending, depends_on: [M2] }
  - { id: M4, name: "Feature Integration", type: secondary, status: pending, depends_on: [M3] }
  - { id: M5, name: Polish, type: optional, status: pending, depends_on: [M4] }

# 자동화용 작업 테이블
tasks:
  # M1: Foundation
  - { id: TASK-001, milestone: M1, reqs: [G-SFR-001, G-SFR-002], ac: [AC-001], status: pending }
  - { id: TASK-002, milestone: M1, reqs: [G-INR-001], ac: [AC-001], status: pending, depends_on: [TASK-001] }
  - { id: TASK-003, milestone: M1, reqs: [G-SFR-001], ac: [AC-001], status: pending, depends_on: [TASK-002] }

  # M2: UI Components
  - { id: TASK-010, milestone: M2, reqs: [G-SFR-010, G-SFR-011], ac: [AC-002], status: pending, depends_on: [TASK-003] }
  - { id: TASK-011, milestone: M2, reqs: [G-SFR-004, G-SFR-006], ac: [AC-003], status: pending, depends_on: [TASK-010] }
  - { id: TASK-012, milestone: M2, reqs: [G-INR-010], ac: [AC-004], status: pending, depends_on: [TASK-011] }
  - { id: TASK-013, milestone: M2, reqs: [G-SFR-009], ac: [AC-005], status: pending, depends_on: [TASK-012] }

  # M3: AI Integration
  - { id: TASK-020, milestone: M3, reqs: [G-SFR-015, G-SFR-016], ac: [AC-006], status: pending, depends_on: [TASK-013] }
  - { id: TASK-021, milestone: M3, reqs: [G-SFR-019], ac: [AC-006], status: pending, depends_on: [TASK-020] }
  - { id: TASK-022, milestone: M3, reqs: [G-SFR-021, G-SFR-022], ac: [AC-007], status: pending, depends_on: [TASK-021] }
  - { id: TASK-023, milestone: M3, reqs: [G-SFR-024], ac: [AC-007], status: pending, depends_on: [TASK-022] }
  - { id: TASK-024, milestone: M3, reqs: [G-SFR-025], ac: [AC-008], status: pending, depends_on: [TASK-023] }

  # M4: Feature Integration
  - { id: TASK-030, milestone: M4, reqs: [G-SFR-012, G-SFR-013], ac: [AC-009], status: pending, depends_on: [TASK-024] }
  - { id: TASK-031, milestone: M4, reqs: [G-DAR-001], ac: [AC-010], status: pending, depends_on: [TASK-030] }
  - { id: TASK-032, milestone: M4, reqs: [G-SFR-003, G-SFR-005], ac: [AC-011], status: pending, depends_on: [TASK-031] }

  # M5: Polish
  - { id: TASK-040, milestone: M5, reqs: [G-PRR-001], ac: [AC-012], status: pending, depends_on: [TASK-032] }
  - { id: TASK-041, milestone: M5, reqs: [G-SER-001], ac: [AC-013], status: pending, depends_on: [TASK-040] }

# 의존성
dependencies:
  specs: ["workplatform-backend"]
  external:
    - { name: "Next.js", version: "13.4+" }
    - { name: "React", version: "18+" }
    - { name: "@google/generative-ai", version: "latest" }
    - { name: "axios", version: "latest" }

# 리스크
risks:
  - { id: RISK-001, impact: high, probability: medium, mitigation: "API 응답 지연 시 로딩 UI 및 타임아웃 처리" }
  - { id: RISK-002, impact: medium, probability: low, mitigation: "AI API 키를 환경 변수로 관리" }
  - { id: RISK-003, impact: medium, probability: medium, mitigation: "캐싱 전략으로 API 호출 최소화" }
  - { id: RISK-004, impact: low, probability: low, mitigation: "브라우저 호환성 테스트" }
---

## 1. Implementation Overview (구현 개요)

### 1.1 목표

워크플랫폼 프론트엔드를 Next.js App Router로 구현하여 엔터프라이즈 워크플레이스를 위한 사용자 경험을 제공합니다.

### 1.2 핵심 가치

- **사용자 인증**: JWT 기반 인증 및 세션 관리
- **AI 챗봇**: Gemini API 기반 스마트 어시스턴트
- **전자결재**: 결재 워크플로우 시각화 및 상호작용
- **지식관리**: 카테고리 기반 게시판 및 검색
- **실시간 알림**: WebSocket 기반 실시간 업데이트

---

## 2. Dependency Tree (의존성 트리)

### 2.1 SPEC 의존성

```mermaid
graph TD
    WP[workplatform-frontend]

    BK[workplatform-backend] --> WP

    classDef current fill:#4ade80,stroke:#166534
    classDef backend fill:#60a5fa,stroke:#1e40af
    class WP current
    class BK backend
```

### 2.2 마일스톤 의존성

```mermaid
graph LR
    M1[M1: Foundation]
    M2[M2: UI Components]
    M3[M3: AI Integration]
    M4[M4: Feature Integration]
    M5[M5: Polish]

    M1 --> M2
    M2 --> M3
    M3 --> M4
    M4 --> M5

    classDef primary fill:#4ade80,stroke:#166534
    classDef secondary fill:#fbbf24,stroke:#b45309
    classDef optional fill:#94a3b8,stroke:#475569
    class M1,M2,M3 primary
    class M4 secondary
    class M5 optional
```

### 2.3 태스크 의존성

```mermaid
graph TD
    T1[TASK-001: Auth Setup]
    T2[TASK-002: Layout]
    T3[TASK-003: User Session]
    T10[TASK-010: Notification]
    T11[TASK-011: Board UI]
    T12[TASK-012: Approval UI]
    T13[TASK-013: Notification Service]
    T20[TASK-020: AI Effects]
    T21[TASK-021: AI Executor]
    T22[TASK-022: AI Prompts]
    T23[TASK-023: AI Preprocessor]
    T24[TASK-025: Gemini API]
    T30[TASK-030: Excel Export]
    T31[TASK-031: Session Cache]
    T32[TASK-032: Knowledge Board]

    T1 --> T2 --> T3
    T3 --> T10 --> T11 --> T12 --> T13
    T13 --> T20 --> T21 --> T22 --> T23 --> T24
    T24 --> T30 --> T31 --> T32
    T32 --> T40[TASK-040: Performance]
    T40 --> T41[TASK-041: Security]

    classDef m1 fill:#4ade80
    classDef m2 fill:#60a5fa
    classDef m3 fill:#fbbf24
    classDef m4 fill:#a78bfa
    classDef m5 fill:#94a3b8
    class T1,T2,T3 m1
    class T10,T11,T12,T13 m2
    class T20,T21,T22,T23,T24 m3
    class T30,T31,T32 m4
    class T40,T41 m5
```

---

## 3. Milestones (마일스톤)

### Milestone 1: Foundation (필수)

**목표**: 프로젝트 초기화 및 핵심 인프라 구축

**구현 항목**:
- [ ] Next.js 프로젝트 초기화 (App Router)
- [ ] 레이아웃 구조 설정
- [ ] 인증 시스템 통합
- [ ] 라우팅 구성

**완료 기준**:
- 기본 빌드 성공
- 인증 플로우 정상 동작
- 메인 레이아웃 렌더링

**품질 게이트**:
- ESLint 경고 0
- TypeScript 타입 체크 통과

---

### Milestone 2: UI Components (필수)

**목표**: 핵심 UI 컴포넌트 구현

**구현 항목**:
- [ ] 알림 컴포넌트
- [ ] 게시판 UI
- [ ] 결재 UI (목록, 상세, 상태)
- [ ] 지식관리 카테고리

**완료 기준**:
- 모든 UI 컴포넌트 렌더링
- 반응형 디자인 적용
- 상태 관리 정상 동작

**품질 게이트**:
- Storybook 컴포넌트 문서화
- 접근성 테스트 통과

**의존성**: Milestone 1 완료 필수

---

### Milestone 3: AI Integration (필수)

**목표**: AI 챗봇 기능 구현

**구현 항목**:
- [ ] AI 시각적 효과 (하이퍼스페이스, 매트릭스, 골든 커서)
- [ ] AI 액션 실행기
- [ ] 프롬프트 생성기
- [ ] 전처리기 및 캐싱
- [ ] Gemini API 연동

**완료 기준**:
- AI 챗봇 정상 동작
- 응답 캐싱 작동
- 효과 애니메이션 적용

**품질 게이트**:
- AI 응답 시간 < 2초
- 캐시 적중률 > 30%

**의존성**: Milestone 2 완료 필수

---

### Milestone 4: Feature Integration (선택)

**목표**: 상위 기능 통합

**구현 항목**:
- [ ] 엑셀 리포트 생성
- [ ] 세션 관리 및 캐싱
- [ ] 지식관리 게시판 연동

**완료 기준**:
- 엑셀 export 정상 동작
- 세션 지속성 확인
- 게시판 CRUD 작동

**품질 게이트**:
- E2E 테스트 통과

**의존성**: Milestone 3 완료 필수

---

### Milestone 5: Polish (선택)

**목표**: 성능 최적화 및 보안 강화

**구현 항목**:
- [ ] 성능 최적화 (코드 분할, 이미지 최적화)
- [ ] 권한 관리 적용
- [ ] 에러 바운더리

**완료 기준**:
- Lighthouse 점수 > 80
- 권한 체크 정상 동작

**품질 게이트**:
- 보안 감사 통과

**의존성**: Milestone 4 완료 필수

---

## 4. Implementation Order (구현 순서)

```
Phase 1: Foundation (Milestone 1)
├── 1.1 프로젝트 초기화
│   ├── Next.js 설치 및 설정
│   ├── TypeScript 설정
│   └── ESLint/Prettier 설정
├── 1.2 레이아웃 구조
│   ├── 루트 레이아웃
│   ├── 헤더/사이드바
│   └── 라우팅 구성
└── 1.3 인증 시스템
    ├── JWT 토큰 관리
    ├── 로그인/로그아웃
    └── 세션 상태 관리

Phase 2: UI Components (Milestone 2)
├── 2.1 알림 시스템
│   ├── 알림 컴포넌트
│   ├── 메뉴 새 데이터 카운트
│   └── 알림 센터
├── 2.2 게시판
│   ├── 게시글 목록
│   ├── 카테고리 관리
│   └── 게시글 상세
├── 2.3 결재 UI
│   ├── 결재 목록 (대기/진행/완료/반려/참조)
│   ├── 결재 상세
│   └── 결재 액션
└── 2.4 지식관리
    ├── 게시판 설정
    ├── 카테고리 CRUD
    └── 게시물 이동

Phase 3: AI Integration (Milestone 3)
├── 3.1 AI 시각적 효과
│   ├── 하이퍼스페이스 효과
│   ├── 매트릭스 효과
│   └── 골든 커서
├── 3.2 AI 코어
│   ├── 액션 실행기
│   ├── 프롬프트 생성기
│   └── 전처리기
└── 3.3 Gemini API
    ├── API 클라이언트
    ├── 스트리밍 응답
    └── 캐싱 레이어

Phase 4: Feature Integration (Milestone 4)
├── 4.1 엑셀 리포트
│   ├── 커버 생성
│   ├── 시트 생성
│   └── 요약 리포트
├── 4.2 세션 관리
│   ├── 세션 저장/로드
│   └── 캐시 관리
└── 4.3 지식관리 연동
    ├── 게시판 CRUD API
    └── 카테고리 정렬

Phase 5: Polish (Milestone 5)
├── 5.1 성능 최적화
│   ├── 코드 분할
│   ├── 이미지 최적화
│   └── lazy loading
└── 5.2 보안
    ├── 권한 훅
    ├── 접근 제어
    └── 에러 바운더리
```

---

## 5. Task List (작업 목록)

### Phase 1: Foundation

- [ ] **TASK-001**: 인증 시스템 초기화
  - 설명: JWT 토큰 관리 및 인증 컨텍스트 설정
  - 관련: G-SFR-001, G-SFR-002
  - AC: AC-001

- [ ] **TASK-002**: 레이아웃 구조 설정
  - 설명: 루트 레이아웃, 헤더, 사이드바, 라우팅 구성
  - 관련: G-INR-001
  - AC: AC-001
  - 선행: TASK-001

- [ ] **TASK-003**: 사용자 세션 관리
  - 설명: subscribeUser, unsubscribeUser 액션 구현
  - 관련: G-SFR-001
  - AC: AC-001
  - 선행: TASK-002

### Phase 2: UI Components

- [ ] **TASK-010**: 알림 시스템 구현
  - 설명: menuNewDataCount, notyNewDataCount, sendNotification
  - 관련: G-SFR-010, G-SFR-011
  - AC: AC-002
  - 선행: TASK-003

- [ ] **TASK-011**: 지식관리 게시판 UI
  - 설명: 카테고리, 게시물 이동, 정렬 기능
  - 관련: G-SFR-004, G-SFR-006
  - AC: AC-003
  - 선행: TASK-010

- [ ] **TASK-012**: 결재 UI 구현
  - 설명: 결재 목록(대기/진행/완료/반려/참조), 상세 페이지
  - 관련: G-INR-010
  - AC: AC-004
  - 선행: TASK-011

- [ ] **TASK-013**: 알림 서비스 연동
  - 설명: sendNotification 함수 구현
  - 관련: G-SFR-009
  - AC: AC-005
  - 선행: TASK-012

### Phase 3: AI Integration

- [ ] **TASK-020**: AI 시각적 효과
  - 설명: startHyperSpaceEffect, stopHyperSpaceEffect, destroyMatrixEffect
  - 관련: G-SFR-015, G-SFR-016
  - AC: AC-006
  - 선행: TASK-013

- [ ] **TASK-021**: AI 액션 실행기
  - 설명: executeAIResponse, toggleGoldenCursor, destroyGoldenCursor
  - 관련: G-SFR-019
  - AC: AC-006
  - 선행: TASK-020

- [ ] **TASK-022**: AI 프롬프트 생성기
  - 설명: createUnifiedPrompt, createActionPrompt, createEmailPrompt
  - 관련: G-SFR-021, G-SFR-022
  - AC: AC-007
  - 선행: TASK-021

- [ ] **TASK-023**: AI 전처리기
  - 설명: preProcess, mapTextFormatToAction, checkCache, recordCacheHit
  - 관련: G-SFR-024
  - AC: AC-007
  - 선행: TASK-022

- [ ] **TASK-024**: Gemini API 연동
  - 설명: sendMessageToAI, createUnifiedSystemPrompt
  - 관련: G-SFR-025
  - AC: AC-008
  - 선행: TASK-023

### Phase 4: Feature Integration

- [ ] **TASK-030**: 엑셀 리포트 생성
  - 설명: createCover, createSheet, createSummary
  - 관련: G-SFR-012, G-SFR-013
  - AC: AC-009
  - 선행: TASK-024

- [ ] **TASK-031**: 세션 캐시 관리
  - 설명: loadSession, saveToCache
  - 관련: G-DAR-001
  - AC: AC-010
  - 선행: TASK-030

- [ ] **TASK-032**: 지식관리 게시판 연동
  - 설명: updateBoardSetup, updateCategory, movePosts, realignCategories
  - 관련: G-SFR-003, G-SFR-005
  - AC: AC-011
  - 선행: TASK-031

### Phase 5: Polish

- [ ] **TASK-040**: 성능 최적화
  - 설명: 캐시 조회 < 100ms, 페이지 로딩 < 2s
  - 관련: G-PRR-001
  - AC: AC-012
  - 선행: TASK-032

- [ ] **TASK-041**: 보안 적용
  - 설명: usePermission 훅 구현
  - 관련: G-SER-001
  - AC: AC-013
  - 선행: TASK-040

---

## 6. Technical Approach (기술적 접근)

### 6.1 아키텍처 설계

```
┌─────────────────────────────────────────┐
│           Next.js App Router             │
│  ┌─────────────────────────────────────┐ │
│  │        Server Components            │ │
│  │  ┌──────────┬──────────┬──────────┐ │ │
│  │  │  Pages   │ Layouts  │ Loading  │ │ │
│  │  └──────────┴──────────┴──────────┘ │ │
│  └─────────────────────────────────────┘ │
│                    │                      │
│  ┌─────────────────────────────────────┐ │
│  │       Client Components             │ │
│  │  ┌──────────┬──────────┬──────────┐ │ │
│  │  │   UI     │ Effects  │ Actions  │ │ │
│  │  └──────────┴──────────┴──────────┘ │ │
│  └─────────────────────────────────────┘ │
└─────────────────────────────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────┐
│            Service Layer                 │
│  ┌──────────┬──────────┬──────────┐     │
│  │  Auth    │    AI    │ Notification│   │
│  └──────────┴──────────┴──────────┘     │
└─────────────────────────────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────┐
│          Backend API                     │
│       workplatform-backend               │
└─────────────────────────────────────────┘
```

### 6.2 핵심 컴포넌트

```typescript
// 인증 컨텍스트
interface AuthContext {
  user: User | null;
  token: string | null;
  login: (credentials) => Promise<void>;
  logout: () => void;
  subscribeUser: () => void;
  unsubscribeUser: () => void;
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
  executeAIResponse: (action: AIAction) => Promise<void>;
}

// 알림 상태
interface NotificationState {
  menuNewDataCount: Record<string, number>;
  notyNewDataCount: number;
  sendNotification: (notification: Notification) => void;
}
```

### 6.3 디렉토리 구조

```
app/
├── (main)/
│   ├── layout.js          # 루트 레이아웃
│   ├── page.js            # 대시보드
│   ├── approval/          # 결재 페이지
│   │   ├── (status)/      # 상태별 그룹
│   │   └── [id]/          # 상세 페이지
│   ├── knowledge/         # 지식관리
│   └── components/
│       ├── layout/
│       │   └── actions/   # layout 액션
│       └── AIChatbot/     # AI 챗봇 컴포넌트
├── api/                   # API 라우트
│   └── xlsx/              # 엑셀 생성 API
└── lib/
    └── api/
        └── gemini.js      # Gemini API 클라이언트

hooks/
├── useAiIndexing.js       # AI 인덱싱 훅
└── usePermission.js       # 권한 훅

components/
└── AIChatbot/
    ├── action-executor.js
    ├── ai-system-prompt.js
    ├── pre-processor.js
    └── text-format-mapper.js
```

---

## 7. Risk Management (리스크 관리)

### 7.1 기술적 리스크

| ID | 리스크 | 확률 | 영향 | 완화 전략 |
|----|--------|------|------|-----------|
| RISK-001 | API 응답 지연 | Medium | High | 로딩 Skeleton, 타임아웃 처리, 재시도 로직 |
| RISK-002 | AI API 키 노출 | Low | Medium | 환경 변수 관리, 서버사이드 프록시 |
| RISK-003 | 캐시 무효화 | Medium | Medium | 캐시 만료 정책, 수동 갱신 기능 |
| RISK-004 | 브라우저 호환성 | Low | Low | Polyfill, Progressive Enhancement |

### 7.2 의존성 리스크

| 의존성 | 리스크 | 완화 전략 |
|--------|--------|-----------|
| workplatform-backend | API 변경 | API 버저닝, Zod 스키마 검증 |
| @google/generative-ai | 서비스 중단 | 폴백 메시지, 에러 바운더리 |
| Next.js 13.4+ | App Router 변경 | 정기 업데이트, 마이그레이션 가이드 |

---

## 8. Testing Strategy (테스트 전략)

### 8.1 단위 테스트

| 컴포넌트 | 테스트 범위 | 우선순위 |
|----------|-------------|----------|
| AI 프롬프트 생성기 | 프롬프트 형식 검증 | High |
| 전처리기 | 캐시 로직, 텍스트 변환 | High |
| 인증 액션 | 토큰 관리, 세션 상태 | High |
| 알림 서비스 | 알림 발송, 카운트 업데이트 | Medium |

### 8.2 통합 테스트

| 시나리오 | 테스트 범위 | 우선순위 |
|----------|-------------|----------|
| 로그인 → 대시보드 | 인증 플로우 | High |
| AI 챗봇 대화 | 프롬프트 → 응답 | High |
| 결재 승인 플로우 | 결재 목록 → 승인 → 완료 | High |
| 엑셀 다운로드 | 데이터 → 엑셀 생성 | Medium |

### 8.3 E2E 테스트

| 시나리오 | 도구 | 우선순위 |
|----------|------|----------|
| 전자결재 워크플로우 | Playwright | High |
| AI 챗봇 상호작용 | Playwright | Medium |
| 게시글 CRUD | Playwright | Medium |

---

## 9. Traceability (추적성)

| Phase | Tasks | Requirements | AC |
|-------|-------|--------------|-----|
| M1 | TASK-001, TASK-002, TASK-003 | G-SFR-001, G-SFR-002, G-INR-001 | AC-001 |
| M2 | TASK-010, TASK-011, TASK-012, TASK-013 | G-SFR-004, G-SFR-006, G-SFR-009, G-SFR-010, G-SFR-011, G-INR-010 | AC-002, AC-003, AC-004, AC-005 |
| M3 | TASK-020, TASK-021, TASK-022, TASK-023, TASK-024 | G-SFR-015, G-SFR-016, G-SFR-019, G-SFR-021, G-SFR-022, G-SFR-024, G-SFR-025 | AC-006, AC-007, AC-008 |
| M4 | TASK-030, TASK-031, TASK-032 | G-SFR-003, G-SFR-005, G-SFR-012, G-SFR-013, G-DAR-001 | AC-009, AC-010, AC-011 |
| M5 | TASK-040, TASK-041 | G-PRR-001, G-SER-001 | AC-012, AC-013 |

---

## Appendix: Acceptance Criteria (수락 기준)

### AC-001: 인증 및 레이아웃
- [ ] 로그인 시 JWT 토큰 저장 및 자동 갱신
- [ ] 로그아웃 시 토큰 삭제 및 상태 초기화
- [ ] 레이아웃 헤더에 사용자 정보 표시
- [ ] 라우팅 변경 시 페이지 전환 정상

### AC-002: 알림 시스템
- [ ] 메뉴별 새 데이터 수 실시간 업데이트
- [ ] 알림 센터에서 알림 목록 표시
- [ ] 알림 클릭 시 읽음 상태 변경
- [ ] 알림 발송 시 실시간 표시

### AC-003: 지식관리 게시판
- [ ] 카테고리 생성/수정/삭제
- [ ] 게시물 카테고리 이동
- [ ] 카테고리 순서 변경 (드래그앤드롭)
- [ ] 게시판 설정 저장

### AC-004: 결재 UI
- [ ] 결재 상태별 목록 필터링
- [ ] 결재 상세 페이지에서 정보 표시
- [ ] 결재 승인/반려 액션
- [ ] 결재 라인 시각화

### AC-005: 알림 서비스
- [ ] sendNotification 함수로 알림 발송
- [ ] 알림 타입별 아이콘/스타일
- [ ] 알림 클릭 시 관련 페이지 이동

### AC-006: AI 시각적 효과
- [ ] 하이퍼스페이스 효과 시작/중지
- [ ] 매트릭스 효과 렌더링 및 정리
- [ ] 골든 커서 토글

### AC-007: AI 코어
- [ ] 통합 프롬프트 생성
- [ ] 액션별 프롬프트 생성
- [ ] 텍스트 포맷 매핑
- [ ] 캐시 체크 및 저장

### AC-008: Gemini API
- [ ] 메시지 전송 및 응답 수신
- [ ] 스트리밍 응답 처리
- [ ] 에러 처리 및 재시도

### AC-009: 엑셀 리포트
- [ ] 커버 시트 생성
- [ ] 데이터 시트 생성
- [ ] 요약 리포트 생성

### AC-010: 세션 캐시
- [ ] 세션 저장/로드
- [ ] 캐시 만료 처리
- [ ] 세션 복구

### AC-011: 지식관리 연동
- [ ] 게시판 설정 API 연동
- [ ] 카테고리 CRUD API 연동
- [ ] 게시물 이동 API 연동

### AC-012: 성능
- [ ] AI 응답 캐시 조회 < 100ms
- [ ] 페이지 로딩 < 2s (p95)
- [ ] Lighthouse 점수 > 80

### AC-013: 보안
- [ ] usePermission 훅으로 권한 체크
- [ ] 미인증 사용자 접근 제한
- [ ] API 키 환경 변수 관리
