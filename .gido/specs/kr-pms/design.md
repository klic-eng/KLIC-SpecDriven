---
id: kr-pms-design
title: "한국형 건설 프로젝트 관리 시스템 설계 문서"
version: "1.0.0"
type: design
status: draft
created: "2026-04-17"
updated: "2026-04-17"
spec_id: kr-pms
depends: [kr-pms]
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  diagram_tool: mermaid
tags: [design, architecture, kr-pms]
---

# 한국형 건설 프로젝트 관리 시스템 설계 문서

> Spec: kr-pms | Version: 1.0.0 | Status: Draft

## 1. 시스템 아키텍처 개요

> **관련 요구사항**: G-ECR-ARCH-001, G-ECR-ARCH-002, G-SFR-INT-001

```mermaid
graph TB
    subgraph "내부망 (공단)"
        GW[API Gateway]
        AUTH[auth-service]
        SCH[schedule-service]
        DOC[document-service]
        PAY[payment-service]
        PFI[pfi-service]
        CODE[code-service]
        INTEG[integration-service]
        DB[(PostgreSQL)]
    end

    subgraph "외부망"
        P6[Primavera P6]
        LAPIS[LAPIS]
        XSOFT[X-Soft 문서관리]
        EPMS[EPMS]
        CPMS[CPMS]
        EDI[KR전자조달]
    end

    GW --> AUTH
    GW --> SCH
    GW --> DOC
    GW --> PAY
    GW --> PFI
    GW --> CODE
    GW --> INTEG

    SCH --> P6
    INTEG --> LAPIS
    DOC --> XSOFT
    INTEG --> EPMS
    INTEG --> CPMS
    PAY --> EDI

    AUTH --> DB
    SCH --> DB
    DOC --> DB
    PAY --> DB
    PFI --> DB
    CODE --> DB
```

## 2. MSA 서비스 분할

> **관련 요구사항**: G-ECR-ARCH-001 (MSA 구조), G-SFR-AUT-001 (auth), G-SFR-SCH-001 (schedule), G-SFR-DOC-001 (document), G-SFR-PAY-001 (payment), G-SFR-PFI-001 (PFI), G-SFR-COD-001 (code), G-SFR-INT-001 (integration)

### 2.1 서비스 목록

| 서비스 | 포트 | 도메인 | 주요 책임 | 관련 요구사항 |
|--------|------|--------|----------|
| gateway | 8080 | 공통 | 라우팅, 내부망/외부망 분리, 인증 프록시 | G-ECR-ARCH-002 |
| auth-service | 8081 | 권한 관리 | RBAC, 역할별 접근 제어, 감사 로그 | G-SFR-AUT-001, G-SFR-AUT-002, G-SER-AUD-001 |
| schedule-service | 8082 | 공정 관리 | P6/MSP 연계, 신호등, 부진 공정 집계 | G-SFR-SCH-001 ~ G-SFR-SCH-006 |
| document-service | 8083 | 문서 관리 | X-Soft 연동, 준공도서, 기록물, OCR | G-SFR-DOC-001 ~ G-SFR-DOC-005 |
| payment-service | 8084 | 기성 관리 | 청구/승인 워크플로우, 퇴직자 고용 현황 | G-SFR-PAY-001 ~ G-SFR-PAY-004 |
| pfi-service | 8085 | 민자사업 | 5단계 프로세스, 현황 정보, 실적 관리 | G-SFR-PFI-001 ~ G-SFR-PFI-005 |
| code-service | 8086 | 코드 체계 | PIN 코드 매핑, 그룹/하위 코드, 통합 검색 | G-SFR-COD-001 ~ G-SFR-COD-003 |
| integration-service | 8087 | 시스템 연계 | EPMS/CPMS/LAPIS/전자조달 연동 | G-SFR-INT-001 ~ G-SFR-INT-005 |

### 2.2 서비스 간 통신

- **동기**: REST API (서비스 간 직접 호출)
- **비동기**: 이벤트 브로커 (공정 상태 변경 → 대시보드 갱신)
- **외부 연계**: integration-service가 단일 진입점

## 3. 도메인 모델 (DDD)

> **관련 요구사항**: G-DAR-DATA-001 (데이터 구조), G-DAR-DATA-002 (통합 뷰), G-SFR-INT-002 (EPMS/CPMS 통합)

### 3.1 Bounded Context

```mermaid
graph LR
    subgraph "공정 관리 Context"
        Project --> Schedule
        Schedule --> Activity
        Activity --> SignalLight
    end

    subgraph "문서 관리 Context"
        Document --> Category
        Document --> ApprovalFlow
        CompletionDoc --> Metadata
    end

    subgraph "기성 관리 Context"
        Contract --> PaymentClaim
        PaymentClaim --> Approval
        PaymentClaim --> RetireeStatus
    end

    subgraph "민자사업 Context"
        PFIBusiness --> Phase[5단계]
        Phase --> Deliverable
        PFIBusiness --> SPCCorp
    end

    subgraph "코드 체계 Context"
        PINCode --> Mapping
        GroupCode --> SubCode
        Mapping --> UnifiedSearch
    end
```

### 3.2 핵심 Entity

| Entity | 속성 | 서비스 | 관련 요구사항 |
|--------|------|--------|
| Project | id, name, pin_code, status, group_code | schedule-service | G-SFR-SCH-001 |
| Schedule | project_id, wbs_code, plan_date, actual_date, progress_rate | schedule-service | G-SFR-SCH-001, G-SFR-SCH-002 |
| Activity | schedule_id, name, start_date, end_date, delay_rate, signal | schedule-service | G-SFR-SCH-001 |
| Document | id, category, status, version, created_by, xsoft_ref | document-service | G-SFR-DOC-001, G-SFR-DOC-003 |
| CompletionDoc | document_id, phase, submission_deadline, ocr_status | document-service | G-SFR-DOC-002, G-SFR-DOC-004 |
| Contract | id, contractor, amount, edisourcing_ref, start_date, end_date | payment-service | G-SFR-PAY-001, G-SFR-PAY-002 |
| PaymentClaim | contract_id, claim_date, amount, status, retiree_table | payment-service | G-SFR-PAY-001 |
| PFIBusiness | id, spc_name, phase, start_date, operation_years | pfi-service | G-SFR-PFI-001, G-SFR-PFI-002 |
| PINCode | code, type(자체/공단), mapped_code, project_ref | code-service | G-SFR-COD-001 |

## 4. 데이터베이스 설계

> **관련 요구사항**: G-DAR-DATA-001 (스키마 구조), G-DAR-DATA-002 (통합 뷰), G-SFR-INT-002 (EPMS/CPMS 통합)

### 4.1 EPMS/CPMS 논리적 통합 전략

- **물리적 분리**: EPMS 스키마, CPMS 스키마, PFI 스키마를 개별 유지
- **코드 체계 공유**: code-service가 공통 코드 매핑 테이블 관리
- **통합 뷰**: 대시보드는 코드 매핑 기반으로 3개 스키마 데이터 통합 조회

### 4.2 스키마 구조

```
kr_pms/
├── auth/          # 권한 관리 (users, roles, permissions, audit_log)
├── schedule/      # 공정 관리 (projects, schedules, activities, signals)
├── document/      # 문서 관리 (documents, categories, approvals, completion_docs)
├── payment/       # 기성 관리 (contracts, claims, approvals, retiree_status)
├── pfi/           # 민자사업 (businesses, phases, deliverables, spc_info)
├── code/          # 코드 체계 (pin_codes, mappings, group_codes)
└── integration/   # 연계 로그 (sync_history, mapping_errors)
```

## 5. 외부 시스템 연계 설계

> **관련 요구사항**: G-SFR-SCH-001 (P6 파일), G-SFR-SCH-003 (P6 API), G-SFR-INT-001 (네트워크 분리), G-SFR-INT-002 (EPMS/CPMS), G-SFR-INT-003 (LAPIS), G-SFR-INT-004 (계정 유지), G-SFR-PAY-002 (KR전자조달)

### 5.1 P6 연계 아키텍처

```mermaid
sequenceDiagram
    participant U as 공정 관리자
    participant SCH as schedule-service
    participant P6 as Primavera P6
    participant DB as PostgreSQL

    Note over U,P6: 파일 업로드 모드 (MVP)
    U->>SCH: P6 .xer 파일 업로드
    SCH->>SCH: XER/XML 파싱
    SCH->>DB: WBS + 공정 데이터 저장
    SCH->>U: 신호등 대시보드

    Note over U,P6: API 연계 모드 (Core)
    SCH->>P6: REST API (일자/공정율 전송)
    P6-->>SCH: 처리 결과 응답
    SCH->>DB: 결과 반영
```

### 5.2 연계 매핑 (LAPIS ↔ 공단)

| 공단 코드 | LAPIS 코드 | 매핑 레벨 | 비고 |
|-----------|-----------|----------|------|
| Level 1 (3자리) | LAPIS 코드 A | 그룹 코드 | 유효 2자리 + 예비 1자리 |
| Level 2 (2자리) | LAPIS 코드 B | 하위 코드 | 사업별 세부 |

## 6. 보안 설계

> **관련 요구사항**: G-SER-NET-001 (네트워크 분리), G-SER-ENC-001 (암호화), G-SER-AUTH-001 (인증), G-SER-AUD-001 (감사 로그), G-SFR-AUT-001 (RBAC)

### 6.1 네트워크 분리

```mermaid
graph LR
    subgraph "내부망 (보안구역)"
        APIGW[API Gateway]
        SVC[MSA Services]
        DB[(PostgreSQL)]
    end

    subgraph "DMZ"
        PROXY[연계 Proxy]
    end

    subgraph "외부망"
        EXT[외부 시스템]
    end

    APIGW --> SVC --> DB
    SVC --> PROXY --> EXT
```

### 6.2 RBAC 매트릭스

| 리소스 | 공단 | 감리단 | SPC | 시공사 |
|--------|------|--------|-----|--------|
| 대시보드 | 전체 조회 | 담당 프로젝트 | 담당 사업 | 담당 공사 |
| 공정 현황 | 조회 + 승인 | 조회 + 검토 | - | 등록 |
| 문서 | 전체 조회 + 승인 | 조회 + 검토 | 등록 | 등록 |
| 기성금 | 조회 + 최종 승인 | 검토 | - | 신청 |
| 민자사업 | 전체 조회 + 최종 승인 | 조회 | 등록 + 관리 | - |

## 7. UI/UX 설계

> **관련 요구사항**: G-SIR-UI-001 (대시보드), G-SIR-UI-002 (변경 비교), G-QUR-USAB-001 (사용성), G-PER-RES-001 (응답 속도)

### 7.1 대시보드 구성

- **통합 현황**: EPMS/CPMS/민자 3개 시스템 통합 카드
- **공정 신호등**: R/G/Y 기반 부진 공정 즉시 식별
- **기성 현황**: 청구→승인→지급 파이프라인
- **문서 현황**: 준공도서 제출 현황 (60일 카운트다운)

### 7.2 변경 전후 비교 표시

- 기존 문제점(빨간색) → 개선 결과(초록색) 하이라이트
- 심사위원이 질문 없이 파악 가능하도록 시각적 강조

## 8. 기술 스택

> **관련 요구사항**: G-STR-WEB-001 (웹 표준), G-STR-FRAME-001 (프레임워크), G-ECR-ARCH-001 (MSA 구조)

| Layer | 기술 | 버전 |
|-------|------|------|
| Backend | 전자정부 프레임워크 (Spring Boot) | v5.0 |
| Runtime | JDK | 17 |
| Frontend | React + Vite + Tailwind CSS | 19 / 5.x / 4.x |
| Database | PostgreSQL | 15+ |
| Message | Kafka 또는 RabbitMQ | - |
| Container | Docker | - |
| API Docs | Swagger/OpenAPI | 3.0 |
| CI/CD | Jenkins | - |

## 9. Requirements Traceability Matrix (설계 → 요구사항)

| 설계 섹션 | 요구사항 ID | 설계 요소 | 구현 상태 |
|-----------|------------|----------|----------|
| §2 MSA 서비스 | G-ECR-ARCH-001 | MSA 서비스 8개 분할 | 설계 완료 |
| §2 MSA 서비스 | G-ECR-ARCH-002 | 내부망/외부망 분리 | 설계 완료 |
| §2 auth-service | G-SFR-AUT-001 | RBAC 4역할 | 설계 완료 |
| §2 auth-service | G-SFR-AUT-002 | 메뉴 단위 접근 제어 | 설계 완료 |
| §2 auth-service | G-SER-AUD-001 | 감사 로그 | 설계 완료 |
| §2 schedule-service | G-SFR-SCH-001 | P6 파일 파서 + 신호등 | 설계 완료 |
| §2 schedule-service | G-SFR-SCH-002 | CC 파일 생성 | 설계 완료 |
| §2 schedule-service | G-SFR-SCH-003 | P6 REST API 어댑터 | 설계 완료 |
| §2 schedule-service | G-SFR-SCH-005 | MSP .mpp 지원 | 설계 완료 |
| §2 document-service | G-SFR-DOC-001 | 카테고리/검색/결재 | 설계 완료 |
| §2 document-service | G-SFR-DOC-002 | 준공도서 분류 + 60일 관리 | 설계 완료 |
| §2 document-service | G-SFR-DOC-003 | 기록물 vs 일반 분류 | 설계 완료 |
| §2 document-service | G-SFR-DOC-004 | OCR 메타데이터 추출 | 설계 완료 |
| §2 payment-service | G-SFR-PAY-001 | 기성 프로세스 + 퇴직자 | 설계 완료 |
| §2 payment-service | G-SFR-PAY-002 | KR전자조달 동기화 | 설계 완료 |
| §2 pfi-service | G-SFR-PFI-001 | 5단계 상태머신 | 설계 완료 |
| §2 pfi-service | G-SFR-PFI-002 | 단계별 산출물 | 설계 완료 |
| §2 code-service | G-SFR-COD-001 | PIN 이원화 + 통합 검색 | 설계 완료 |
| §2 code-service | G-SFR-COD-002 | 그룹/하위 코드 계층 | 설계 완료 |
| §2 integration-service | G-SFR-INT-001 | 네트워크 분리 게이트웨이 | 설계 완료 |
| §2 integration-service | G-SFR-INT-002 | EPMS/CPMS 논리 통합 | 설계 완료 |
| §2 integration-service | G-SFR-INT-003 | LAPIS 매핑 | 설계 완료 |
| §2 integration-service | G-SFR-INT-004 | CPMS 계정 연장 | 설계 완료 |
| §3 DDD Entity | G-DAR-DATA-001 | 9개 핵심 Entity 정의 | 설계 완료 |
| §3 DDD Entity | G-DAR-DATA-002 | 통합 뷰 지원 | 설계 완료 |
| §4 DB 스키마 | G-DAR-DATA-001 | 7 스키마 분리 | 설계 완료 |
| §5 P6 연계 | G-SFR-SCH-001 | 파일 업로드 모드 | 설계 완료 |
| §5 P6 연계 | G-SFR-SCH-003 | API 연계 모드 | 설계 완료 |
| §5 LAPIS 매핑 | G-SFR-INT-003 | Level 1-2 매핑 | 설계 완료 |
| §6 네트워크 | G-SER-NET-001 | 내부/DMZ/외부 분리 | 설계 완료 |
| §6 암호화 | G-SER-ENC-001 | TLS 통신 | 설계 완료 |
| §6 RBAC | G-SER-AUTH-001 | 4역할 매트릭스 | 설계 완료 |
| §7 대시보드 | G-SIR-UI-001 | 통합 현황 카드 | 설계 완료 |
| §7 변경 비교 | G-SIR-UI-002 | Before/After 하이라이트 | 설계 완료 |
| §7 응답 속도 | G-PER-RES-001 | Redis 캐싱 3초 이내 | 설계 완료 |
| §8 기술 스택 | G-STR-FRAME-001 | eGovFrame v5 + React 19 | 설계 완료 |
| §8 기술 스택 | G-STR-WEB-001 | OpenAPI 3.0 | 설계 완료 |
