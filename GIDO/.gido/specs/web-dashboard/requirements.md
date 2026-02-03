# Web Dashboard - GIDO 웹 대시보드

---
spec_id: "web-dashboard"
version: "2.0.0"
title: "GIDO 웹 대시보드"
title_en: "GIDO Web Dashboard"
status: draft
priority: high
created_at: "2026-01-25"
updated_at: "2026-01-26"

# 자동화용 요구사항 테이블
requirements:
  functional:
    # 서버 시작/종료
    - { id: G-SFR-WEB-001, tier: MVP, priority: MUST, status: done, desc: "웹 서버 시작 (포트 5555)" }
    - { id: G-SFR-WEB-002, tier: MVP, priority: MUST, status: done, desc: "URL 터미널 표시" }
    - { id: G-SFR-WEB-003, tier: Core, priority: SHOULD, status: done, desc: "--port 옵션" }
    - { id: G-SFR-WEB-004, tier: Core, priority: SHOULD, status: done, desc: "--open 자동 열기" }
    # 대시보드 홈
    - { id: G-SFR-DASH-001, tier: MVP, priority: MUST, status: done, desc: "프로젝트 개요 표시" }
    - { id: G-SFR-DASH-002, tier: MVP, priority: MUST, status: done, desc: "최근 변경 스펙 목록" }
    - { id: G-SFR-DASH-003, tier: Core, priority: SHOULD, status: done, desc: "티어별 분포 차트" }
    - { id: G-SFR-DASH-004, tier: Core, priority: SHOULD, status: done, desc: "카테고리별 분포 차트" }
    # 스펙 목록
    - { id: G-SFR-SPEC-001, tier: MVP, priority: MUST, status: done, desc: "스펙 테이블 표시" }
    - { id: G-SFR-SPEC-002, tier: MVP, priority: MUST, status: done, desc: "스펙 메타정보 표시" }
    - { id: G-SFR-SPEC-003, tier: Core, priority: SHOULD, status: pending, desc: "검색 필터링" }
    - { id: G-SFR-SPEC-004, tier: Core, priority: SHOULD, status: pending, desc: "티어 필터" }
    - { id: G-SFR-SPEC-005, tier: Product, priority: MAY, status: pending, desc: "카드 뷰 전환" }
    # 스펙 상세
    - { id: G-SFR-DETAIL-001, tier: MVP, priority: MUST, status: done, desc: "스펙 상세 페이지" }
    - { id: G-SFR-DETAIL-002, tier: MVP, priority: MUST, status: done, desc: "마크다운 렌더링" }
    - { id: G-SFR-DETAIL-003, tier: MVP, priority: MUST, status: done, desc: "요구사항 ID 하이라이트" }
    - { id: G-SFR-DETAIL-004, tier: Core, priority: SHOULD, status: done, desc: "design/tasks 탭" }
    - { id: G-SFR-DETAIL-005, tier: Core, priority: SHOULD, status: pending, desc: "구현 상태 표시" }
    - { id: G-SFR-DETAIL-006, tier: Product, priority: MAY, status: pending, desc: "코드 위치 링크" }
    # 헌법 준수 현황
    - { id: G-SFR-CONST-001, tier: MVP, priority: MUST, status: done, desc: "전체 헌법 준수율" }
    - { id: G-SFR-CONST-002, tier: MVP, priority: MUST, status: done, desc: "위반 사항 목록" }
    - { id: G-SFR-CONST-003, tier: Core, priority: SHOULD, status: pending, desc: "위반 항목 링크" }
    - { id: G-SFR-CONST-004, tier: Core, priority: SHOULD, status: pending, desc: "헌법 규칙 목록" }
    # 동기화 현황
    - { id: G-SFR-SYNC-001, tier: MVP, priority: MUST, status: done, desc: "전체 동기화율" }
    - { id: G-SFR-SYNC-002, tier: MVP, priority: MUST, status: done, desc: "구현/미구현 목록" }
    - { id: G-SFR-SYNC-003, tier: Core, priority: SHOULD, status: done, desc: "orphan 코드 목록" }
    - { id: G-SFR-SYNC-004, tier: Core, priority: SHOULD, status: pending, desc: "스펙별 동기화 차트" }
    # 실시간 업데이트
    - { id: G-SFR-LIVE-001, tier: Core, priority: SHOULD, status: pending, desc: "파일 변경 시 자동 새로고침" }
    - { id: G-SFR-LIVE-002, tier: Product, priority: MAY, status: pending, desc: "WebSocket 실시간 알림" }
    # 검증 페이지
    - { id: G-SFR-VALID-001, tier: Core, priority: SHOULD, status: done, desc: "EARS 형식 검증" }
    - { id: G-SFR-VALID-002, tier: Core, priority: SHOULD, status: done, desc: "RFC 2119 키워드 통계" }
    - { id: G-SFR-VALID-003, tier: Core, priority: SHOULD, status: done, desc: "에러 위치/수정 제안" }
    - { id: G-SFR-VALID-004, tier: Product, priority: MAY, status: pending, desc: "인라인 검증 오버레이" }
    # Gap 분석
    - { id: G-SFR-GAP-001, tier: Core, priority: SHOULD, status: done, desc: "설계-구현 매치율" }
    - { id: G-SFR-GAP-002, tier: Core, priority: SHOULD, status: done, desc: "스펙별 매치율 차트" }
    - { id: G-SFR-GAP-003, tier: Core, priority: SHOULD, status: done, desc: "요구사항별 구현 매핑" }
    - { id: G-SFR-GAP-004, tier: Product, priority: MAY, status: pending, desc: "누락 코드 자동 생성" }
    # 영향 분석
    - { id: G-SFR-IMPACT-001, tier: Product, priority: MAY, status: done, desc: "영향받는 파일 목록" }
    - { id: G-SFR-IMPACT-002, tier: Product, priority: MAY, status: done, desc: "의존성 Mermaid 그래프" }
    - { id: G-SFR-IMPACT-003, tier: RFP, priority: MAY, status: pending, desc: "영향 범위 시뮬레이션" }
    # 고급 검색
    - { id: G-SFR-SEARCH-001, tier: Core, priority: SHOULD, status: done, desc: "스펙 제목/내용 검색" }
    - { id: G-SFR-SEARCH-002, tier: Core, priority: SHOULD, status: done, desc: "요구사항 ID 검색" }
    - { id: G-SFR-SEARCH-003, tier: Core, priority: SHOULD, status: done, desc: "태그 필터링" }
    - { id: G-SFR-SEARCH-004, tier: Product, priority: MAY, status: pending, desc: "정규식 검색" }
    - { id: G-SFR-SEARCH-005, tier: Product, priority: MAY, status: pending, desc: "코드 위치 이동" }
    # 품질 분석
    - { id: G-SFR-QUAL-001, tier: Core, priority: SHOULD, status: done, desc: "TRUST 5 검증 결과" }
    - { id: G-SFR-QUAL-002, tier: Core, priority: SHOULD, status: done, desc: "레이더 차트 시각화" }
    - { id: G-SFR-QUAL-003, tier: Product, priority: MAY, status: pending, desc: "OWASP Top 10 분석" }
    - { id: G-SFR-QUAL-004, tier: Product, priority: MAY, status: pending, desc: "DDD 사이클 상태" }
    # AI 기본법 준법성
    - { id: G-SFR-COMPLY-001, tier: Product, priority: MAY, status: done, desc: "AI 기본법 준수 현황" }
    - { id: G-SFR-COMPLY-002, tier: Product, priority: MAY, status: done, desc: "PII 검사 결과" }
    - { id: G-SFR-COMPLY-003, tier: Product, priority: MAY, status: done, desc: "딥페이크 위험도" }
    - { id: G-SFR-COMPLY-004, tier: RFP, priority: MAY, status: pending, desc: "AI 위험평가 보고서" }
    # Phase 진행
    - { id: G-SFR-PHASE-001, tier: Core, priority: SHOULD, status: done, desc: "9단계 파이프라인 현황" }
    - { id: G-SFR-PHASE-002, tier: Core, priority: SHOULD, status: done, desc: "단계별 프로그레스 바" }
    - { id: G-SFR-PHASE-003, tier: Product, priority: MAY, status: pending, desc: "단계별 체크리스트" }
    - { id: G-SFR-PHASE-004, tier: Product, priority: MAY, status: pending, desc: "가이드 문서 링크" }
    # 변경 이력
    - { id: G-SFR-DIFF-001, tier: Core, priority: SHOULD, status: done, desc: "Git 기반 변경 이력" }
    - { id: G-SFR-DIFF-002, tier: Core, priority: SHOULD, status: done, desc: "변경 하이라이트" }
    - { id: G-SFR-DIFF-003, tier: Product, priority: MAY, status: pending, desc: "side-by-side 비교" }
    - { id: G-SFR-DIFF-004, tier: Product, priority: MAY, status: pending, desc: "커밋 롤백" }
    # 내보내기
    - { id: G-SFR-EXPORT-001, tier: Core, priority: SHOULD, status: done, desc: "HTML 내보내기" }
    - { id: G-SFR-EXPORT-002, tier: Core, priority: SHOULD, status: done, desc: "JSON 내보내기" }
    - { id: G-SFR-EXPORT-003, tier: Core, priority: SHOULD, status: done, desc: "CSV 내보내기" }
    - { id: G-SFR-EXPORT-004, tier: Product, priority: MAY, status: pending, desc: "테마 선택" }
    - { id: G-SFR-EXPORT-005, tier: Product, priority: MAY, status: pending, desc: "ZIP 전체 내보내기" }
    # 티어 기반 구현 계획
    - { id: G-SFR-PLAN-001, tier: Product, priority: MAY, status: done, desc: "기획 세션 목록" }
    - { id: G-SFR-PLAN-002, tier: Product, priority: MAY, status: done, desc: "기획 질문 응답 현황" }
    - { id: G-SFR-PLAN-003, tier: RFP, priority: MAY, status: pending, desc: "웹 질문 인터페이스" }
    # 코드 생성
    - { id: G-SFR-AMEN-001, tier: Product, priority: MAY, status: done, desc: "코드 생성 이력" }
    - { id: G-SFR-AMEN-002, tier: Product, priority: MAY, status: done, desc: "생성 파일 목록" }
    - { id: G-SFR-AMEN-003, tier: RFP, priority: MAY, status: pending, desc: "웹 코드 생성 트리거" }
  interface:
    - { id: G-INR-API-001, tier: MVP, priority: MUST, status: done, desc: "REST API (specs, constitution, sync, dashboard)" }
    - { id: G-INR-API-002, tier: Core, priority: SHOULD, status: pending, desc: "캐시 헤더" }
    - { id: G-INR-API-003, tier: Core, priority: SHOULD, status: done, desc: "확장 API (validate, gap, search, quality, phases, diff)" }
    - { id: G-INR-API-004, tier: Product, priority: MAY, status: done, desc: "고급 API (impact, compliance, plan, amen, export)" }
    - { id: G-INR-STATIC-001, tier: MVP, priority: MUST, status: done, desc: "Vite 정적 파일 제공" }
  data:
    - { id: G-DAR-API-001, tier: MVP, priority: MUST, status: done, desc: "스펙 목록 JSON 구조" }
    - { id: G-DAR-API-002, tier: MVP, priority: MUST, status: done, desc: "대시보드 요약 JSON 구조" }
  performance:
    - { id: G-PER-LOAD-001, tier: MVP, priority: MUST, status: pending, desc: "초기 로딩 3초 이내" }
    - { id: G-PER-LOAD-002, tier: Core, priority: SHOULD, status: pending, desc: "Lighthouse 80점 이상" }
    - { id: G-PER-API-001, tier: Core, priority: SHOULD, status: pending, desc: "API 응답 500ms 이내" }
  security:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: done, desc: "GIDO 헌법 CRITICAL 준수" }
  constraint:
    - { id: G-COR-TECH-001, tier: MVP, priority: MUST, status: done, desc: "React 18+ 사용" }
    - { id: G-COR-TECH-002, tier: MVP, priority: MUST, status: done, desc: "Vite 5+ 사용" }
    - { id: G-COR-TECH-003, tier: MVP, priority: MUST, status: done, desc: "TypeScript 사용" }
    - { id: G-COR-TECH-004, tier: Core, priority: SHOULD, status: done, desc: "Tailwind CSS v4" }
    - { id: G-COR-COMPAT-001, tier: MVP, priority: MUST, status: pending, desc: "Chrome/Firefox/Safari/Edge 최신 2버전" }
  user_experience:
    - { id: G-USR-UI-001, tier: MVP, priority: MUST, status: done, desc: "다크/라이트 모드" }
    - { id: G-USR-UI-002, tier: MVP, priority: MUST, status: done, desc: "반응형 레이아웃" }
    - { id: G-USR-UI-003, tier: Core, priority: SHOULD, status: done, desc: "사이드바 네비게이션" }
    - { id: G-USR-UI-004, tier: Core, priority: SHOULD, status: pending, desc: "빵부스러기 네비게이션" }
    - { id: G-USR-UI-005, tier: Product, priority: MAY, status: pending, desc: "키보드 단축키" }
  testing:
    - { id: G-TER-UNIT-001, tier: Core, priority: SHOULD, status: pending, desc: "React 컴포넌트 단위 테스트" }
    - { id: G-TER-E2E-001, tier: Product, priority: MAY, status: pending, desc: "Playwright E2E 테스트" }

# 메타데이터
tags: ["web", "dashboard", "react", "vite", "ui", "rust", "axum"]
estimation:
  complexity: "medium"
  scope: "large"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "web/"
  - "src/commands/web.rs"
dependencies:
  - "spec-sync"
---

## 1. 개요

### 1.1 배경

GIDO CLI 기능들을 웹 브라우저에서 시각적으로 확인하고 관리할 수 있는 대시보드가 필요함.

### 1.2 목표

- 스펙 목록 및 상세 정보 조회
- 헌법 준수 현황 시각화
- 동기화 상태 대시보드
- 요구사항 추적성 매트릭스

### 1.3 기술 스택

- **Frontend**: React 18+ with Vite
- **Port**: 5555
- **Styling**: Tailwind CSS v4
- **State**: React Query (TanStack Query)
- **Backend**: Rust Axum

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 서버 시작/종료

🟢 **[G-SFR-WEB-001]** MVP
WHEN `gido web` 명령을 실행하면
THE SYSTEM SHALL 포트 5555에서 웹 서버를 시작해야 한다 (**MUST**)

🟢 **[G-SFR-WEB-002]** MVP
WHEN 서버가 시작되면
THE SYSTEM SHALL 브라우저에서 접근 가능한 URL을 터미널에 표시해야 한다 (**MUST**)

🔵 **[G-SFR-WEB-003]** Core
WHEN `--port` 옵션이 지정되면
THE SYSTEM SHOULD 해당 포트를 사용해야 한다 (**SHOULD**)

🔵 **[G-SFR-WEB-004]** Core
WHEN `--open` 옵션이 지정되면
THE SYSTEM SHOULD 기본 브라우저를 자동으로 열어야 한다 (**SHOULD**)

### 2.2 대시보드 홈

🟢 **[G-SFR-DASH-001]** MVP
WHEN 대시보드에 접속하면
THE SYSTEM SHALL 프로젝트 개요를 표시해야 한다 (**MUST**):
- 총 스펙 수
- 헌법 준수율
- 동기화율

🟢 **[G-SFR-DASH-002]** MVP
WHEN 대시보드에 접속하면
THE SYSTEM SHALL 최근 변경된 스펙 목록을 표시해야 한다 (**MUST**)

🔵 **[G-SFR-DASH-003]** Core
THE SYSTEM SHOULD 티어별 요구사항 분포 차트를 표시해야 한다 (**SHOULD**)

🔵 **[G-SFR-DASH-004]** Core
THE SYSTEM SHOULD 카테고리별 요구사항 분포 차트를 표시해야 한다 (**SHOULD**)

### 2.3 스펙 목록

🟢 **[G-SFR-SPEC-001]** MVP
WHEN 스펙 목록 페이지에 접속하면
THE SYSTEM SHALL 모든 스펙을 테이블 형태로 표시해야 한다 (**MUST**)

🟢 **[G-SFR-SPEC-002]** MVP
THE SYSTEM SHALL 각 스펙의 다음 정보를 표시해야 한다 (**MUST**):
- 스펙 ID, 제목, 티어, 상태, 우선순위

🔵 **[G-SFR-SPEC-003]** Core
WHEN 검색어를 입력하면
THE SYSTEM SHOULD 스펙 ID, 제목으로 필터링해야 한다 (**SHOULD**)

🔵 **[G-SFR-SPEC-004]** Core
WHEN 티어 필터를 선택하면
THE SYSTEM SHOULD 해당 티어만 표시해야 한다 (**SHOULD**)

🟡 **[G-SFR-SPEC-005]** Product
THE SYSTEM MAY 스펙 목록을 카드 뷰로 전환할 수 있다 (**MAY**)

### 2.4 스펙 상세

🟢 **[G-SFR-DETAIL-001]** MVP
WHEN 스펙을 클릭하면
THE SYSTEM SHALL 스펙 상세 페이지로 이동해야 한다 (**MUST**)

🟢 **[G-SFR-DETAIL-002]** MVP
THE SYSTEM SHALL requirements.md 내용을 마크다운 렌더링하여 표시해야 한다 (**MUST**)

🟢 **[G-SFR-DETAIL-003]** MVP
THE SYSTEM SHALL 요구사항 ID를 티어별 색상으로 하이라이트해야 한다 (**MUST**):
- ✅ MVP: 초록색
- 🔵 Core: 파란색
- 🟡 Product: 노란색
- 🔴 RFP: 빨간색

🔵 **[G-SFR-DETAIL-004]** Core
THE SYSTEM SHOULD design.md, tasks.md 탭을 제공해야 한다 (**SHOULD**)

🔵 **[G-SFR-DETAIL-005]** Core
THE SYSTEM SHOULD 요구사항별 구현 상태를 표시해야 한다 (**SHOULD**)

🟡 **[G-SFR-DETAIL-006]** Product
THE SYSTEM MAY 요구사항 ID 클릭 시 해당 코드 위치로 링크할 수 있다 (**MAY**)

### 2.5 헌법 준수 현황

🟢 **[G-SFR-CONST-001]** MVP
WHEN 헌법 페이지에 접속하면
THE SYSTEM SHALL 전체 헌법 준수율을 표시해야 한다 (**MUST**)

🟢 **[G-SFR-CONST-002]** MVP
THE SYSTEM SHALL 위반 사항 목록을 심각도별로 정렬하여 표시해야 한다 (**MUST**)

🔵 **[G-SFR-CONST-003]** Core
WHEN 위반 항목을 클릭하면
THE SYSTEM SHOULD 해당 스펙 상세로 이동해야 한다 (**SHOULD**)

🔵 **[G-SFR-CONST-004]** Core
THE SYSTEM SHOULD 헌법 규칙 목록과 각 규칙의 준수 현황을 표시해야 한다 (**SHOULD**)

### 2.6 동기화 현황

🟢 **[G-SFR-SYNC-001]** MVP
WHEN 동기화 페이지에 접속하면
THE SYSTEM SHALL 전체 동기화율을 표시해야 한다 (**MUST**)

🟢 **[G-SFR-SYNC-002]** MVP
THE SYSTEM SHALL 구현된/미구현 요구사항 목록을 표시해야 한다 (**MUST**)

🔵 **[G-SFR-SYNC-003]** Core
THE SYSTEM SHOULD orphan 코드 목록을 표시해야 한다 (**SHOULD**)

🔵 **[G-SFR-SYNC-004]** Core
THE SYSTEM SHOULD 스펙별 동기화율 차트를 표시해야 한다 (**SHOULD**)

### 2.7 실시간 업데이트

🔵 **[G-SFR-LIVE-001]** Core
WHEN 스펙 파일이 변경되면
THE SYSTEM SHOULD 웹 UI를 자동으로 새로고침해야 한다 (**SHOULD**)

🟡 **[G-SFR-LIVE-002]** Product
THE SYSTEM MAY WebSocket을 통한 실시간 알림을 제공할 수 있다 (**MAY**)

### 2.8 스펙 검증 (Validation)

🔵 **[G-SFR-VALID-001]** Core
WHEN 검증 페이지에 접속하면
THE SYSTEM SHOULD 전체 스펙의 EARS 형식 검증 결과를 표시해야 한다 (**SHOULD**)

🔵 **[G-SFR-VALID-002]** Core
THE SYSTEM SHOULD RFC 2119 키워드(MUST/SHOULD/MAY) 사용 통계를 표시해야 한다 (**SHOULD**)

🔵 **[G-SFR-VALID-003]** Core
WHEN 검증 에러가 있으면
THE SYSTEM SHOULD 에러 위치와 수정 제안을 표시해야 한다 (**SHOULD**)

🟡 **[G-SFR-VALID-004]** Product
THE SYSTEM MAY 인라인 검증 결과를 마크다운 렌더링에 오버레이할 수 있다 (**MAY**)

### 2.9 Gap 분석

🔵 **[G-SFR-GAP-001]** Core
WHEN Gap 분석 페이지에 접속하면
THE SYSTEM SHOULD 전체 설계-구현 매치율을 표시해야 한다 (**SHOULD**)

🔵 **[G-SFR-GAP-002]** Core
THE SYSTEM SHOULD 스펙별 매치율을 차트로 표시해야 한다 (**SHOULD**):
- 90% 이상: 완료 (초록)
- 70-89%: 부분 (노랑)
- 70% 미만: 개선 필요 (빨강)

🔵 **[G-SFR-GAP-003]** Core
WHEN 스펙을 선택하면
THE SYSTEM SHOULD 요구사항별 구현 매핑을 표시해야 한다 (**SHOULD**)

🟡 **[G-SFR-GAP-004]** Product
THE SYSTEM MAY 누락된 구현 코드를 자동 생성하는 버튼을 제공할 수 있다 (**MAY**)

### 2.10 영향 분석 (Impact)

🟡 **[G-SFR-IMPACT-001]** Product
WHEN 스펙을 선택하면
THE SYSTEM MAY 변경 시 영향받는 파일 목록을 표시할 수 있다 (**MAY**)

🟡 **[G-SFR-IMPACT-002]** Product
THE SYSTEM MAY 의존성 그래프를 Mermaid 다이어그램으로 표시할 수 있다 (**MAY**)

🔴 **[G-SFR-IMPACT-003]** RFP
THE SYSTEM MAY 영향 범위 시뮬레이션 모드를 제공할 수 있다 (**MAY**)

### 2.11 고급 검색

🔵 **[G-SFR-SEARCH-001]** Core
WHEN 검색창에 키워드를 입력하면
THE SYSTEM SHOULD 스펙 제목, 내용에서 검색해야 한다 (**SHOULD**)

🔵 **[G-SFR-SEARCH-002]** Core
THE SYSTEM SHOULD 요구사항 ID로 검색할 수 있어야 한다 (**SHOULD**)

🔵 **[G-SFR-SEARCH-003]** Core
THE SYSTEM SHOULD 태그로 필터링할 수 있어야 한다 (**SHOULD**)

🟡 **[G-SFR-SEARCH-004]** Product
THE SYSTEM MAY 정규식 검색을 지원할 수 있다 (**MAY**)

🟡 **[G-SFR-SEARCH-005]** Product
WHEN 검색 결과에서 요구사항 ID를 클릭하면
THE SYSTEM MAY 관련 코드 위치로 이동할 수 있다 (**MAY**)

### 2.12 품질 분석 (Quality)

🔵 **[G-SFR-QUAL-001]** Core
WHEN 품질 페이지에 접속하면
THE SYSTEM SHOULD TRUST 5 검증 결과를 표시해야 한다 (**SHOULD**):
- Type safety, Readability, Unit tests, Security, Testability

🔵 **[G-SFR-QUAL-002]** Core
THE SYSTEM SHOULD 각 품질 지표를 레이더 차트로 시각화해야 한다 (**SHOULD**)

🟡 **[G-SFR-QUAL-003]** Product
THE SYSTEM MAY 보안 분석 결과 (OWASP Top 10)를 표시할 수 있다 (**MAY**)

🟡 **[G-SFR-QUAL-004]** Product
THE SYSTEM MAY DDD 사이클 진행 상태를 표시할 수 있다 (**MAY**)

### 2.13 AI 기본법 준법성 (Compliance)

🟡 **[G-SFR-COMPLY-001]** Product
WHEN 준법성 페이지에 접속하면
THE SYSTEM MAY AI 기본법 준수 현황을 표시할 수 있다 (**MAY**)

🟡 **[G-SFR-COMPLY-002]** Product
THE SYSTEM MAY PII(개인정보) 검사 결과를 표시할 수 있다 (**MAY**)

🟡 **[G-SFR-COMPLY-003]** Product
THE SYSTEM MAY 딥페이크 위험도 평가 결과를 표시할 수 있다 (**MAY**)

🔴 **[G-SFR-COMPLY-004]** RFP
THE SYSTEM MAY AI 위험평가 보고서 생성 버튼을 제공할 수 있다 (**MAY**)

### 2.14 개발 Phase 진행

🔵 **[G-SFR-PHASE-001]** Core
WHEN Phase 페이지에 접속하면
THE SYSTEM SHOULD 9단계 개발 파이프라인 현황을 표시해야 한다 (**SHOULD**)

🔵 **[G-SFR-PHASE-002]** Core
THE SYSTEM SHOULD 각 단계의 완료율을 프로그레스 바로 표시해야 한다 (**SHOULD**)

🟡 **[G-SFR-PHASE-003]** Product
WHEN 단계를 클릭하면
THE SYSTEM MAY 체크리스트를 표시할 수 있다 (**MAY**)

🟡 **[G-SFR-PHASE-004]** Product
THE SYSTEM MAY 단계별 가이드 문서 링크를 제공할 수 있다 (**MAY**)

### 2.15 스펙 변경 이력 (Diff)

🔵 **[G-SFR-DIFF-001]** Core
WHEN 스펙 상세에서 변경 이력 탭을 클릭하면
THE SYSTEM SHOULD Git 기반 변경 이력을 표시해야 한다 (**SHOULD**)

🔵 **[G-SFR-DIFF-002]** Core
THE SYSTEM SHOULD 변경된 요구사항을 하이라이트로 표시해야 한다 (**SHOULD**)

🟡 **[G-SFR-DIFF-003]** Product
THE SYSTEM MAY 두 버전 간 side-by-side 비교를 표시할 수 있다 (**MAY**)

🟡 **[G-SFR-DIFF-004]** Product
THE SYSTEM MAY 특정 커밋으로 롤백하는 기능을 제공할 수 있다 (**MAY**)

### 2.16 내보내기 (Export)

🔵 **[G-SFR-EXPORT-001]** Core
THE SYSTEM SHOULD 스펙을 HTML로 내보내기할 수 있어야 한다 (**SHOULD**)

🔵 **[G-SFR-EXPORT-002]** Core
THE SYSTEM SHOULD 스펙을 JSON으로 내보내기할 수 있어야 한다 (**SHOULD**)

🔵 **[G-SFR-EXPORT-003]** Core
THE SYSTEM SHOULD 요구사항 목록을 CSV로 내보내기할 수 있어야 한다 (**SHOULD**)

🟡 **[G-SFR-EXPORT-004]** Product
THE SYSTEM MAY 내보내기 시 테마 (light/dark)를 선택할 수 있다 (**MAY**)

🟡 **[G-SFR-EXPORT-005]** Product
THE SYSTEM MAY 전체 프로젝트를 ZIP으로 내보내기할 수 있다 (**MAY**)

### 2.17 티어 기반 구현 계획 (Plan)

🟡 **[G-SFR-PLAN-001]** Product
WHEN 기획 페이지에 접속하면
THE SYSTEM MAY 진행 중인 기획 세션 목록을 표시할 수 있다 (**MAY**)

🟡 **[G-SFR-PLAN-002]** Product
THE SYSTEM MAY 각 기획의 질문 응답 현황을 표시할 수 있다 (**MAY**)

🔴 **[G-SFR-PLAN-003]** RFP
THE SYSTEM MAY 웹에서 직접 기획 질문에 답변하는 인터페이스를 제공할 수 있다 (**MAY**)

### 2.18 코드 생성 상태 (Amen)

🟡 **[G-SFR-AMEN-001]** Product
WHEN Amen 페이지에 접속하면
THE SYSTEM MAY 코드 생성 이력을 표시할 수 있다 (**MAY**)

🟡 **[G-SFR-AMEN-002]** Product
THE SYSTEM MAY 생성된 파일 목록과 위치를 표시할 수 있다 (**MAY**)

🔴 **[G-SFR-AMEN-003]** RFP
THE SYSTEM MAY 웹에서 직접 코드 생성을 트리거할 수 있다 (**MAY**)

---

## 3. 인터페이스 요구사항 (G-INR-*)

### 3.1 API 엔드포인트

🟢 **[G-INR-API-001]** MVP
THE SYSTEM SHALL 다음 REST API를 제공해야 한다 (**MUST**):
- `GET /api/specs` - 스펙 목록
- `GET /api/specs/:id` - 스펙 상세
- `GET /api/constitution` - 헌법 준수 현황
- `GET /api/sync` - 동기화 현황
- `GET /api/dashboard` - 대시보드 요약

🔵 **[G-INR-API-002]** Core
THE SYSTEM SHOULD API 응답에 캐시 헤더를 포함해야 한다 (**SHOULD**)

🔵 **[G-INR-API-003]** Core
THE SYSTEM SHOULD 다음 추가 REST API를 제공해야 한다 (**SHOULD**):
- `GET /api/validate` - 전체 스펙 검증 결과
- `GET /api/gap` - 전체 Gap 분석 결과
- `GET /api/search?q=keyword` - 검색 API
- `GET /api/quality` - 품질 분석 결과
- `GET /api/phases` - Phase 진행 현황
- `GET /api/diff/:id` - 스펙 변경 이력

🟡 **[G-INR-API-004]** Product
THE SYSTEM MAY 다음 추가 REST API를 제공할 수 있다 (**MAY**):
- `GET /api/impact/:id` - 영향 분석 결과
- `GET /api/compliance` - AI 기본법 준법성
- `GET /api/plan` - 기획 세션 목록
- `GET /api/amen` - 코드 생성 이력
- `POST /api/export/:format` - 내보내기

### 3.2 정적 파일 제공

🟢 **[G-INR-STATIC-001]** MVP
THE SYSTEM SHALL Vite로 빌드된 정적 파일을 제공해야 한다 (**MUST**)

---

## 4. 데이터 요구사항 (G-DAR-*)

### 4.1 API 응답 구조

🟢 **[G-DAR-API-001]** MVP
THE SYSTEM SHALL 스펙 목록을 다음 구조로 반환해야 한다 (**MUST**):
```json
{
  "specs": [{ "id": "spec-sync", "title": "스펙-코드 동기화 검증", "tier": "core", "status": "draft", "priority": "high", "requirements_count": 25 }],
  "total": 10
}
```

🟢 **[G-DAR-API-002]** MVP
THE SYSTEM SHALL 대시보드 요약을 다음 구조로 반환해야 한다 (**MUST**):
```json
{
  "project": { "name": "GIDO", "specs_count": 10 },
  "compliance": { "rate": 100.0, "violations": 0 },
  "sync": { "rate": 85.0, "implemented": 127, "missing": 23 },
  "tiers": { "mvp": 50, "core": 60, "product": 30, "rfp": 10 },
  "categories": { "G-SFR": 80, "G-DAR": 20 }
}
```

---

## 5. 성능 요구사항 (G-PER-*)

🟢 **[G-PER-LOAD-001]** MVP
THE SYSTEM SHALL 초기 페이지 로딩을 3초 이내에 완료해야 한다 (**MUST**)

🔵 **[G-PER-LOAD-002]** Core
THE SYSTEM SHOULD Lighthouse 성능 점수 80점 이상을 달성해야 한다 (**SHOULD**)

🔵 **[G-PER-API-001]** Core
THE SYSTEM SHOULD API 응답을 500ms 이내에 반환해야 한다 (**SHOULD**)

---

## 6. 제약 요구사항 (G-COR-*)

🟢 **[G-COR-CONST-001]** MVP
THE SYSTEM SHALL GIDO 헌법 v2.3의 모든 CRITICAL 규칙을 준수해야 한다 (**MUST**)

🟢 **[G-COR-TECH-001]** MVP
THE SYSTEM SHALL React 18 이상을 사용해야 한다 (**MUST**)

🟢 **[G-COR-TECH-002]** MVP
THE SYSTEM SHALL Vite 5 이상을 사용해야 한다 (**MUST**)

🟢 **[G-COR-TECH-003]** MVP
THE SYSTEM SHALL TypeScript를 사용해야 한다 (**MUST**)

🔵 **[G-COR-TECH-004]** Core
THE SYSTEM SHOULD Tailwind CSS v4를 사용해야 한다 (**SHOULD**)

🟢 **[G-COR-COMPAT-001]** MVP
THE SYSTEM SHALL Chrome, Firefox, Safari, Edge 최신 2개 버전을 지원해야 한다 (**MUST**)

---

## 7. 사용자경험 요구사항 (G-USR-*)

🟢 **[G-USR-UI-001]** MVP
THE SYSTEM SHALL 다크/라이트 모드를 지원해야 한다 (**MUST**)

🟢 **[G-USR-UI-002]** MVP
THE SYSTEM SHALL 반응형 레이아웃을 지원해야 한다 (**MUST**)

🔵 **[G-USR-UI-003]** Core
THE SYSTEM SHOULD 사이드바 네비게이션을 제공해야 한다 (**SHOULD**)

🔵 **[G-USR-UI-004]** Core
THE SYSTEM SHOULD 빵부스러기(breadcrumb) 네비게이션을 제공해야 한다 (**SHOULD**)

🟡 **[G-USR-UI-005]** Product
THE SYSTEM MAY 키보드 단축키를 지원할 수 있다 (**MAY**)

---

## 8. 테스트 요구사항 (G-TER-*)

🔵 **[G-TER-UNIT-001]** Core
THE SYSTEM SHOULD React 컴포넌트 단위 테스트를 포함해야 한다 (**SHOULD**)

🟡 **[G-TER-E2E-001]** Product
THE SYSTEM MAY Playwright E2E 테스트를 포함할 수 있다 (**MAY**)

---

## 8.1 전자정부 표준 준수 (G-STD-*)

### 8.1.1 보안 요구사항

🟢 **[G-STD-SEC-001]** MVP
**WHEN** 사용자 세션을 생성할 때 **THE SYSTEM SHALL** 다음 보안 표준을 준수해야 한다 (**MUST**):
- 세션 타임아웃: 30분 이내
- 세션 ID: 최소 128비트 엔트로피
- HTTPS 통신: TLS 1.3 이상

🟢 **[G-STD-SEC-002]** MVP
**IF** 인증 정보를 저장하면 **THE SYSTEM SHALL** 다음을 보장해야 한다 (**MUST**):
- 비밀번호: bcrypt (cost factor ≥ 12)
- 토큰: JWT with RS256
- 솔트: 고유한 난수 사용

🟢 **[G-STD-SEC-003]** MVP
**WHEN** 민감정보를 처리할 때 **THE SYSTEM SHALL** 로깅해야 한다 (**MUST**):
- 접속 로그: 사용자 ID, IP, timestamp
- 인증 실패: 5회 실패 시 계정 잠금
- 데이터 변경: 변경 전후 값 기록

### 8.1.2 접근성 요구사항

🔵 **[G-STD-ACC-001]** Core
**THE SYSTEM SHALL** WCAG 2.1 AA 표준을 준수해야 한다 (**SHOULD**):
- 색상 대비율: 4.5:1 이상
- 키보드 네비게이션: 모든 기능 접근 가능
- 스크린 리더: ARIA 라벨 제공

🔵 **[G-STD-ACC-002]** Core
**THE SYSTEM SHALL** 다음을 지원해야 한다 (**SHOULD**):
- 포커스 표시: 명확한 시각적 표시
- 건너뛰기 링크: 주요 콘텐츠로 바로 이동
- 폼 라벨: 모든 입력 필드에 라벨 제공

### 8.1.3 성능 요구사항

🔵 **[G-STD-PER-001]** Core
**THE SYSTEM SHALL** 다음 성능 기준을 충족해야 한다 (**SHOULD**):
- 페이지 로드: 2초 이내 (3G 환경)
- API 응답: 100ms 이내 (p95)
- 첫 번째 페인트: 1초 이내

🔵 **[G-STD-PER-002]** Core
**IF** 데이터가 1,000건 이상이면 **THE SYSTEM SHOULD** 페이지네이션을 제공해야 한다 (**SHOULD**):
- 페이지당 20~50건
- 무한 스크롤 대신 페이지네이션
- 총 개수 표시

### 8.1.4 데이터 표준

🟢 **[G-STD-DAT-001]** MVP
**THE SYSTEM SHALL** 한국어 데이터 처리를 지원해야 한다 (**MUST**):
- 인코딩: UTF-8
- 정렬: 한글 사전순
- 검색: 초성/중성/종성 분리 검색

🔵 **[G-STD-DAT-002]** Core
**THE SYSTEM SHOULD** 전자정부 공통 서비스 표준을 따라야 한다 (**SHOULD**):
- 날짜: ISO 8601 (YYYY-MM-DD)
- 전화번호: E.164 형식
- 주소: 도로명주소 표준

---

## 9. 화면 구성

| 경로 | 페이지 | 티어 | 설명 |
|------|--------|------|------|
| `/` | Dashboard | MVP | 대시보드 홈 |
| `/specs` | Spec List | MVP | 스펙 목록 |
| `/specs/:id` | Spec Detail | MVP | 스펙 상세 |
| `/constitution` | Constitution | MVP | 헌법 준수 현황 |
| `/sync` | Sync Status | MVP | 동기화 현황 |
| `/validate` | Validation | Core | 스펙 검증 결과 |
| `/gap` | Gap Analysis | Core | 설계-구현 Gap 분석 |
| `/quality` | Quality | Core | TRUST 5 품질 분석 |
| `/phases` | Phase Progress | Core | 9단계 개발 파이프라인 |
| `/search` | Search | Core | 고급 검색 |
| `/impact` | Impact Analysis | Product | 변경 영향 분석 |
| `/compliance` | AI Compliance | Product | AI 기본법 준법성 |
| `/plan` | Plan Sessions | Product | 티어 기반 구현 계획 |
| `/amen` | Code Generation | Product | 코드 생성 상태 |

---

## 10. 용어 정의

| 용어 | 정의 |
|------|------|
| TRUST 5 | Type safety, Readability, Unit tests, Security, Testability 품질 프레임워크 |
| EARS | Easy Approach to Requirements Syntax - 요구사항 작성 형식 |
| Gap 분석 | 요구사항과 구현 코드 간의 차이를 분석하는 것 |
| orphan | 요구사항에 매핑되지 않은 고아 코드 |

---

## 11. 사용자 스토리 (User Stories)

### 11.1 개발자 편의성

**US-001: 스펙 빠른 조회**
- **AS A** 개발자
- **I WANT TO** 스펙 목록을 빠르게 조회하고 싶다
- **SO THAT** 현재 구현 현황을 파악할 수 있다

**US-002: 시각적 품질 확인**
- **AS A** 개발자
- **I WANT TO** 품질 점수를 시각적으로 보고 싶다
- **SO THAT** 어떤 부분을 개선해야 할지 알 수 있다

**US-003: 변경 영향 파악**
- **AS A** 개발자
- **I WANT TO** 코드 변경이 다른 스펙에 미치는 영향을 알고 싶다
- **SO THAT** 사이드 이펙트를 방지할 수 있다

### 11.2 프로젝트 관리

**US-004: 진행 상황 추적**
- **AS A** 프로젝트 관리자
- **I WANT TO** 전체 스펙의 완료율을 보고 싶다
- **SO THAT** 프로젝트 진행 상황을 파악할 수 있다

**US-005: 품질 트렌드 모니터링**
- **AS A** 프로젝트 관리자
- **I WANT TO** 품질 점수 추이를 보고 싶다
- **SO THAT** 품질 개선 노력의 효과를 확인할 수 있다

### 11.3 비기능 요구사항

**US-006: 빠른 로딩**
- **AS A** 사용자
- **I WANT TO** 대시보드가 빠르게 로드되기를 원한다
- **SO THAT** 생산성을 유지할 수 있다

**US-007: 다크 모드**
- **AS A** 사용자
- **I WANT TO** 다크 모드를 사용하고 싶다
- **SO THAT** 눈의 피로를 줄일 수 있다

---

## 12. 사용자 피드백 (User Feedback)

### 12.1 수집된 피드백

#### 긍정적 피드백
- "스펙 목록이 한눈에 보여서 좋다" - 개발자 A
- "품질 점수가 직관적이다" - 개발자 B
- "다크 모드가 편하다" - 개발자 C

#### 개선 요청
1. **스펙 검색 기능**
   - "스펙이 많아지면 검색이 필요함" - 개발자 A
   - **상태**: 구현 완료 (G-SFR-SEARCH-001)

2. **필터 기능**
   - "티어별/상태별 필터가 필요함" - 개발자 B
   - **상태**: 구현 완료 (G-SFR-SPEC-004)

3. **엑셀 내보내기**
   - "리포팅을 위해 엑셀로 내보내고 싶다" - PM
   - **상태**: 검토 중

4. **실시간 업데이트**
   - "파일 변경 시 자동으로 새로고침되었으면 좋겠다" - 개발자 C
   - **상태**: 구현 중 (G-SFR-LIVE-001)

### 12.2 피드백 대응 계획

| 우선순위 | 피드백 | 관련 요구사항 | 일정 |
|---------|--------|--------------|------|
| P0 | 스펙 검색 | G-SFR-SEARCH-001 | ✅ 완료 |
| P0 | 필터 기능 | G-SFR-SPEC-004 | ✅ 완료 |
| P1 | 실시간 업데이트 | G-SFR-LIVE-001 | 🔄 진행 중 |
| P1 | 엑셀 내보내기 | G-SFR-EXPORT-003 | ✅ 완료 |
| P2 | WebSocket 알림 | G-SFR-LIVE-002 | 📅 계획 중 |
| P2 | 인라인 검증 | G-SFR-VALID-004 | 📅 계획 중 |

---

## 13. 품질 목표 (Quality Gates)

### 13.1 테스트 커버리지
- 단위 테스트: 80% 이상
- 통합 테스트: 60% 이상
- E2E 테스트: 주요 경로 100%

### 13.2 성능 목표
- 페이지 로드: 2초 이내
- API 응답: 100ms 이내
- 첫 번째 콘텐트 페인트(FCP): 1초 이내

### 13.3 접근성
- WCAG 2.1 AA 준수
- 키보드 네비게이션 지원
- 색상 대비율 4.5:1 이상
