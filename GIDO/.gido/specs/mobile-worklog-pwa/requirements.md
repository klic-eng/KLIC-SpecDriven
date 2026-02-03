# 모바일 업무일지 PWA

---
spec_id: "mobile-worklog-pwa"
version: "1.0.0"
title: "모바일 업무일지 PWA"
title_en: "Mobile Worklog PWA"
status: draft
priority: critical
created_at: "2026-01-26"
updated_at: "2026-01-26"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-003, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-004, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-005, tier: Product, priority: MAY, status: pending }
    - { id: G-SFR-010, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-011, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-012, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-013, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-014, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-020, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-021, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-022, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-023, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-024, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-025, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-026, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-027, tier: Core, priority: SHOULD, status: pending }
  interface:
    - { id: G-INR-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-INR-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-INR-003, tier: MVP, priority: MUST, status: pending }
  performance:
    - { id: G-PRR-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-PRR-002, tier: Core, priority: SHOULD, status: pending }
  security:
    - { id: G-SER-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SER-002, tier: MVP, priority: MUST, status: pending }

# 메타데이터
tags: ["mobile", "pwa", "worklog", "intranet", "react", "tailwind"]
estimation:
  complexity: "medium"
  scope: "medium"
quality_gates:
  test_coverage: 85
  lint_pass: true
related_files:
  - "src/pages/WorklogFormPage.tsx"
  - "src/components/"
dependencies:
  - "intranet-api"
---

## 1. 개요

### 1.1 배경

회사 인트라넷(https://intra.klic.co.kr/)은 PC 버전만 제공되어 모바일 환경에서 업무일지 작성이 불편함. 현장 근무자 및 외근 직원의 실시간 업무 기록 필요성 증가.

### 1.2 목표

- 모바일 최적화된 업무일지 작성 환경 제공
- 인트라넷 시스템과 실시간 연동
- PWA로 오프라인 작성 및 자동 동기화 지원

### 1.3 기술 스택

- **Language**: TypeScript
- **Framework**: React 18+
- **Styling**: Tailwind CSS
- **State**: Zustand
- **PWA**: Workbox, Web App Manifest

---

## 2. 기능 요구사항 (G-SFR-*)

### 2.1 로그인 화면

🟢 **[G-SFR-001]** MVP
[Event-Driven] WHEN 사용자가 앱을 실행하면
THE SYSTEM SHALL 로그인 화면을 표시해야 한다 (**MUST**)

🟢 **[G-SFR-002]** MVP
[Ubiquitous] 시스템은 **MUST** 사원번호와 비밀번호 입력 필드를 제공해야 한다

🔵 **[G-SFR-003]** Core
[Optional Feature] 시스템은 **SHOULD** 자동 로그인 옵션을 제공해야 한다

🟢 **[G-SFR-004]** MVP
[Event-Driven] WHEN 로그인 성공 시
THE SYSTEM SHALL 대시보드로 이동해야 한다 (**MUST**)

🟡 **[G-SFR-005]** Product
[Optional Feature] 시스템은 **MAY** 생체인증(지문/Face ID) 로그인을 지원할 수 있다

### 2.2 대시보드

🟢 **[G-SFR-010]** MVP
[Ubiquitous] 시스템은 **MUST** 하단 네비게이션 바를 표시해야 한다

🟢 **[G-SFR-011]** MVP
[Ubiquitous] 시스템은 **MUST** 플로팅 작성 버튼('+')을 우하단에 표시해야 한다

🟢 **[G-SFR-012]** MVP
[Ubiquitous] 시스템은 **MUST** 최근 작성한 일지 목록을 표시해야 한다

🔵 **[G-SFR-013]** Core
[Event-Driven] WHEN 플로팅 버튼 클릭 시
THE SYSTEM SHALL 일지 작성 폼으로 이동해야 한다 (**MUST**)

🔵 **[G-SFR-014]** Core
[Optional Feature] 시스템은 **SHOULD** 일지 통계 요약을 표시해야 한다

### 2.3 일지 작성 폼

🟢 **[G-SFR-020]** MVP
[Ubiquitous] 시스템은 **MUST** 제목 입력 필드를 제공해야 한다

🟢 **[G-SFR-021]** MVP
[Ubiquitous] 시스템은 **MUST** 날짜를 자동으로 현재 날짜로 설정해야 한다

🟢 **[G-SFR-022]** MVP
[Ubiquitous] 시스템은 **MUST** 카테고리 선택 드롭다운을 제공해야 한다
- 일반 업무, 회의, 출장, 교육/연수, 프로젝트, 기타

🟢 **[G-SFR-023]** MVP
[Ubiquitous] 시스템은 **MUST** 내용 입력을 위한 큰 텍스트에어리어를 제공해야 한다
- 최소 높이: 200px

🔵 **[G-SFR-024]** Core
[Optional Feature] 시스템은 **SHOULD** 사진 첨부 기능을 제공해야 한다
- 최대 5장
- 자동 리사이즈 (1024px)

🟢 **[G-SFR-025]** MVP
[Ubiquitous] 시스템은 **MUST** 제출 버튼을 제공해야 한다

🟢 **[G-SFR-026]** MVP
[Event-Driven] WHEN 제출 버튼 클릭 시
THE SYSTEM SHALL 인트라넷 API로 데이터를 전송해야 한다 (**MUST**)

🔵 **[G-SFR-027]** Core
[Optional Feature] 시스템은 **SHOULD** 임시 저장 기능을 제공해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-*)

### 3.1 UI 인터페이스

🟢 **[G-INR-001]** MVP
[Ubiquitous] 시스템은 **MUST** 모바일 화면(320px~428px)에 최적화되어야 한다

🟢 **[G-INR-002]** MVP
[Ubiquitous] 시스템은 **MUST** 버튼 최소 터치 영역이 44x44px 이상이어야 한다

🟢 **[G-INR-003]** MVP
[Ubiquitous] 시스템은 **MUST** 화이트 톤 기반 Notion 스타일 UI를 사용해야 한다

---

## 4. 성능 요구사항 (G-PRR-*)

🟢 **[G-PRR-001]** MVP
시스템은 **MUST** 다음 성능 기준을 충족해야 한다
- 첫 로딩 시간: < 3초
- LCP (Largest Contentful Paint): < 2.5초
- Lighthouse 점수: ≥ 90점

🔵 **[G-PRR-002]** Core
[Optional Feature] 시스템은 **SHOULD** 오프라인 모드에서도 작성 폼 접근이 가능해야 한다

---

## 5. 보안 요구사항 (G-SER-*)

🟢 **[G-SER-001]** MVP
시스템은 **MUST** 다음 보안 기준을 준수해야 한다
- JWT 토큰 기반 인증
- 토큰 만료 시 자동 갱신

🟢 **[G-SER-002]** MVP
시스템은 **MUST** 민감 정보를 암호화하여 저장해야 한다
- localStorage 암호화
- 비밀번호 평문 저장 금지

---

## 6. 용어 정의

| 용어 | 정의 |
|------|------|
| PWA | Progressive Web App - 네이티브 앱처럼 동작하는 웹 앱 |
| 업무일지 | 일일 업무 내용을 기록하는 문서 |
| 인트라넷 | 회사 내부 네트워크 시스템 (intra.klic.co.kr) |
| 플로팅 버튼 | 화면 우하단에 고정된 원형 액션 버튼 (FAB) |
