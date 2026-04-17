---
spec_id: "kr-pms"
version: "2.0.0"
title: "한국형 건설 프로젝트 관리 시스템"
title_en: "Korean Construction Project Management System"
status: draft
priority: high
created_at: "2026-04-16"
updated_at: "2026-04-16"

requirements:
  functional:
    # 공정 관리 (6)
    - { id: G-SFR-SCH-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SCH-002, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-SCH-003, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-SCH-004, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-SCH-005, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-SCH-006, tier: Product, priority: MAY, status: pending }
    # 문서 관리 (5)
    - { id: G-SFR-DOC-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-DOC-002, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-DOC-003, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-DOC-004, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-DOC-005, tier: Product, priority: MAY, status: pending }
    # 기성 관리 (4)
    - { id: G-SFR-PAY-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-PAY-002, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-PAY-003, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-PAY-004, tier: Product, priority: MAY, status: pending }
    # 민자 사업 관리 (5)
    - { id: G-SFR-PFI-001, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-PFI-002, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-PFI-003, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-PFI-004, tier: Product, priority: SHOULD, status: pending }
    - { id: G-SFR-PFI-005, tier: Product, priority: MAY, status: pending }
    # 시스템 연계 (5)
    - { id: G-SFR-INT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-INT-002, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-INT-003, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-INT-004, tier: Core, priority: SHOULD, status: pending }
    - { id: G-SFR-INT-005, tier: Product, priority: MAY, status: pending }
    # 코드 체계 (3)
    - { id: G-SFR-COD-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-COD-002, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-COD-003, tier: Core, priority: SHOULD, status: pending }
    # 권한 관리 (3)
    - { id: G-SFR-AUT-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-AUT-002, tier: Core, priority: MUST, status: pending }
    - { id: G-SFR-AUT-003, tier: Core, priority: SHOULD, status: pending }
---

# 한국형 건설 프로젝트 관리 시스템 Requirements

> Spec: kr-pms
> Version: 2.0.0
> Created: 2026-04-16
> Status: Draft

## 도메인 개요

**KR-PMS**는 한국 건설 공공기관(공단)의 민자사업(PFI) 및 감리 업무를 지원하는 건설 프로젝트 관리 시스템이다.

### 용어 정의 (Glossary)

| 용어 | 설명 |
|------|------|
| **공단** | 한국건설공단 등 공공발주기관 |
| **민자사업** | 민간투자사업 (PFI/BTO/BOT). 계획→계약→시공→준공→운영 5단계, 최대 30년 |
| **SPC** | 민자사업 특수목적회사 (시공사가 설립) |
| **감리단** | 공단이 위임한 건설 감리 조직 |
| **시공사** | 실제 시공을 수행하는 건설사 |
| **EPMS** | Engineering PMS — 설계 단계 관리 |
| **CPMS** | Construction PMS — 시공 단계 관리 |
| **P6 (Primavera P6)** | Oracle 건설 공정 관리 S/W. 현업 표준 |
| **MSP (MS Project)** | Microsoft Project. P6 대안 (비용 저렴) |
| **기성관리** | 공사 진행률 기반 대금 지급 관리 |
| **준공도서** | 공사 완료 후 제출하는 산출물 문서 |
| **PIN 코드** | 프로젝트 식별 번호 체계 |
| **라피스 (LAPIS)** | 외부 건설 데이터 관리 시스템 |
| **X-Soft (엑스소프트)** | 문서관리 솔루션 제공사 |
| **ISR/ISMP** | 정보화전략계획 / 정보화기획 |

### 역할 체계

```
┌──────────────────────────────────────────────┐
│                  공단 (최종 승인)              │
├──────────────────────────────────────────────┤
│         감리단 (검토 · 감리)                   │
├───────────────┬──────────────────────────────┤
│     SPC       │        시공사                │
│  (사업관리)    │     (시공 수행)               │
└───────────────┴──────────────────────────────┘
```

---

## EARS + RFC 2119 형식 가이드 <!-- collapsible -->

### EARS 패턴

| 패턴 | 구조 | 예시 |
|------|------|------|
| **When** (이벤트) | When <이벤트>, the <시스템> **SHALL** <반응> | When P6 파일이 업로드되면, 시스템은 **SHALL** WBS 매핑을 수행해야 한다 |
| **While** (상태) | While <상태>, the <시스템> **SHALL** <반응> | While 민자사업이 운영 단계일 때, 시스템은 **SHALL** 실적 데이터를 관리해야 한다 |
| **Where** (옵션) | Where <옵션>, the <시스템> **MAY** <반응> | Where MSP 옵션이 선택된 경우, 시스템은 **MAY** MSP 파일을 지원할 수 있다 |
| **If-Then** (조건) | If <조건> then the <시스템> **SHALL** <반응> | If 공정 지연률이 15% 초과면, 시스템은 **SHALL** Red 신호를 표시해야 한다 |

### RFC 2119 키워드

| 키워드 | 위치 | 의미 | 티어 |
|--------|------|------|------|
| **SHALL** | 시스템 뒤, 동사 앞 | 필수 (= MUST) | MVP, Core |
| **SHALL NOT** | 시스템 뒤, 동사 앞 | 금지 (= MUST NOT) | MVP, Core |
| **SHOULD** | 시스템 뒤, 동사 앞 | 권장 | Product |
| **MAY** | 시스템 뒤, 동사 앞 | 선택 | RFP |

<!-- end-collapsible -->

---

## Context

### Current State

- **기존 시스템**: CPMS, EPMS 개별 운영. 코드 체계 분리. P6 파일 수동 연계
- **인프라**: 공단 내부망, KR전자조달 시스템, LAPIS 외부 연계
- **문제점**:
  - EPMS/CPMS 데이터 분리로 통합 모니터링 불가
  - P6 연계가 파일 업로드 방식에 머물러 있음
  - 민자사업 관리 범위 불명확 (감리 vs 전체 사업관리)
  - 준공도서 분류 체계 미비, 공사 종료 후 계정 소멸로 제출 불가
  - 기성금 처리와 퇴직자 고용 현황 관리 수동화
  - 코드 체계가 공단/라피스 간 상이하여 매핑 불가

### Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| **전자정부 프레임워크** | **v5.0** | **공공 표준 프레임워크 (Spring Boot 3 + JDK 17)** |
| Primavera P6 | 21+ | 공정 관리 표준 S/W |
| MS Project | 2021+ | 공정 관리 (비용 대안) |
| X-Soft 문서관리 | - | 준공도서/기록물 관리 솔루션 |
| LAPIS | - | 외부 건설 데이터 연계 |
| KR전자조달 | - | 계약 정보 연계 |
| OCR Engine | Tesseract 5+ | 문서 데이터화 |

### Related Files

> 추적가능성(RTM)을 위한 요구사항-코드 매핑

| File Path | Relationship | Notes |
|-----------|--------------|-------|
| `services/schedule-service/` | created | 공정 관리 MSA 서비스 |
| `services/document-service/` | created | 문서 관리 MSA 서비스 |
| `services/payment-service/` | created | 기성 관리 MSA 서비스 |
| `services/pfi-service/` | created | 민자사업 관리 MSA 서비스 |
| `services/integration-service/` | created | 외부 시스템 연계 서비스 |
| `services/code-service/` | created | 코드 체계 관리 서비스 |
| `services/auth-service/` | created | 권한 관리 독립 서비스 |
| `services/gateway/` | created | API 게이트웨이 (내부망/외부망 분리) |

---

## Overview

### Purpose

한국 건설 공공기관의 민자사업(PFI) 및 감리 업무를 통합 지원하는 건설 프로젝트 관리 시스템. EPMS/CPMS 분리 운영의 한계를 극복하고, 공정·문서·기성·민자사업 관리를 MSA 기반으로 통합.

### Scope

- **In Scope**: 공정 관리(P6/MSP 연계), 문서 관리(X-Soft 연동), 기성 관리, 민자사업 5단계 관리, 코드 체계 통합, EPMS/CPMS 논리적 통합, 권한 관리
- **Out of Scope**: BIM 모델링, 설계 CAD 도구, 인사/급여 관리, 회계 시스템 자체, 국토부 직접 연계 (Product 단계)

### User Stories

- **US-001**: As a 공단 관리자, I want 통합 대시보드에서 전체 사업 현황을 조회한다, So that 3개 시스템(EPMS/CPMS/민자)을 통합 모니터링할 수 있다
- **US-002**: As a 감리단, I want P6 파일을 업로드하여 공정 지연을 즉시 파악한다, So that 부진 공정을 조기 발견할 수 있다
- **US-003**: As a 시공사, I want 기성금 청구 시 퇴직자 고용 현황을 자동 생성한다, So that 수동 입력을 제거할 수 있다
- **US-004**: As a SPC 담당자, I want 민자사업 5단계 산출물을 이력 관리한다, So that 30년 장기 추적이 가능하다
- **US-005**: As a 공단 관리자, I want PIN 코드로 사업을 통합 검색한다, So that 코드 체계 불일치를 해소할 수 있다
- **US-006**: As a 감리단, I want 준공도서를 단계별 분류 체계로 관리한다, So that 60일 이내 제출 관리가 가능하다
- **US-007**: As a Developer, I want Red-Green-Refactor TDD 사이클로 개발한다, So that 품질 보증이 자동화된다

### Stakeholders

| Role | Name | Responsibility |
|------|------|----------------|
| Product Owner | 공단 IT/Software PM | 요구사항 승인 |
| 건설/인프라 PM | | 도메인 전문성 제공 |
| Tech Lead | | MSA 아키텍처 설계 |
| Developer | | 전자정부 프레임워크 기반 구현 |
| QA | | GIVEN-WHEN-THEN 시나리오 테스트 |
| 현업 담당자 | 공단/감리단/SPC/시공사 | UAT & Feedback |

---

## 0. 헌법 준수 (G-COR-CONST)

🟢 **[G-COR-CONST-001]** MVP
When 개발자가 새로운 기능을 구현하면, 시스템은 **SHALL** 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다.
- K-TDD-001 준수

🟢 **[G-COR-CONST-002]** MVP
When 코드가 머지 요청되면, 시스템은 **SHALL** 해당 기능에 대한 테스트 존재 여부를 검증해야 한다.
- K-TDD-002 준수

🟢 **[G-COR-CONST-003]** MVP
When 기능을 구현하면, 시스템은 **SHALL** 이 requirements.md에 명시된 요구사항만 구현해야 한다.
- K-SPEC-001 준수

🟢 **[G-COR-CONST-004]** MVP
When AI 기능이 사용자 데이터를 처리하면, 시스템은 **SHALL** 고영향 AI 여부를 평가하고 해당 시 사용자에게 고지해야 한다.
- KLAW_001, KLAW_002 준수

🟢 **[G-COR-CONST-005]** MVP
When 시스템이 사용자 입력을 받으면, 시스템은 **SHALL NOT** 개인정보(주민등록번호, 카드번호 등) 및 기밀정보를 AI에 전달해야 한다.
- KLAW_024-030 준수

---

## 1. Functional Requirements (G-SFR)

### 1.1 공정 관리 (Schedule Management)

🟢 **[G-SFR-SCH-001]** MVP
When 사용자가 프리마베라(P6) 파일을 업로드하면, 시스템은 **SHALL** 작업-공정 매핑을 자동 수행하고 대시보드에 신호등(R/G/Y) 상태를 표시해야 한다.
- **Acceptance Criteria**:
  - [ ] P6 .xer/.xml 파일 파싱 및 WBS 자동 매핑
  - [ ] 공정 지연률 기반 신호등 자동 표시 (Green: ≤5%, Yellow: 5-15%, Red: >15%)
  - [ ] 부진 공정 현황 자동 집계

🟢 **[G-SFR-SCH-002]** MVP
When 공정 데이터가 연계되면, 시스템은 **SHALL** CPMS 양식으로 CC 파일을 생성하고, 프리마베라에 입력 후 결과값을 재업로드하는 워크플로우를 지원해야 한다.

🔵 **[G-SFR-SCH-003]** Core
When P6 API 연계가 활성화되면, 시스템은 **SHALL** 가상 웹 서버를 통해 P6와 직접 데이터 송수신(API)을 수행해야 한다.
- **Acceptance Criteria**:
  - [ ] REST API 기반 P6 데이터 송수신
  - [ ] 일자, 공정율 등 데이터 항목 전달
  - [ ] P6 응답 데이터를 시스템 공정 현황에 반영

🔵 **[G-SFR-SCH-004]** Core
When 공정 관리자가 공정 현황을 조회하면, 시스템은 **SHALL** 전체 프로세스 흐름과 업무별 주요 기능을 통합하여 표시해야 한다.
- 부진 공정 현황 포함
- 휴일 공사: 승인 프로세스, 시행 프로세스, 긴급 수행 사후 승인 프로세스 구분

🔵 **[G-SFR-SCH-005]** Core
Where MSP(MS Project) 옵션이 선택된 경우, 시스템은 **SHOULD** MSP 파일(.mpp) 연계를 P6와 동등하게 지원해야 한다.
- 비용 문제로 MSP 대안 고려 가능. 단 현업은 P6 선호.

🔴 **[G-SFR-SCH-006]** Product
Where 공정 시뮬레이션이 요청되면, 시스템은 **MAY** 공정 변경 시나리오 분석 기능을 제공할 수 있다.

### 1.2 문서 관리 (Document Management)

🟢 **[G-SFR-DOC-001]** MVP
When 사용자가 문서를 등록하면, 시스템은 **SHALL** 카테고리 분류, 등록 안내, 통합 검색, 현황 정보 기능을 제공해야 한다.
- X-Soft 솔루션 연동
- 문서 결제, 접수, 발송 전체 프로세스 포함
- 임시 저장과 결재 2개 케이스 구분

🔵 **[G-SFR-DOC-002]** Core
When 준공도서가 등록되면, 시스템은 **SHALL** 메타데이터 기반 분류 체계를 적용하고 단계별 산출물로 관리해야 한다.
- 준공도서 분류 예시 제공
- 공사 완료 후 60일 이내 제출 관리
- 공단 임의 규정임을 명시

🔵 **[G-SFR-DOC-003]** Core
When 문서가 승인되면, 시스템은 **SHALL** 기록물로서 관리하고, 데이터가 아닌 중요 자료로 분류해야 한다.
- 기록물(법적 보존의무) vs 일반 데이터 구분
- 신규 수요 관리 대상 흐름 포함

🔵 **[G-SFR-DOC-004]** Core
When 준공 도서가 스캔되면, 시스템은 **SHOULD** OCR을 활용하여 데이터화하고 메타데이터를 추출해야 한다.
- AI 사업을 위한 별도 메타데이터 관리
- 잉크렛(Inklet) 수자원공사 준공도서 관리 경험 활용

🔴 **[G-SFR-DOC-005]** Product
Where 도면 관리가 요청되면, 시스템은 **MAY** 도서-도면 구분 관리와 버전 이력을 제공할 수 있다.

### 1.3 기성 관리 (Progress Payment Management)

🟢 **[G-SFR-PAY-001]** MVP
When 기성금 청구가 접수되면, 시스템은 **SHALL** 검사 청구→규정 검사 실시→완료 통보→기성금 신청 절차를 통합 관리해야 한다.
- **Acceptance Criteria**:
  - [ ] 기성 신청 시 퇴직자 고용 현황 표 자동 생성 (공단/철도공단 필수)
  - [ ] 기성금 청구 → 감독관 승인 → 지급 처리 흐름
  - [ ] 청년 감사 연계

🔵 **[G-SFR-PAY-002]** Core
When 계약 정보가 변경되면, 시스템은 **SHALL** CPMS에서 계약사 정보를 자동 동기화해야 한다.
- **개선사항** (기존 CPMS 미지원): 계약사 정보 변경 시에도 자동 반영
- KR전자조달 시스템에서 계약 정보 직접 연계

🔵 **[G-SFR-PAY-003]** Core
When 하도급 관리가 필요하면, 시스템은 **SHOULD** 하도급 계약, 실적 관리, 송금 처리를 통합 제공해야 한다.

🔴 **[G-SFR-PAY-004]** Product
Where 바이패스 데이터가 축적되면, 시스템은 **MAY** 바이패스 데이터를 정형화하여 분석 리포트를 제공할 수 있다.
- 현재 단순 적재 상태 → 데이터화 관리가 핵심 과제

### 1.4 민자 사업 관리 (PFI Management)

🔵 **[G-SFR-PFI-001]** Core
When 민자 사업이 등록되면, 시스템은 **SHALL** 5단계(계획→계약→시공→준공→운영) 프로세스를 관리하고 각 단계별 산출물을 추적해야 한다.
- 공단 역할: 최종 승인 (기획·계약은 SPC/시공사 담당)
- 감리 영역이 공단 핵심 역할. 전체 사업관리로 확장 위험 주의.
- 최소 범위: 감리 영역 / 최대 범위: 전체 사업 관리 — 명확히 제시 필요

🔵 **[G-SFR-PFI-002]** Core
When 민자 사업 정보가 등록되면, 시스템은 **SHALL** 사업 기본 정보, 자금 관리 정보, 사업 진행 정보를 현황 정보로 관리해야 한다.
- 계획/시공/운영 단계별 현황 정보 제공
- 과거 데이터(초기 사업) 포함 — SPC 운영사 보유 데이터

🔵 **[G-SFR-PFI-003]** Core
When 민자 사업이 장기(30년) 운영 단계에 진입하면, 시스템은 **SHOULD** 시작점 데이터를 기준 정보로 활용하고 운영 실적을 관리해야 한다.
- 기본 정보 + 국토부 타당성 조사: 약 1년 소요
- 건설: 1~2년 / 운영: 최대 30년

🟡 **[G-SFR-PFI-004]** Product
When 국토부 연계가 필요하면, 시스템은 **SHOULD** 지원금 산정 검토 체계를 온라인화해야 한다.
- 현재 오프라인 문서 교환 → API 연계 검토 (국토부 API 제공 여부 불확실)

🔴 **[G-SFR-PFI-005]** Product
Where 설계 변경이 발생하면, 시스템은 **MAY** 설계 변경 승인 프로세스를 디지털화할 수 있다.

### 1.5 시스템 연계 (System Integration)

🟢 **[G-SFR-INT-001]** MVP
When 시스템이 배포되면, 시스템은 **SHALL** 내부망(EPMS/CPMS/공정관리)과 외부망(LAPIS/BIM/문서관리)을 물리적으로 분리 구축해야 한다.

🔵 **[G-SFR-INT-002]** Core
When EPMS와 CPMS 데이터가 연계되면, 시스템은 **SHALL** 코드 체계를 공유하면서 데이터는 별도 관리하는 논리적 통합을 수행해야 한다.
- 물리적 통합이 아닌 논리적 통합
- 공단 코드 체계: Level 1 (3자리: 유효 2자리 + 예비 1자리) + Level (2자리)

🔵 **[G-SFR-INT-003]** Core
When 외부 시스템 연계가 수행되면, 시스템은 **SHALL** 라피스(LAPIS) 데이터 체계와의 매핑을 지원해야 한다.
- 라피스와 현재 데이터 체계 상이 → 구체적 예시 표현 필요
- 중간 성과 공유 절차와 데이터 명칭 명시

🔵 **[G-SFR-INT-004]** Core
When CPMS 계정이 생성되면, 시스템은 **SHOULD** 공사 종료 후에도 계정을 1-2개월 유지하여 준공도서 제출을 가능하게 해야 한다.
- **기존 문제**: 공사 종료 → 귀성 → CPMS 계정 삭제 → 60일 내 제출 불가
- **개선**: 계정 소멸 전 준공도서 제출 완료 지원

🔴 **[G-SFR-INT-005]** Product
Where 국토부 API가 제공되면, 시스템은 **MAY** 국토부 시스템과 직접 연계할 수 있다.

### 1.6 코드 체계 (Code System)

🟢 **[G-SFR-COD-001]** MVP
When 사업이 등록되면, 시스템은 **SHALL** PIN 코드(프로젝트 식별 번호)를 자체 관리 코드와 공단 관리 코드로 매핑하여 통합 검색에 활용해야 한다.
- **Acceptance Criteria**:
  - [ ] 자체 관리 PIN 코드 + 공단 관리 PIN 코드 이원화
  - [ ] PIN 코드 매핑을 통한 사업 정보 통합 검색
  - [ ] 계획 관리까지는 PIN 코드 하나만 사용

🔵 **[G-SFR-COD-002]** Core
When 업무가 분류되면, 시스템은 **SHALL** 그룹 코드(상위) + 하위 코드 체계로 업무 단계를 추적할 수 있어야 한다.
- 그룹 코드: 업무 영역 식별 (앞부분)
- 하위 코드: 사업별 세부 활동 추적
- SAP 담당자 + 민자 사업 담당자 공동 관리

🔵 **[G-SFR-COD-003]** Core
When 감리 영역에 자료가 등록되면, 시스템은 **SHOULD** 레벨별 코드를 부여하여 계층적 분류를 지원해야 한다.

### 1.7 권한 관리 (Access Control)

🟢 **[G-SFR-AUT-001]** MVP
When 사용자가 시스템에 접근하면, 시스템은 **SHALL** 역할별(공단/감리단/SPC/시공사) 권한을 적용하고 업무 도메인별 접근을 제어해야 한다.
- **Acceptance Criteria**:
  - [ ] 공단: 전체 조회 + 최종 승인
  - [ ] 감리단: 검토 + 감리 업무
  - [ ] SPC: 사업 관리 + 산출물 등록
  - [ ] 시공사: 시공 실적 등록

🔵 **[G-SFR-AUT-002]** Core
When MSA 서비스가 배포되면, 시스템은 **SHALL** 권한 관리를 독립 서비스로 구축하고 메뉴 단위 접근 제어를 수행해야 한다.

🔵 **[G-SFR-AUT-003]** Core
When 문서 관리자가 설정되면, 시스템은 **SHOULD** 문서별 권한(등록/조회/수정/승인)을 세부 제어해야 한다.

---

## 2. System & Deployment Requirements (G-ECR)

### 2.1 Architecture

🟢 **[G-ECR-ARCH-001]** MVP
When 시스템이 구축되면, 시스템은 **SHALL** MSA(마이크로서비스 아키텍처)로 구성해야 한다.
- 서비스 분류: 권한 관리, 문서 관리, 공정 관리, 기성 관리, 코드 관리
- 업무 도메인 영역은 메뉴 단위 MSA, 후속 독립 서비스 고려

🟢 **[G-ECR-ARCH-002]** MVP
When 네트워크가 구성되면, 시스템은 **SHALL** 내부망(공단 업무)과 외부망(연계 시스템)을 분리 구축해야 한다.
- 내부: EPMS, CPMS, 공정관리, 기성관리
- 외부: LAPIS, BIM, 문서관리(X-Soft), 중국문서관리

---

## 3. Data Requirements (G-DAR)

### 3.1 Data Model

🟢 **[G-DAR-DATA-001]** MVP
When 데이터가 저장되면, 시스템은 **SHALL** EPMS와 CPMS의 코드 체계를 공유하면서 데이터는 별도 저장하는 구조를 가져야 한다.

🔵 **[G-DAR-DATA-002]** Core
When 현황 정보가 조회되면, 시스템은 **SHALL** 3개 시스템(EPMS/CPMS/민자)을 통합 모니터링할 수 있어야 한다.

---

## 4. Interface Requirements (G-SIR)

🟢 **[G-SIR-UI-001]** MVP
When UI가 렌더링되면, 시스템은 **SHALL** 한국어 기본, 공정 신호등(R/G/Y), 대시보드 현황을 표시해야 한다.
- **중요**: 모호한 용어(프라임 프로젝트 플러스 99 등)에 주석/설명 필수
- 심사위원이 질문하지 않도록 명확한 표시

🟢 **[G-SIR-UI-002]** MVP
When 기존 시스템과 비교되면, 시스템은 **SHALL** 변경 전(문제점)과 변경 후(개선 결과)를 하이라이트로 명확히 표시해야 한다.
- 박스/색상 강조로 기능 개선 방안 표현
- 심사위원 파악을 위한 시각적 강조

---

## 5. Performance Requirements (G-PER)

🟢 **[G-PER-RES-001]** MVP
When 대시보드가 로드되면, 시스템은 **SHALL** 통합 모니터링 데이터를 3초 이내에 표시해야 한다.

🔵 **[G-PER-CON-001]** Core
While 시스템이 운영 중일 때, 시스템은 **SHALL** 50명의 동시 사용자를 지원해야 한다.
- 공단 + 감리단 + SPC + 시공사 동시 접속 기준

---

## 6. Security Requirements (G-SER)

### 6.1 Network Security

🟢 **[G-SER-NET-001]** MVP
When 외부 연계가 수행되면, 시스템은 **SHALL** 내부망과 외부망 간 보안 영역 분리를 유지해야 한다.

### 6.2 Encryption

🟢 **[G-SER-ENC-001]** MVP
When 데이터가 전송되면, 시스템은 **SHALL** TLS 1.2 이상으로 암호화해야 한다.
- 공단 폐쇄망 내부 통신 포함

### 6.3 Authentication

🟢 **[G-SER-AUTH-001]** MVP
When 보호된 엔드포인트에 접근하면, 시스템은 **SHALL** 역할 기반 인증(RBAC)을 요구해야 한다.
- 공단/감리단/SPC/시공사 4단계 역할 체계

### 6.4 Audit

🟢 **[G-SER-AUD-001]** MVP
When 감사가 요청되면, 시스템은 **SHALL** 모든 승인 이력과 문서 접근 기록을 보존해야 한다.
- **Acceptance Criteria**:
  - [ ] 로그에 사용자 ID, 타임스탬프, 작업 내용 포함
  - [ ] 로그는 변경 불가(append-only) 보장
  - [ ] 기록물 법적 보존의무 충족

---

## 7. Quality Requirements (G-QUR)

### 7.1 Usability

🔵 **[G-QUR-USAB-001]** Core
When 심사위원이 발표 자료를 검토하면, 시스템은 **SHALL** 모든 용어에 명확한 설명을 제공해야 한다.
- 전문 용어 주석, 시스템 구분 명시
- "프라임 프로젝트 플러스 99" 등 모호한 명칭에 대한 부연 설명 필수

### 7.2 Reliability

🔵 **[G-QUR-REL-001]** Core
While 시스템이 운영 중일 때, 시스템은 **SHALL** 99.5% 가용성을 유지해야 한다.
- 공단 업무시간(평일 09:00-18:00) 기준

### 7.3 Maintainability

🟡 **[G-QUR-MAINT-001]** Product
When 코드가 작성되면, 시스템은 **SHOULD** 80% 이상의 테스트 커버리지를 유지해야 한다.

---

## 8. Standards Requirements (G-STR)

### 8.1 Web Standards

🟢 **[G-STR-WEB-001]** MVP
When 웹 페이지가 제공되면, 시스템은 **SHALL** 한국어 기본 웹 접근성 준수해야 한다.
- 공공기관 웹 접근성 의무사항

### 8.2 Framework Standards

🟢 **[G-STR-FRAME-001]** MVP
When 백엔드가 개발되면, 시스템은 **SHALL** 전자정부 프레임워크 v5 (Spring Boot 3 + JDK 17)를 준수해야 한다.
- 공공사업 표준 프레임워크 의무 적용

### 8.3 Compliance Checklist

- [x] 전자정부 프레임워크 v5 준수
- [ ] NIA 표준 가이드라인 준수
- [ ] 개인정보보호법 준수 확인
- [ ] 공공기관 정보보안 가이드라인 준수
- [ ] 건설기술진흥법 관련 규정 준수

---

## 8. Constraints (G-COR)

### Technical Constraints

- 백엔드: **전자정부 프레임워크 v5** (Spring Boot 3 + JDK 17) — 공공사업 표준
- 프론트엔드: React 19 + Vite + Tailwind CSS
- 데이터베이스: PostgreSQL
- 아키텍처: **MSA** (마이크로서비스)
- 설계 방법론: **DDD** (도메인 주도 설계) — 공정, 문서, 기성, 민자, 코드체계를 도메인 경계로
- P6 API 연계 직접 구현 (서드파티 의존 최소화)
- X-Soft 솔루션 연동 (문서관리)

### Coding Convention

- **린트**: ESLint + Prettier (프론트엔드), Checkstyle + SpotBugs (백엔드)
- **네이밍 컨벤션**: Java — PascalCase(클래스)/camelCase(메서드)/snake_case(DB), TypeScript — camelCase/PascalCase
- **포맷 규칙**: 2칸 들여쓰기, 120자 줄 제한, K&R 브레이스 스타일
- **테스트 러너**: JUnit 5 (백엔드), Vitest (프론트엔드)

### Quality Gates

- **CI/CD**: GitHub Actions — PR 시 자동 빌드 + 테스트 실행
- **검증 기준**: 테스트 통과율 100%, 빌드 성공, Checkstyle 경고 0건
- **pre-commit**: lint-staged + husky — 커밋 전 포맷/린트 자동 실행
- **자동화 테스트**: 단위/통합/E2E 테스트 계층 분리

### Business Constraints

- 공단 내부망 배포 (폐쇄망)
- 민자사업 관리 범위: 감리 영역이 핵심, 전체 사업관리는 선택적 확장
- 제안서 기준 충족 최우선
- 심사위원(현업 담당자) 이해도 고려
- 장기 사업 (30년 운영) 데이터 보존

### 범위 설정 (최소/최대)

| 항목 | 최소 범위 | 최대 범위 |
|------|----------|----------|
| 민자 관리 | 감리 영역만 | 전체 사업 관리 |
| 공정 관리 | P6 파일 업로드 | P6 API 직접 연계 |
| 기성 관리 | 기본 청구/승인 | 하도급·퇴직자 통합 |
| 문서 관리 | 기록물 등록/조회 | OCR 데이터화 |

---

## 12. 사용자 피드백 및 UAT

### 피드백 수집 계획

- **UAT (User Acceptance Testing)**: 각 Phase 완료 후 현업 담당자(공단/감리단/SPC/시공사) 참여
- **피드백 채널**: 인터널 Jira + 월간 현업 미팅
- **UX 검증**: 대시보드 사용성 테스트 (심사위원 대상 파일럿)

### 사용자 인수 테스트 계획

| Phase | 대상 | 검증 항목 |
|-------|------|----------|
| Phase 1 (MVP) | 공단 관리자, 감리단 | 공정 신호등, 대시보드, 권한 |
| Phase 2 (Core) | SPC, 시공사 | 문서 관리, 기성 청구, 연계 |
| Phase 3 (Core) | 전체 역할 | 민자 5단계, 코드 체계, LAPIS |
| Phase 4 (Product) | 공단 IT | 고급 분석, 국토부 연계 |

---

## 13. Assumptions

- 전자정부 프레임워크 v5 호환 환경이 구축되어 있음
- P6 라이선스가 확보되어 있으며, 가상 웹 서버 구축이 가능함
- X-Soft 문서관리 솔루션 API 스펙이 제공됨
- 공단 내부망 인프라가 MSA 배포를 지원함
- 기존 EPMS/CPMS 데이터 마이그레이션이 가능한 상태임
- 현업 담당자(심사위원)가 제안서 기준에 익숙함
- KR전자조달 시스템 계약 정보 API 접근이 승인됨

---

## 추적 가능성 (Requirements Traceability Matrix)

| 요구사항 ID | 설계 컴포넌트 | MSA 서비스 | 테스트 파일 | 상태 |
|-------------|------------------|-----------|-------------|------|
| G-SFR-SCH-001 | P6 파일 파서 + 신호등 | schedule-service | tests/schedule_p6_test.rs | Draft |
| G-SFR-SCH-003 | P6 API 클라이언트 | schedule-service | tests/schedule_api_test.rs | Draft |
| G-SFR-DOC-001 | 문서 등록/결제 흐름 | document-service | tests/document_test.rs | Draft |
| G-SFR-DOC-002 | 준공도서 분류 체계 | document-service | tests/completion_doc_test.rs | Draft |
| G-SFR-PAY-001 | 기성 청구 워크플로우 | payment-service | tests/payment_test.rs | Draft |
| G-SFR-PFI-001 | 민자 5단계 프로세스 | pfi-service | tests/pfi_lifecycle_test.rs | Draft |
| G-SFR-INT-001 | 네트워크 분리 게이트웨이 | gateway | tests/gateway_test.rs | Draft |
| G-SFR-INT-003 | LAPIS 데이터 매핑 | integration-service | tests/lapis_mapping_test.rs | Draft |
| G-SFR-COD-001 | PIN 코드 매핑 | code-service | tests/code_mapping_test.rs | Draft |
| G-SFR-AUT-001 | RBAC 권한 관리 | auth-service | tests/auth_rbac_test.rs | Draft |
| G-SER-ENC-001 | TLS 설정 | infra | tests/security_test.rs | Draft |
| G-SER-AUTH-001 | AuthMiddleware | auth-service | tests/auth_test.rs | Draft |
| G-SER-AUD-001 | AuditLogger | audit-service | tests/audit_test.rs | Draft |
| G-STR-FRAME-001 | eGovFrame v5 준수 | 전체 | tests/compliance_test.rs | Draft |

---

## 9. Test Requirements (G-TER)

### 9.1 TDD Workflow (RED-GREEN-REFACTOR)

1. **RED**: requirements.md에서 요구사항 ID(G-SFR-XXX) 확인 → 실패하는 테스트 작성
2. **GREEN**: 테스트를 통과하는 최소 코드 작성
3. **REFACTOR**: 코드 품질 개선 (테스트 여전히 통과 확인)

### 9.2 테스트 전략 계층

| 계층 | 범위 | 도구 | 커버리지 목표 |
|------|------|------|-------------|
| 단위 테스트 | 개별 함수/클래스 | JUnit 5, Vitest | 80% 이상 |
| 통합 테스트 | 서비스 간 통신 | TestContainers, Spring Test | 주요 API 100% |
| E2E 테스트 | 사용자 시나리오 | Playwright | 핵심 흐름 100% |

### 9.3 커버리지 목표

- **전체 코드 커버리지**: 80% 이상 (G-QUR-MAINT-001)
- **보안 관련 코드**: 100% 커버리지 (G-SER-* 모든 항목)
- **공정 관리 도메인**: 90% 이상 (핵심 비즈니스 로직)

### 9.2 GIVEN-WHEN-THEN Scenarios

#### Scenario 1: P6 파일 업로드 → 신호등 표시

- **Requirement**: [G-SFR-SCH-001]
- **GIVEN**: 프로젝트에 P6 .xer 파일이 준비됨
- **WHEN**: 파일 업로드
- **THEN**: WBS 자동 매핑 + 공정별 신호등(R/G/Y) 표시 + 부진 공정 현황 집계

#### Scenario 2: P6 API 직접 연계 테스트

- **Requirement**: [G-SFR-SCH-003]
- **GIVEN**: 가상 웹 서버 구축 완료
- **WHEN**: 일자/공정율 데이터를 P6에 전달
- **THEN**: P6에서 데이터 수신 확인 → 시스템에 결과 반영

#### Scenario 3: 기성금 청구 + 퇴직자 고용 현황

- **Requirement**: [G-SFR-PAY-001]
- **GIVEN**: 검사 완료 통보된 공사 건
- **WHEN**: 기성금 신청
- **THEN**: 퇴직자 고용 현황 표 자동 생성 + 감독관 승인 요청

#### Scenario 4: EPMS/CPMS 논리적 통합 모니터링

- **Requirement**: [G-DAR-DATA-002]
- **GIVEN**: EPMS(설계) + CPMS(시공) + 민자 데이터 존재
- **WHEN**: 통합 대시보드 조회
- **THEN**: 3개 시스템 데이터가 코드 체계 기반으로 통합 표시

#### Scenario 5: 민자사업 5단계 산출물 관리

- **Requirement**: [G-SFR-PFI-001]
- **GIVEN**: 민자사업 등록 완료
- **WHEN**: 각 단계(계획→계약→시공→준공→운영) 산출물 등록
- **THEN**: 단계별 산출물 이력 추적 + 공단 최종 승인 대기

#### Scenario 6: PIN 코드 통합 검색

- **Requirement**: [G-SFR-COD-001]
- **GIVEN**: 자체 PIN 코드와 공단 PIN 코드가 매핑됨
- **WHEN**: 통합 검색 수행
- **THEN**: PIN 코드 매핑 기반으로 사업 정보 통합 조회

### 9.3 Unit Tests

🟢 **[G-TER-UNIT-001]** MVP
When 함수가 구현되면, 시스템은 **SHALL** 해당 함수에 대한 단위 테스트를 포함해야 한다.

### 9.4 Integration Tests

🔵 **[G-TER-INT-001]** Core
When MSA 서비스 간 연계가 구현되면, 시스템은 **SHALL** 통합 테스트를 포함해야 한다.
- EPMS/CPMS 데이터 통합, P6 API 연계, LAPIS 매핑 포함

---

## 10. Milestones (G-PMR)

| Milestone | Tier | Target | Key Deliverables |
|-----------|------|--------|-----------------|
| M1: 기반 구축 | MVP | Phase 1 | MSA 기반, 코드체계, 권한관리, P6 파일 연계, 기본 대시보드 |
| M2: 핵심 업무 | Core | Phase 2 | 공정 API 연계, 문서관리, 기성관리, EPMS/CPMS 통합 |
| M3: 민자 특화 | Core | Phase 3 | 민자 5단계, PIN 코드, 준공도서, OCR |
| M4: 확장 | Product | Phase 4 | 국토부 연계, 시뮬레이션, 바이패스 분석 |

### Risk Management

| Risk | Impact | Probability | Mitigation | Status |
|------|--------|-------------|------------|--------|
| P6 API 연계 불가 (가상 서버 구축 지연) | High | Medium | 파일 업로드 방식을 fallback으로 유지 | Open |
| 국토부 API 미제공 | Medium | High | 오프라인 문서 교환으로 대체, Product 티어로 후순위 | Open |
| 라피스 코드 체계 매핑 복잡도 | High | Medium | 구체적 예시 표현 사전 확보, 중간 성과 공유 | Open |
| 민자사업 관리 범위 과대 확장 | High | Medium | 감리 영역을 최소 범위로 명확히 설정 | Open |
| 공사 종료 후 계정 소멸 문제 | Medium | High | 계정 유지 기간 1-2개월 자동 연장 | Open |
| X-Soft 솔루션 연동 호환성 | Medium | Medium | 사전 연동 테스트, API 스펙 확보 | Open |

---

## 11. Support Requirements (G-PSR)

### 11.1 Documentation

🟢 **[G-PSR-DOC-001]** MVP
When 기능이 구현되면, 시스템은 **SHALL** 사용자 매뉴얼을 제공해야 한다.
- 공단/감리단/SPC/시공사 역할별 매뉴얼
- 건설 도메인 용어 해설서 포함

### 11.2 Feedback & UAT

- [ ] 현업 담당자(심사위원) 피드백 수렴 채널 구축
- [ ] UAT 계획 수립 (공단/감리단 참여)
- [ ] 파일럿 프로젝트 운영을 통한 사용자 의견 반영

---

## Tier Classification

| 아이콘 | 티어 | RFC 2119 | 설명 |
|--------|------|----------|------|
| 🟢 | MVP | SHALL | 필수 구현 |
| 🔵 | Core | SHALL | 핵심 기능 |
| 🟡 | Product | SHOULD | 권장 기능 |
| 🔴 | RFP | MAY | 선택 기능 |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | 2026-04-16 | | IT/Software PM 초안 |
| 2.0.0 | 2026-04-16 | | 건설/인프라 PM 도메인 전면 재작성 |
| 2.1.0 | 2026-04-17 | | 템플릿 대비 누락 섹션 보강 (Overview, G-STR, G-PSR, RTM 등) |
