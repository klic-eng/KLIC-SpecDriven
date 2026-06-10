---
id: 시니어-일자리-플랫폼
title: "시니어 일자리 플랫폼 Requirements"
version: "1.0.0"
type: requirements
status: draft
created: 2026-04-24
updated: 2026-04-24
---

# 시니어 일자리 플랫폼 Requirements

> Spec: 시니어-일자리-플랫폼
> Version: 1.0.0
> Created: 2026-04-24
> Status: Draft

---

## Context

### Current State

- **기존 코드**: 없음 (신규 플랫폼)
- **인프라**: 공공 클라우드 (정부 인증 Azure/AWS)
- **문제점**: 소외 계층(시니어)의재취업 지원 부족, 가족의 부모 활동 모니터링 필요

### Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| PostgreSQL | 15+ | 주 데이터베이스 |
| Redis | 7+ | 세션/캐시 |
| AI/LLM API | - | AI 도우미 (음성 인식, 자연어 처리) |

### Related Files

| File Path | Relationship | Notes |
|-----------|--------------|-------|
| `.gido/prototypes/시니어-일자리-플랫폼/2026-04-24-BRIEF.md` | defines | FDE Design Brief |
| `.gido/specs/시니어-일자리-플랫폼/design.md` | depends | 기술 설계 |
| `.gido/specs/시니어-일자리-플랫폼/acceptance.md` | depends | 인수 조건 |

---

## Overview

### Purpose

소외 계층(노년층)에게 맞춤형 일자리를 연결하고, 부양자(가족)가 어르신의 활동현황을 확인할 수 있는 따뜻한 공공서비스플랫폼.

### Scope

- **In Scope**: 시니어 사용자등록/인증, 일자리 목록/상세/신청, AI 도우미, 가족 연결, 커뮤니티, 복지 알림
- **Out of Scope**:정규직 매칭, 복잡한 알고리즘 추천, 정부 시스템 직접 연동

### User Stories

| ID | Role | Action | Value |
|----|------|--------|-------|
| US-001 | 시니어 (70대) | 자리가 보이는 화면에서 3단계 이내로 신청 | "내 해도 할 수 있구나"성취감 |
| US-002 | 시니어 | 음성으로 "병원 예약해줘"라고 말하면 처리 | 타이핑 불필요 |
| US-003 | 가족/부양자 (40대) | 부모님이 오늘 무슨 일을 했는지 확인 | 안심감 |
| US-004 | 가족/부양자 | 부모님 대신 일정을 등록 | 대행서비스 |
| US-005 | 시니어 | 오늘 정부지원금 얼마나 받는지 AI에게 질문 | 정보 접근 |

### Stakeholders

| Role | Responsibility |
|------|----------------|
| Product Owner | 기능 승인 |
| Tech Lead | 아키텍처 설계 |
| Developer | 구현 |
| QA | 접근성 테스트 |
| User Representative (시니어) | UAT & 피드백 |

---

## Glossary (용어집)

| 용어 | 정의 |
|------|------|
| 일거리 | 시니어에게 "일자리"보다 가볍게 느끼는 표현 |
| 안부 | 건강 체크/건강 상태 — "확인"보다 따뜻한 표현 |
| Cameo | "왔어요" 의미 — 알림을 친근하게 표현 |
| 신청 | "지원" 대신 사용 — 시니어가이해하기쉬움 |
| 부양자 | 가족/자녀 — 부모를 돌보는 사람 |

---

## 0. 헌법 준수 (G-COR-CONST)

### 0.1 GIDO 개발 규칙

🟢 **[G-COR-CONST-001]** MVP
When 개발자가 새로운 기능을 구현하면, 시스템은 **SHALL** 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다.

🟢 **[G-COR-CONST-002]** MVP
When 코드가 머지 요청되면, 시스템은 **SHALL** 해당 기능에 대한 테스트 존재 여부를 검증해야 한다.

🟢 **[G-COR-CONST-003]** MVP
When 기능을 구현하면, 시스템은 **SHALL** 이 requirements.md에 명시된 요구사항만 구현해야 한다.

### 0.2 한국 AI 기본법

🟢 **[G-COR-CONST-004]** MVP
When AI 기능이 사용자 데이터를 처리하면, 시스템은 **SHALL** 고영향 AI 여부를 평가하고 해당 시 사용자에게 고지해야 한다.

🟢 **[G-COR-CONST-005]** MVP
When 시스템이 사용자 입력을 받으면, 시스템은 **SHALL NOT** 개인정보(주민등록번호, 카드번호 등) 및 기밀정보를 AI에 전달하지 않아야 한다.

---

## 1. Functional Requirements (G-SFR)

### 1.1 시니어 인증 (G-SFR-AUTH)

🟢 **[G-SFR-AUTH-001]** MVP
When 시니어가 회원가입하면, 시스템은 **SHALL** simplified 정보 (이름, 연락처, 생년월일)만 수집해야 한다.

🟢 **[G-SFR-AUTH-002]** MVP
When 시니어가 로그인하면, 시스템은 **SHALL** 큰 글씨/버튼 인터페이스를 제공해야 한다.

🟢 **[G-SFR-AUTH-003]** MVP
When 시니어가 비밀번호를 분실하면, 시스템은 **SHALL** 문자/SMS 인증을 제공해야 한다.

🔵 **[G-SFR-AUTH-004]** Core
When 시니어가음성 입력을 선호하면, 시스템은 **SHALL** 음성 인증 옵션을 제공해야 한다.

### 1.2 일자리 매칭 (G-SFR-JOB)

🟢 **[G-SFR-JOB-001]** MVP
When 시니어가 앱을 열면, 시스템은 **SHALL** "오늘의새로운일자리" 3건을 우선 표시해야 한다.

🟢 **[G-SFR-JOB-002]** MVP
When 시니어가 일자리 목록을 보면, 시스템은 **SHALL** 필터 없이 단순 카드 형태로 표시해야 한다.

🟢 **[G-SFR-JOB-003]** MVP
When 시니어가 일자리 상세를 보면, 시스템은 **SHALL** 한 화면에모든필요정보를 표시해야 한다.

🟢 **[G-SFR-JOB-004]** MVP
When 시니어가 신청하면, 시스템은 **SHALL** "신청되었어요" 확인 화면을 표시하고 가족에게 알림을 전송해야 한다.

🔵 **[G-SFR-JOB-005]** Core
When 시니어가 신청하면, 시스템은 **SHOULD** 신청 내용을 SMS로도 전송해야 한다.

🔵 **[G-SFR-JOB-006]** Core
When 가족이 일정을 등록하면, 시스템은 **SHALL** 시니어에게 알림을 전송해야 한다.

### 1.3 AI 도우미 (G-SFR-AI)

🟢 **[G-SFR-SENIOR-AI-001]** MVP
When 시니어가 음성으로 입력하면, 시스템은 **SHALL** STT(Speech-to-Text)로 변환해야 한다.

🟢 **[G-SFR-SENIOR-AI-002]** MVP
When 시니어가 "정부지원금 알려줘"라고 물으면, 시스템은 **SHALL** 해당 정보를 음성으로 안내해야 한다.

🟢 **[G-SFR-SENIOR-AI-003]** MVP
When 시니어가 "병원 예약해줘"라고 하면, 시스템은 **SHALL** 예약 가능한 일정을 안내해야 한다.

🔵 **[G-SFR-SENIOR-AI-004]** Core
When 시니어가 복약 시간을 물으면, 시스템은 **SHALL** 등록된 약 정보와 함께 알림 시간을 안내해야 한다.

### 1.4 가족 연결 (G-SFR-FAMILY)

🟢 **[G-SFR-FAMILY-001]** MVP
When 가족이 가입하면, 시스템은 **SHALL** 시니어와 1:1 연결 코드를 생성해야 한다.

🟢 **[G-SFR-FAMILY-002]** MVP
When 시니어가 일거리 완료 시, 시스템은 **SHALL** 가족에게 "안부" 알림을 전송해야 한다.

🟢 **[G-SFR-FAMILY-003]** MVP
When 가족이 대시보드를 보면, 시스템은 **SHALL** 시니어의 활동 요약(일한 날, 수입, 건강 상태)을 표시해야 한다.

🔵 **[G-SFR-FAMILY-004]** Core
When 가족이 건강 상태를 등록하면, 시스템은 **SHALL** 시니어에게 알림을 전송해야 한다.

🔵 **[G-SFR-FAMILY-005]** Core
When 가족이 위치를 요청하면, 시스템은 **SHALL NOT** 실시간 위치 추적을 허용한다. (프라이버시 보호)

### 1.5 커뮤니티 (G-SFR-COMM)

🟢 **[G-SFR-COMM-001]** MVP
When 시니어가 모임을 보면, 시스템은 **SHALL** 동년배 모임/취미/산책 친구 찾기를 표시해야 한다.

🟢 **[G-SFR-COMM-002]** MVP
When 시니어가 모임에신청하면, 시스템은 **SHALL** 확인 알림을 전송해야 한다.

### 1.6 복지 알림 (G-SFR-WELFARE)

🟢 **[G-SFR-WELFARE-001]** MVP
When 새로운 복지 정보가 등록되면, 시스템은 **SHALL** 해당 시니어에게 알림을 전송해야 한다.

🟢 **[G-SFR-WELFARE-002]** MVP
When 시니어가 지원금을 조회하면, 시스템은 **SHALL** 사용 가능한 지원금 목록을 표시해야 한다.

---

## 2. System & Deployment Requirements (G-ECR)

### 2.1 Infrastructure

🟢 **[G-ECR-SENIOR-INFRA-001]** MVP
When 시스템이 배포되면, 시스템은 **SHALL** 국내 공공 클라우드 (AWS Seoul/Azure Korea Central)에 배포되어야 한다.

🟢 **[G-ECR-SENIOR-INFRA-002]** MVP
When 시스템이 실행되면, 시스템은 **SHALL** 이중화(Active-Standby) 구성을 지원해야 한다.

🔵 **[G-ECR-SENIOR-INFRA-003]** Core
When 시스템이 확장되면, 시스템은 **SHALL** Kubernetes 환경을 지원해야 한다.

### 2.2 Compliance

🟢 **[G-ECR-COMP-001]** MVP
When 시스템이 공공용이면, 시스템은 **SHALL** 전자정부 프레임워크 v5 가이드를 준수해야 한다.

🟢 **[G-ECR-COMP-002]** MVP
When 사용자 데이터가 처리되면, 시스템은 **SHALL** 개인정보보호법을 준수해야 한다.

🟢 **[G-ECR-COMP-003]** MVP
When 접근성이 평가되면, 시스템은 **SHALL** KWCAG 2.1 이상을 충족해야 한다.

---

## 3. Data Requirements (G-DAR)

### 3.1 Data Model

🟢 **[G-DAR-SENIOR-DATA-001]** MVP
When 데이터가 저장되면, 시스템은 **SHALL** PostgreSQL 데이터베이스를 사용해야 한다.

🟢 **[G-DAR-SENIOR-DATA-002]** MVP
When 세션/캐시가 필요하면, 시스템은 **SHALL** Redis를 사용해야 한다.

### 3.2 Data Retention

🟢 **[G-DAR-RET-001]** MVP
When 시니어 계정이 삭제되면, 시스템은 **SHALL** 관련 개인정보를 즉시 삭제해야 한다. (개인정보보호법 준수)

---

## 4. Interface Requirements (G-SIR)

### 4.1 UI Requirements

🟢 **[G-SIR-SENIOR-UI-001]** MVP
When UI가 렌더링되면, 시스템은 **SHALL** 320px ~ 428px (모바일) 화면을 지원해야 한다.

🟢 **[G-SIR-SENIOR-UI-002]** MVP
When UI가 렌더링되면, 시스템은 **SHALL** 기본 폰트 크기 18px 이상을 사용해야 한다.

🟢 **[G-SIR-SENIOR-UI-003]** MVP
When 버튼이 렌더링되면, 시스템은 **SHALL** 터치 영역 48px x 48px 이상을 보장해야 한다.

🟢 **[G-SIR-SENIOR-UI-004]** MVP
When 내비게이션이 표시되면, 시스템은 **SHALL** 하단 Tab Bar (4탭: 홈, 일자리, AI, MY)를 사용해야 한다.

🟢 **[G-SIR-UI-005]** MVP
When 음성 입력이 활성화되면, 시스템은 **SHALL** Floating Action Button (하단 우측, 64px 원형)을 표시해야 한다.

🔵 **[G-SIR-UI-006]** Core
When 가족 View가 렌더링되면, 시스템은 **SHALL** 반응형 웹 (768px+)을 지원해야 한다.

### 4.2 API Requirements

🟢 **[G-SIR-API-001]** MVP
When API가 호출되면, 시스템은 **SHALL** RESTful 엔드포인트를 제공해야 한다.

🟢 **[G-SIR-API-002]** MVP
When API가 응답하면, 시스템은 **SHALL** JSON 형식으로 반환해야 한다.

🟢 **[G-SIR-API-003]** MVP
When API가 호출되면, 시스템은 **SHALL** 인증된 요청만 허용해야 한다.

---

## 5. Performance Requirements (G-PER)

### 5.1 Response Time

🟢 **[G-PER-SENIOR-RES-001]** MVP
When 사용자가 요청하면, 시스템은 **SHALL** 2초 이내에 응답해야 한다.

🟢 **[G-PER-SENIOR-RES-002]** MVP
When 음성 입력이 전송되면, 시스템은 **SHALL** 3초 이내에 STT 결과를 반환해야 한다.

🔵 **[G-PER-SENIOR-RES-003]** Core
While 시스템이 운영 중일 때, 시스템은 **SHALL** 100명의 동시 사용자를 지원해야 한다.

### 5.2 Availability

🟢 **[G-PER-AVAIL-001]** MVP
While 시스템이 운영 중일 때, 시스템은 **SHALL** 99.9% 가용성을 유지해야 한다.

---

## 6. Security Requirements (G-SER)

### 6.1 Encryption

🟢 **[G-SER-SENIOR-ENC-001]** MVP
When 데이터가 전송되면, 시스템은 **SHALL** TLS 1.2 이상으로 암호화해야 한다.

🟢 **[G-SER-SENIOR-ENC-002]** MVP
When 데이터가 저장되면, 시스템은 **SHALL** 민감정보(연락처, 계좌)를 AES-256으로 암호화해야 한다.

### 6.2 Authentication

🟢 **[G-SER-SENIOR-AUTH-001]** MVP
When 보호된 엔드포인트에 접근하면, 시스템은 **SHALL** JWT Bearer Token 인증을 요구해야 한다.

🟢 **[G-SER-SENIOR-AUTH-002]** MVP
When 시니어가 인증하면, 시스템은 **SHALL** SMS OTP 또는 전화 인증을 제공해야 한다.

### 6.3 Privacy

🟢 **[G-SER-PRIV-001]** MVP
When 위치 정보가 요청되면, 시스템은 **SHALL NOT** 실시간 위치 추적 기능을 허용해야 한다.

🟢 **[G-SER-PRIV-002]** MVP
When 가족이 시니어 정보를 조회하면, 시스템은 **SHALL** 사전 동의 없이는 상세 위치 정보를 제공하지 않아야 한다.

### 6.4 Audit

🟢 **[G-SER-SENIOR-AUD-001]** MVP
When 시스템에 중요 작업이 수행되면, 시스템은 **SHALL** 감사 로그를 기록해야 한다.

---

## 7. Accessibility Requirements (G-ACC)

### 7.1 Visual

🟢 **[G-ACC-VIS-001]** MVP
When 텍스트가 표시되면, 시스템은 **SHALL** 색상 대비 WCAG AA 기준 (4.5:1 이상)을 충족해야 한다.

🟢 **[G-ACC-VIS-002]** MVP
When 폰트 크기가 설정되면, 시스템은 **SHALL** 3단계 (표준, 큼,최대)를 제공해야 한다.

### 7.2 Motor

🟢 **[G-ACC-MOT-001]** MVP
When 터치 영역이 정의되면, 시스템은 **SHALL** 최소 48px x 48px를 보장해야 한다.

🟢 **[G-ACC-MOT-002]** MVP
When 버튼이 표시되면, 시스템은 **SHALL** 버튼 사이에 충분한 간격(8px+)을 두어야 한다.

### 7.3 Cognitive

🟢 **[G-ACC-COG-001]** MVP
When 화면이 전환되면, 시스템은 **SHALL** 이전 화면으로 쉽게 돌아갈 수 있는 내비게이션을 제공해야 한다.

🟢 **[G-ACC-COG-002]** MVP
When 작업이 완료되면, 시스템은 **SHALL** 성공 확인 메시지를 명확히 표시해야 한다.

🟢 **[G-ACC-COG-003]** MVP
When 오류가 발생하면, 시스템은 **SHALL** 단순 언어 + 재시도 방법을 안내해야 한다.

---

## 8. Quality Requirements (G-QUR)

### 8.1 Reliability

🔵 **[G-QUR-SENIOR-REL-001]** Core
While 시스템이 운영 중일 때, 시스템은 **SHALL** 장애 발생 시 평균 복구 시간(MTTR) 30분 이내를 유지해야 한다.

### 8.2 Maintainability

🟡 **[G-QUR-SENIOR-MAINT-001]** Product
When 코드가 작성되면, 시스템은 **SHOULD** 80% 이상의 테스트 커버리지를 유지해야 한다.

---

## 9. Test Requirements (G-TER)

### 9.1 TDD Workflow

1. **RED**: requirements.md에서 요구사항 ID(G-SFR-XXX) 확인 → 실패하는 테스트 작성
2. **GREEN**: 테스트를 통과하는 최소 코드 작성
3. **REFACTOR**: 코드 품질 개선

### 9.2 GIVEN-WHEN-THEN Scenarios

#### Scenario 1: 시니어 일자리 신청

- **Requirement**: [G-SFR-JOB-004]
- **GIVEN**: 시니어가 일자리 상세 화면에 있음
- **WHEN**: "신청할게요!" 버튼을 누름
- **THEN**: "신청되었어요!" 확인 화면이 표시되고, 가족에게 알림이 전송됨

#### Scenario 2: 음성으로 정부지원금 조회

- **Requirement**: [G-SFR-SENIOR-AI-002]
- **GIVEN**: 시니어가 AI 도우미 화면에 있음
- **WHEN**: "올해 정부지원금 얼마나 받아볼 수 있어요?"라고 말함
- **THEN**: 사용 가능한 지원금 목록이 음성으로 안내됨

#### Scenario 3: 가족 대시보드 확인

- **Requirement**: [G-SFR-FAMILY-003]
- **GIVEN**: 가족이 대시보드에 접속함
- **WHEN**: 부모님(시니어)의 현황을 확인함
- **THEN**: 일한 날 수, 수입 요약, 최근 안부가 표시됨

#### Scenario 4: 접근성 폰트 크기 설정

- **Requirement**: [G-SIR-SENIOR-UI-002]
- **GIVEN**: 시니어가 설정 화면에 있음
- **WHEN**: 폰트 크기를 "크게"로 변경함
- **THEN**: 전체 앱의 폰트 크기가 18px에서 22px로 변경됨

---

## 10. Constraints (G-COR)

### 10.1 Technical Constraints

- 모바일 우선 (React Native — iOS/Android 네이티브 앱)
- 저사양 기기 호환 (2GB RAM 이하 고려)
- 오프라인 상황에서의 기본 기능 보장

### 10.2 Business Constraints

- 공공サービス — 수익보다 접근성/신뢰성이 우선
- 개인정보보호법 (고령자 특화 데이터)
- 정부인증 / 전자정부 프레임워크 v5 준수 필요

---

## 11. Assumptions

- 시니어의，대부분는 스마트폰기본 기능만 사용 가능
- 가족(부양자)는 40-50대로 디지털에 익숙함
- 공공일자리는 1일 알바, 단순직 중심 (정규직 아님)
- AI 도우미는 외부 LLM API 활용 (자체 개발 불필요)

---

## 추적 가능성 (Requirements Traceability Matrix)

| 요구사항 ID | 설계 컴포넌트 | 테스트 파일 | 상태 |
|-------------|------------------|-----------|------|
| G-SFR-AUTH-001 | AuthService | tests/auth_test.rs | Draft |
| G-SFR-JOB-001 | JobService | tests/job_test.rs | Draft |
| G-SFR-JOB-004 | ApplicationService | tests/application_test.rs | Draft |
| G-SFR-SENIOR-AI-001 | AIService | tests/ai_test.rs | Draft |
| G-SFR-FAMILY-003 | FamilyService | tests/family_test.rs | Draft |
| G-SIR-SENIOR-UI-001 | UI Components | tests/accessibility_test.rs | Draft |
| G-ACC-VIS-001 | Design Tokens | tests/accessibility_test.rs | Draft |

---

## Tier Classification

| 아이콘 | 티어 | RFC 2119 | 설명 |
|--------|------|----------|------|
| 🟢 | MVP | SHALL | 필수 구현 |
| 🔵 | Core | SHALL | 핵심 기능 |
| 🟡 | Product | SHOULD | 권장 기능 |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-04-24 | FDE Agent | Initial draft from FDE brainstorm |
