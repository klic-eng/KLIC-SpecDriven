# 워크플랫폼 프론트엔드

---
spec_id: "workplatform-frontend"
version: "1.0.0"
title: "워크플랫폼 프론트엔드"
title_en: "Workplatform Frontend"
status: draft
priority: high
tier: mvp
created_at: "2026-01-27 14:26:56"
updated_at: "2026-01-27 15:00:00"

# 자동화용 요구사항 테이블
requirements:
  functional:
    # 사용자 관리 (2)
    - { id: G-SFR-001, tier: mvp, priority: MUST, status: pending }
    - { id: G-SFR-002, tier: mvp, priority: MUST, status: pending }
    # 지식관리 (6)
    - { id: G-SFR-003, tier: core, priority: SHOULD, status: pending }
    - { id: G-SFR-004, tier: core, priority: MUST, status: pending }
    - { id: G-SFR-005, tier: core, priority: SHOULD, status: pending }
    - { id: G-SFR-006, tier: mvp, priority: MUST, status: pending }
    - { id: G-SFR-007, tier: core, priority: SHOULD, status: pending }
    - { id: G-SFR-008, tier: product, priority: MAY, status: pending }
    # 알림 시스템 (3)
    - { id: G-SFR-009, tier: core, priority: MUST, status: pending }
    - { id: G-SFR-010, tier: mvp, priority: MUST, status: pending }
    - { id: G-SFR-011, tier: core, priority: SHOULD, status: pending }
    # 엑셀 생성 (3)
    - { id: G-SFR-012, tier: core, priority: SHOULD, status: pending }
    - { id: G-SFR-013, tier: core, priority: SHOULD, status: pending }
    - { id: G-SFR-014, tier: product, priority: MAY, status: pending }
    # AI 챗봇 (12)
    - { id: G-SFR-015, tier: mvp, priority: MUST, status: pending }
    - { id: G-SFR-016, tier: mvp, priority: MUST, status: pending }
    - { id: G-SFR-017, tier: core, priority: SHOULD, status: pending }
    - { id: G-SFR-018, tier: core, priority: SHOULD, status: pending }
    - { id: G-SFR-019, tier: mvp, priority: MUST, status: pending }
    - { id: G-SFR-020, tier: core, priority: SHOULD, status: pending }
    - { id: G-SFR-021, tier: mvp, priority: MUST, status: pending }
    - { id: G-SFR-022, tier: core, priority: MUST, status: pending }
    - { id: G-SFR-023, tier: product, priority: MAY, status: pending }
    - { id: G-SFR-024, tier: core, priority: SHOULD, status: pending }
    - { id: G-SFR-025, tier: mvp, priority: MUST, status: pending }
    - { id: G-SFR-026, tier: core, priority: SHOULD, status: pending }
  interface:
    - { id: G-INR-001, tier: mvp, priority: MUST, status: pending }
    - { id: G-INR-002, tier: core, priority: SHOULD, status: pending }
  data:
    - { id: G-DAR-001, tier: mvp, priority: MUST, status: pending }
    - { id: G-DAR-002, tier: core, priority: SHOULD, status: pending }
  performance:
    - { id: G-PRR-001, tier: mvp, priority: MUST, status: pending }
    - { id: G-PRR-002, tier: core, priority: SHOULD, status: pending }
  security:
    - { id: G-SER-001, tier: mvp, priority: MUST, status: pending }
  ai_compliance:
    - { id: G-AIC-001, tier: mvp, priority: MUST, status: pending }

# 메타데이터
tags: ["nextjs", "javascript", "ai-chatbot", "knowledge-management", "approval-system"]
estimation:
  complexity: "high"
  scope: "large"
quality_gates:
  test_coverage: 70
  lint_pass: true
related_files:
  - "backup/.workplatform-frontend-rv19/app/"
dependencies:
  - "next"
  - "react"
  - "axios"
  - "@google/generative-ai"
---

## 1. 개요

### 1.1 배경

553개 소스 파일에서 역공학으로 자동 생성된 스펙입니다. 이 프로젝트는 Next.js 기반의 엔터프라이즈 워크플랫폼 프론트엔드로, 결재 시스템, 지식 관리, AI 챗봇, 알림 시스템 등의 기능을 제공합니다.

### 1.2 목표

- 사용자 인증 및 세션 관리 제공
- 전자결재 워크플로우 지원 (대기, 진행, 완료, 반려, 참조 등)
- 지식관리 게시판 기능 (카테고리, 게시물 이동, 정렬)
- AI 챗봇 통합 (Gemini API 기반)
- 실시간 알림 시스템
- 엑셀 리포트 생성

### 1.3 기술 스택

- **Language**: JavaScript, JSX
- **Framework**: Next.js (App Router), React
- **AI API**: Google Gemini
- **State Management**: React Hooks, Context API
- **Styling**: CSS Modules, Tailwind CSS (추정)

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 사용자 관리

🟢 **[G-SFR-001]** MVP
WHEN 사용자가 로그인하면
THE SYSTEM SHALL `subscribeUser`를 통해 사용자 세션을 구독하고 상태를 반환해야 한다 (**MUST**)

> Source: `app/(main)/components/layout/actions/index.js`

🟢 **[G-SFR-002]** MVP
WHEN 사용자가 로그아웃하면
THE SYSTEM SHALL `unsubscribeUser`를 통해 세션 구독을 해제하고 상태를 반환해야 한다 (**MUST**)

> Source: `app/(main)/components/layout/actions/index.js`

### 2.2 지식관리

🔵 **[G-SFR-003]** Core
WHEN 관리자가 게시판 설정을 변경하면
THE SYSTEM SHOULD `updateBoardSetup`를 통해 게시판 설정을 갱신해야 한다 (**SHOULD**)

> Source: `app/(main)/knowledge/actions/index.js`

🟢 **[G-SFR-004]** MVP
WHEN 사용자가 새 카테고리를 생성하면
THE SYSTEM SHALL `createCategory`를 통해 새 카테고리 리소스를 생성해야 한다 (**MUST**)

> Source: `app/(main)/knowledge/actions/index.js`

🔵 **[G-SFR-005]** Core
WHEN 사용자가 카테고리 정보를 수정하면
THE SYSTEM SHOULD `updateCategory`를 통해 카테고리 항목을 갱신해야 한다 (**SHOULD**)

> Source: `app/(main)/knowledge/actions/index.js`

🟢 **[G-SFR-006]** MVP
WHEN 사용자가 게시물을 이동시키면
THE SYSTEM SHALL `movePosts`를 통해 게시물을 이동시키고 상태를 반환해야 한다 (**MUST**)

> Source: `app/(main)/knowledge/actions/index.js`

🔵 **[G-SFR-007]** Core
WHEN 관리자가 카테고리 정렬을 변경하면
THE SYSTEM SHOULD `realignCategories`를 통해 카테고리 순서를 재정렬하고 상태를 반환해야 한다 (**SHOULD**)

> Source: `app/(main)/knowledge/actions/index.js`

🟡 **[G-SFR-008]** Product
[Optional] 시스템은 **MAY** 카테고리 삭제 기능을 제공할 수 있다

> Source: `app/(main)/knowledge/actions/index.js`

### 2.3 알림 시스템

🔵 **[G-SFR-009]** Core
WHEN 시스템 이벤트가 발생하면
THE SYSTEM SHALL `sendNotification`를 통해 알림을 전송해야 한다 (**MUST**)

> Source: `app/(main)/notifications/actions/index.js`

🟢 **[G-SFR-010]** MVP
WHEN 사용자가 메뉴에 진입하면
THE SYSTEM SHALL `menuNewDataCount`를 통해 메뉴별 새 데이터 수를 조회하고 반환해야 한다 (**MUST**)

> Source: `app/(main)/notifications/actions/index.js`

🔵 **[G-SFR-011]** Core
WHEN 사용자가 알림 센터를 조회하면
THE SYSTEM SHOULD `notyNewDataCount`를 통해 알림 목록과 새 알림 수를 반환해야 한다 (**SHOULD**)

> Source: `app/(main)/notifications/actions/index.js`

### 2.4 엑셀 리포트 생성

🔵 **[G-SFR-012]** Core
WHEN 사용자가 엑셀 커버 시트를 생성하면
THE SYSTEM SHOULD `createCover`를 통해 엑셀 커버 리소스를 생성해야 한다 (**SHOULD**)

> Source: `app/api/xlsx/sheet/cover.js`

🔵 **[G-SFR-013]** Core
WHEN 사용자가 데이터 시트를 생성하면
THE SYSTEM SHOULD `createSheet`를 통해 엑셀 시트 리소스를 생성해야 한다 (**SHOULD**)

> Source: `app/api/xlsx/sheet/sheet.js`

🟡 **[G-SFR-014]** Product
[Optional] 시스템은 **MAY** 요구사항/작업(WBS) 요약 리포트 생성 기능을 제공할 수 있다

> Source: `app/api/xlsx/sheet/summary/requirements.js`, `app/api/xlsx/sheet/summary/wbs.js`

### 2.5 AI 챗봇

🟢 **[G-SFR-015]** MVP
WHEN AI가 응답을 시작하면
THE SYSTEM SHALL `startHyperSpaceEffect`를 통해 하이퍼스페이스 효과를 시작해야 한다 (**MUST**)

> Source: `components/AIChatbot/action-executor.js`

🟢 **[G-SFR-016]** MVP
WHEN AI 응답이 완료되면
THE SYSTEM SHALL `stopHyperSpaceEffect`를 통해 하이퍼스페이스 효과를 중지해야 한다 (**MUST**)

> Source: `components/AIChatbot/action-executor.js`

🔵 **[G-SFR-017]** Core
WHEN 컴포넌트가 언마운트되면
THE SYSTEM SHOULD `destroyMatrixEffect`를 통해 매트릭스 효과를 정리해야 한다 (**SHOULD**)

> Source: `components/AIChatbot/action-executor.js`

🔵 **[G-SFR-018]** Core
[Cleanup] 시스템은 **SHOULD** `destroyGoldenCursor`를 통해 커서 효과를 정리해야 한다

> Source: `components/AIChatbot/action-executor.js`

🟢 **[G-SFR-019]** MVP
WHEN 사용자가 AI 응답을 실행하면
THE SYSTEM SHALL `executeAIResponse`를 통해 AI 응답 작업을 실행해야 한다 (**MUST**)

> Source: `components/AIChatbot/action-executor.js`

🔵 **[G-SFR-020]** Core
WHEN 사용자가 골든 커서를 토글하면
THE SYSTEM SHOULD `toggleGoldenCursor`를 통해 커서 표시를 전환해야 한다 (**SHOULD**)

> Source: `components/AIChatbot/action-executor.js`

🟢 **[G-SFR-021]** MVP
WHEN AI 챗봇이 초기화되면
THE SYSTEM SHALL `createUnifiedPrompt`를 통해 통합 시스템 프롬프트를 생성해야 한다 (**MUST**)

> Source: `components/AIChatbot/ai-system-prompt.js`

🔵 **[G-SFR-022]** Core
WHEN AI가 특정 액션을 수행해야 하면
THE SYSTEM SHALL `createActionPrompt`를 통해 액션 전용 프롬프트를 생성해야 한다 (**MUST**)

> Source: `components/AIChatbot/ai-system-prompt.js`

🟡 **[G-SFR-023]** Product
[Optional] 시스템은 **MAY** 이메일 생성 프롬프트 기능을 제공할 수 있다

> Source: `components/AIChatbot/ai-system-prompt.js`

🔵 **[G-SFR-024]** Core
WHEN 사용자 입력이 들어오면
THE SYSTEM SHOULD `preProcess`를 통해 텍스트를 전처리하고 상태를 반환해야 한다 (**SHOULD**)

> Source: `components/AIChatbot/pre-processor.js`

🟢 **[G-SFR-025]** MVP
WHEN 사용자가 AI에 메시지를 보내면
THE SYSTEM SHALL `sendMessageToAI`를 통해 Gemini API에 데이터를 전송해야 한다 (**MUST**)

> Source: `lib/api/gemini.js`

🔵 **[G-SFR-026]** Core
WHEN AI 시스템 프롬프트가 필요하면
THE SYSTEM SHOULD `createUnifiedSystemPrompt`를 통해 통합 시스템 프롬프트를 생성해야 한다 (**SHOULD**)

> Source: `lib/api/gemini.js`

---

## 3. 인터페이스 요구사항 (G-INR-*)

### 3.1 API 인터페이스

🟢 **[G-INR-001]** MVP
시스템은 **MUST** 다음 API 엔드포인트를 제공해야 한다
- `POST /api/xlsx/sheet/cover` - 엑셀 커버 생성
- `POST /api/xlsx/sheet/sheet` - 엑셀 시트 생성
- `POST /api/xlsx/sheet/summary/requirements` - 요구사항 요약 생성
- `POST /api/xlsx/sheet/summary/wbs` - WBS 요약 생성

🔵 **[G-INR-002]** Core
시스템은 **SHOULD** PWA 매니페스트 엔드포인트를 제공해야 한다
- `GET /manifest.js` - 웹 앱 매니페스트

> Source: `app/manifest.js`

### 3.2 UI 인터페이스

🟢 **[G-INR-010]** MVP
시스템은 **MUST** 다음 UI 화면을 제공해야 한다
- 결재 대기/진행/완료/반려/참조/보고서 목록
- 결재 상세 조회
- 지식관리 게시판
- AI 챗봇 인터페이스

---

## 4. 데이터 요구사항 (G-DAR-*)

### 4.1 데이터 구조

🟢 **[G-DAR-001]** MVP
시스템은 **MUST** AI 챗봇 세션 데이터를 관리해야 한다

> Source: `components/AIChatbot/ai-data.js` - function `loadSession`

```yaml
# 세션 데이터 구조
Session:
  id: string (unique)
  messages: array
    - role: string (user|assistant|system)
      content: string
      timestamp: datetime
  created_at: datetime
  updated_at: datetime
```

🔵 **[G-DAR-002]** Core
시스템은 **SHOULD** AI 응답 캐시를 관리해야 한다

> Source: `components/AIChatbot/pre-processor.js` - function `saveToCache`

```yaml
# 캐시 데이터 구조
Cache:
  key: string (hashed input)
  response: string
  created_at: datetime
  ttl: number (seconds)
```

### 4.2 데이터 검증

🟢 **[G-DAR-003]** MVP
시스템은 **MUST** 다음 검증 규칙을 적용해야 한다
- 사용자 입력 길이: 1 ~ 10,000자
- 파일 업로드 크기: 최대 10MB
- 카테고리 이름: 1 ~ 100자

---

## 5. 성능 요구사항 (G-PRR-*)

🟢 **[G-PRR-001]** MVP
시스템은 **MUST** 다음 성능 기준을 충족해야 한다
- AI 응답 캐시 조회: < 100ms (p95)
- 페이지 로딩: < 2s (p95)

> Source: `components/AIChatbot/pre-processor.js` - function `checkCache`

🔵 **[G-PRR-002]** Core
시스템은 **SHOULD** 캐시 적중률 기준을 충족해야 한다
- 캐시 적중률: > 30%

> Source: `components/AIChatbot/pre-processor.js` - function `recordCacheHit`

---

## 6. 보안 요구사항 (G-SER-*)

🟢 **[G-SER-001]** MVP
시스템은 **MUST** 권한 관리를 제공해야 한다
- `usePermission` 훅을 통한 권한 체크

> Source: `hooks/usePermission.js`

---

## 7. 제약 조건 (G-CNR-*)

🟢 **[G-CNR-001]** MVP
시스템은 **MUST** Next.js App Router 구조를 준수해야 한다
- app/ 디렉토리 기반 라우팅
- 서버 컴포넌트/클라이언트 컴포넌트 분리

---

## 8. 용어 정의

| 용어 | 정의 |
|------|------|
| 하이퍼스페이스 효과 | AI 응답 생성 중 표시되는 시각적 효과 |
| 골든 커서 | AI 챗봇 인터페이스의 특수 커서 효과 |
| 매트릭스 효과 | AI 챗봇 배경 효과 |
| 전처리 (Pre-process) | AI 전송 전 텍스트 정제 및 캐시 확인 |
| 통합 프롬프트 (Unified Prompt) | 시스템 프롬프트와 사용자 입력을 결합한 전체 프롬프트 |

---

## 요약

| Metric | Value |
|--------|-------|
| Total Requirements | 39 |
| Functional Requirements | 26 |
| Interface Requirements | 3 |
| Data Requirements | 3 |
| Performance Requirements | 2 |
| Security Requirements | 1 |
| AI Compliance Requirements | 1 |
| Constraints | 1 |
| 🟢 MVP | 14 |
| 🔵 Core | 18 |
| 🟡 Product | 7 |
| Overall Confidence | 68.5% |
