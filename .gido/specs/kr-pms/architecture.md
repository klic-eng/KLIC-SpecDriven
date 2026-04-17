---
id: "kr-pms-design"
title: "한국형 건설 프로젝트 관리 시스템 설계"
version: "2.0.0"
type: design
status: draft
created: "2026-04-16"
updated: "2026-04-16"
spec_id: "kr-pms"
---

# 한국형 건설 프로젝트 관리 시스템 설계

> 스펙: kr-pms v2.0.0
> 도메인: 건설/인프라 프로젝트 관리
> 아키텍처: MSA (내부/외부 분리)
> 기술스택: 전자정부 프레임워크 v5 (Spring Boot 3 + JDK 17)
> 설계: DDD (Domain-Driven Design)

## 아키텍처 개요

### 시스템 컨텍스트 (Mermaid)

```mermaid
graph TB
    subgraph Internal["내부망 (공단)"]
        EPMS[EPMS<br/>설계관리]
        CPMS[CPMS<br/>시공관리]
        SCHED[공정관리<br/>P6/MSP]
        PAY[기성관리]
        DASH[통합 대시보드]
    end

    subgraph External["외부망 (연계)"]
        LAPIS[LAPIS<br/>건설데이터]
        XSOFT[X-Soft<br/>문서관리]
        BIM[BIM<br/>도면관리]
        PROCUR[KR전자조달]
        MLT[국토부]
    end

    subgraph PFI["민자사업 관리"]
        PFICORE[민자 5단계<br/>관리]
        CODE[코드체계<br/>PIN/업무코드]
        AUTH[권한관리<br/>MSA 독립]
    end

    DASH --> EPMS
    DASH --> CPMS
    DASH --> SCHED
    DASH --> PAY
    DASH --> PFICORE

    EPMS <-->|코드체계 공유| CPMS
    PAY <-->|계약정보| PROCUR
    SCHED <-->|API/파일| P6[(Primavera P6)]
    PFICORE <-->|데이터 매핑| LAPIS
    PFICORE <-->|문서연계| XSOFT
    PFICORE <-->|도면| BIM
```

### MSA 서비스 분류 (Mermaid)

```mermaid
graph TB
    subgraph Services["MSA 서비스 구성"]
        GW[API Gateway]

        subgraph Core["핵심 서비스"]
            AUTH_SVC[auth-service<br/>권한·인증]
            SCHED_SVC[schedule-service<br/>공정관리·P6연계]
            DOC_SVC[doc-service<br/>문서·준공도서]
            PAY_SVC[payment-service<br/>기성관리]
        end

        subgraph Domain["도메인 서비스"]
            PFI_SVC[pfi-service<br/>민자사업 관리]
            CODE_SVC[code-service<br/>코드체계·PIN]
            INTEG_SVC[integration-service<br/>외부연계]
        end

        subgraph Support["지원 서비스"]
            DASH_SVC[dashboard-service<br/>통합 대시보드]
            AUDIT_SVC[audit-service<br/>감사로그]
            OCR_SVC[ocr-service<br/>문서데이터화]
        end
    end

    GW --> AUTH_SVC
    GW --> SCHED_SVC
    GW --> DOC_SVC
    GW --> PAY_SVC
    GW --> PFI_SVC
    GW --> DASH_SVC
```

---

## 핵심 프로세스

### 민자사업 5단계 프로세스 (Mermaid)

```mermaid
stateDiagram-v2
    [*] --> 계획: 타당성 조사
    계획 --> 계약: 사업 승인
    계약 --> 시공: 착공
    시공 --> 준공: 공사 완료
    준공 --> 운영: 준공 검사 합격

    state 계획 {
        [*] --> 타당성조사
        타당성조사 --> 기본계획
        기본계획 --> 실시설계
    }

    state 시공 {
        [*] --> 공정관리
        공정관리 --> 품질관리
        품질관리 --> 안전관리
        안전관리 --> 기성관리
    }

    state 준공 {
        [*] --> 준공도서제출: 60일 이내
        준공도서제출 --> 준공검사
    }

    state 운영 {
        [*] --> 유지관리: 최대 30년
    }

    note right of 계획: SPC 주도\n공단 승인
    note right of 시공: 시공사 작성\n감리단 검토\n공단 최종 승인
```

### 기성금 처리 프로세스 (Mermaid)

```mermaid
sequenceDiagram
    participant SC as 시공사
    participant SV as 감리단
    participant PB as 공단
    participant CPMS as CPMS
    participant KR as KR전자조달

    SC->>SV: 기성 검사 청구
    SV->>SV: 규정 검사 실시
    SV->>PB: 검사 완료 통보
    PB->>SC: 기성금 신청 요청
    SC->>PB: 기성금 청구서 + 퇴직자 고용 현황표
    PB->>PB: 감독관 승인
    PB->>KR: 지급 정보 연계
    KR-->>PB: 지급 완료
    PB->>CPMS: 기성 실적 등록
```

### P6 API 연계 프로세스 (Mermaid)

```mermaid
sequenceDiagram
    participant USER as 공정관리자
    participant API as PMS API Server
    participant P6 as Primavera P6

    USER->>API: 공정 데이터 전송 (일자, 공정율)
    API->>P6: REST API: POST /activities
    P6-->>API: 처리 결과 (공정 일정, 자원 배정)
    API->>API: 결과 분석 (지연률 계산)
    API->>USER: 신호등 현황 업데이트
    Note over API,P6: 가상 웹 서버를 통한 송수신 테스트
```

---

## 데이터 모델

### ERD (Mermaid)

```mermaid
erDiagram
    PROJECT ||--o{ PROJECT_STAGE : "단계별 관리"
    PROJECT ||--|| PIN_CODE : "PIN 매핑"
    PROJECT ||--o{ SCHEDULE : "공정"
    PROJECT ||--o{ DOCUMENT : "문서"
    PROJECT ||--o{ PAYMENT : "기성"
    PROJECT ||--o{ WBS : "WBS"

    PIN_CODE ||--o{ PIN_MAPPING : "자체/공단 매핑"

    SCHEDULE ||--o{ SCHEDULE_ACTIVITY : "공정 활동"
    SCHEDULE ||--o{ DELAY_RECORD : "부진 공정"

    DOCUMENT ||--o{ DOC_VERSION : "버전"
    DOCUMENT }o--|| DOC_CATEGORY : "분류"
    DOCUMENT }o--|| USER : "작성자"

    PAYMENT ||--o| RETIREE_STATUS : "퇴직자 현황"
    PAYMENT }o--|| CONTRACT : "계약"

    USER }o--|| ROLE : "역할"
    USER }o--|| ORG : "소속"

    PROJECT {
        uuid id PK
        string name
        enum type
        enum status
        date start_date
        date end_date
        uuid owner_id FK
        jsonb metadata
    }

    PROJECT_STAGE {
        uuid id PK
        uuid project_id FK
        enum stage
        date planned_start
        date planned_end
        date actual_start
        date actual_end
        jsonb deliverables
    }

    PIN_CODE {
        uuid id PK
        uuid project_id FK
        string internal_pin
        string public_pin
        string description
    }

    PIN_MAPPING {
        uuid id PK
        uuid pin_code_id FK
        string source_system
        string source_code
        string target_system
        string target_code
    }

    SCHEDULE {
        uuid id PK
        uuid project_id FK
        enum source
        string file_path
        timestamp imported_at
    }

    SCHEDULE_ACTIVITY {
        uuid id PK
        uuid schedule_id FK
        string activity_id
        string name
        date start_date
        date end_date
        float planned_progress
        float actual_progress
        enum traffic_light
        int depth
        uuid parent_id
    }

    DELAY_RECORD {
        uuid id PK
        uuid activity_id FK
        int delay_days
        float delay_rate
        string cause
        string countermeasure
    }

    DOCUMENT {
        uuid id PK
        uuid project_id FK
        uuid category_id FK
        string title
        enum doc_type
        enum status
        uuid author_id FK
        timestamp created_at
    }

    DOC_CATEGORY {
        uuid id PK
        string name
        string code
        int level
        uuid parent_id
    }

    DOC_VERSION {
        uuid id PK
        uuid document_id FK
        int version
        string file_path
        string ocr_text
        jsonb metadata
        timestamp uploaded_at
    }

    PAYMENT {
        uuid id PK
        uuid project_id FK
        uuid contract_id FK
        int payment_number
        decimal amount
        enum status
        date requested_at
        date approved_at
    }

    CONTRACT {
        uuid id PK
        uuid project_id FK
        string contract_number
        string vendor_name
        decimal total_amount
        string kr_procur_id
    }

    RETIREE_STATUS {
        uuid id PK
        uuid payment_id FK
        string company_name
        int total_retirees
        int rehired_count
        jsonb details
    }

    USER {
        uuid id PK
        string name
        string email
        uuid role_id FK
        uuid org_id FK
    }

    ROLE {
        uuid id PK
        string name
        jsonb permissions
    }

    ORG {
        uuid id PK
        string name
        enum type
    }
```

---

## MSA 서비스 상세

### 서비스별 책임

| 서비스 | 포트 | 책임 | DB |
|--------|------|------|-----|
| `api-gateway` | 8080 | 라우팅, 인증 프록시 | - |
| `auth-service` | 8081 | 권한 관리, 역할 제어 | PostgreSQL |
| `schedule-service` | 8082 | 공정 관리, P6/MSP 연계 | PostgreSQL |
| `doc-service` | 8083 | 문서 관리, 준공도서, OCR | PostgreSQL + S3 |
| `payment-service` | 8084 | 기성 관리, 퇴직자 현황 | PostgreSQL |
| `pfi-service` | 8085 | 민자사업 5단계 관리 | PostgreSQL |
| `code-service` | 8086 | PIN 코드, 업무 코드 | PostgreSQL |
| `integration-service` | 8087 | 외부 연계 (LAPIS, KR조달) | PostgreSQL |
| `dashboard-service` | 8088 | 통합 대시보드 집계 | Redis Cache |

### 내부/외부 분리

```mermaid
graph LR
    subgraph Internal["내부망 Zone"]
        GW[API Gateway]
        AUTH[Auth]
        SCHED[Schedule]
        PAY[Payment]
        PFI[PFI]
        CODE[Code]
        DASH[Dashboard]
    end

    subgraph DMZ["DMZ"]
        INT[Integration<br/>Gateway]
    end

    subgraph External["외부망 Zone"]
        EXT_INT[Integration<br/>Worker]
        DOC[Document]
        OCR[OCR]
    end

    GW --> AUTH
    GW --> SCHED
    GW --> PAY
    GW --> PFI
    GW --> CODE
    GW --> DASH

    INT --> EXT_INT
    EXT_INT <-->|LAPIS| LAPIS_EXT[(LAPIS)]
    EXT_INT <-->|X-Soft| XSOFT_EXT[(X-Soft)]
    EXT_INT <-->|KR조달| KR_EXT[(KR전자조달)]
    DOC <-->|파일| S3[(Object Storage)]
    OCR <-->|Tesseract| DOC
```

---

## 코드 체계 설계

### 공단 코드 구조

```
코드 체계 구조:
┌─────────────────────────────────────────────┐
│ Level 1: 3자리 (유효 2자리 + 예비 1자리)    │
│   예: 120 → 12(유효) + 0(예비)             │
├─────────────────────────────────────────────┤
│ Level 2: 2자리 (상세 분류)                   │
│   예: 120-01 → 토공사                       │
│       120-02 → 기초공사                     │
├─────────────────────────────────────────────┤
│ Level 3: 2자리 (세부 공종)                   │
│   예: 120-01-03 → 토공사-흙깎기             │
└─────────────────────────────────────────────┘
```

### PIN 코드 매핑

```
자체 관리 PIN: KR-PMS-2026-001
                  ↕ 매핑
공단 관리 PIN:  PFI-S-2026-042
                  ↕ 매핑
LAPIS 코드:     LAP-CON-2026-1103
```

---

## 기술 스택

| 계층 | 기술 |
|-------|------|
| 프론트엔드 | React 19, TypeScript, Vite, Tailwind CSS 4 |
| 백엔드 | **전자정부 프레임워크 v5** (Spring Boot 3 + JDK 17) |
| 데이터베이스 | PostgreSQL 16+ |
| 캐시 | Redis |
| 인증 | Spring Security + JWT (RS256) |
| API | Spring WebFlux (비동기) 또는 Spring MVC |
| 빌드 | Gradle (Kotlin DSL) |
| 배포 | Docker + Kubernetes |

## DDD 바운디드 컨텍스트 (Bounded Contexts)

```mermaid
graph TB
    subgraph BC1["공정 관리 컨텍스트"]
        SCHED_AGGR[Schedule Aggregate]
        ACT_AGGR[Activity Aggregate]
        DELAY_AGGR[DelayRecord Aggregate]
    end

    subgraph BC2["문서 관리 컨텍스트"]
        DOC_AGGR[Document Aggregate]
        DOC_CAT[DocCategory Entity]
        DOC_VER[DocVersion Entity]
    end

    subgraph BC3["기성 관리 컨텍스트"]
        PAY_AGGR[Payment Aggregate]
        CONT_AGGR[Contract Entity]
        RET_AGGR[RetireeStatus Entity]
    end

    subgraph BC4["민자 사업 컨텍스트"]
        PFI_AGGR[PfiProject Aggregate]
        STAGE_AGGR[ProjectStage Entity]
        DELIV_AGGR[Deliverable Entity]
    end

    subgraph BC5["코드 체계 컨텍스트"]
        CODE_AGGR[CodeSystem Aggregate]
        PIN_AGGR[PinCode Entity]
        MAPPING_AGGR[CodeMapping Entity]
    end

    subgraph BC6["공통 컨텍스트 (Shared Kernel)"]
        USER_ENT[User]
        ROLE_ENT[Role]
        ORG_ENT[Organization]
        PROJECT_ENT[Project]
    end

    SCHED_AGGR -.->|project-id| PROJECT_ENT
    DOC_AGGR -.->|project-id| PROJECT_ENT
    PAY_AGGR -.->|project-id| PROJECT_ENT
    PFI_AGGR -.->|project-id| PROJECT_ENT
    CODE_AGGR -.->|pin-mapping| PIN_AGGR
```

### 도메인 이벤트 (Domain Events)

```mermaid
sequenceDiagram
    participant BC4 as 민자
    participant BC1 as 공정
    participant BC3 as 기성
    participant BC2 as 문서
    participant BC5 as 코드

    BC4->>BC1: ProjectCreated
    BC1->>BC5: ScheduleImported (pin 매핑 요청)
    BC1->>BC3: ProgressUpdated (기성률 갱신)
    BC3->>BC2: PaymentRequested (기록물 생성)
    BC2->>BC4: DocumentApproved (산출물 등록)
```

### 컨텍스트 매핑 패턴

| 업스트림 | 다운스트림 | 패턴 | 이벤트 |
|----------|-----------|------|--------|
| 민자(BC4) | 공정(BC1) | U->D | `ProjectCreated` |
| 공정(BC1) | 기성(BC3) | U->D | `ProgressUpdated` |
| 기성(BC3) | 문서(BC2) | U->D | `PaymentRequested` |
| 공통(BC6) | 전체 | Shared Kernel | - |
| 코드(BC5) | 전체 | OHS/PL | - |

### MSA ↔ Bounded Context 매핑

| Bounded Context | MSA Service | Aggregate Root |
|----------------|-------------|----------------|
| 공정 관리 (BC1) | schedule-service | Schedule |
| 문서 관리 (BC2) | doc-service | Document |
| 기성 관리 (BC3) | payment-service | Payment |
| 민자 사업 (BC4) | pfi-service | PfiProject |
| 코드 체계 (BC5) | code-service | CodeSystem |
| 공통 (BC6) | auth-service | User |

---

## 추적 가능성

| 요구사항 | 설계 컴포넌트 | MSA 서비스 |
|-------------|------------------|-----------|
| G-SFR-SCH-001 | P6 파일 파서 + 신호등 엔진 | schedule-service |
| G-SFR-SCH-003 | P6 REST API 어댑터 | schedule-service |
| G-SFR-DOC-001 | X-Soft 연동 어댑터 | doc-service |
| G-SFR-DOC-003 | 기록물 분류 엔진 | doc-service |
| G-SFR-DOC-004 | OCR 파이프라인 | doc-service |
| G-SFR-PAY-001 | 기성 프로세스 엔진 | payment-service |
| G-SFR-PAY-002 | CPMS 계약 동기화 | payment-service |
| G-SFR-PFI-001 | 민자 5단계 상태머신 | pfi-service |
| G-SFR-PFI-002 | 현황 정보 집계 | pfi-service |
| G-SFR-INT-001 | 내부/외부 네트워크 분리 | infrastructure |
| G-SFR-INT-002 | EPMS/CPMS 논리 통합 | integration-service |
| G-SFR-INT-003 | LAPIS 매핑 어댑터 | integration-service |
| G-SFR-COD-001 | PIN 코드 매핑 엔진 | code-service |
| G-SFR-COD-002 | 업무 코드 계층 관리 | code-service |
| G-SFR-AUT-001 | RBAC 엔진 (4역할) | auth-service |
| G-SFR-AUT-002 | MSA 독립 권한 서비스 | auth-service |

---

## 미해결 과제

- [ ] P6 API 스펙 확보 (Oracle 라이선스 확인 필요)
- [ ] 국토부 API 제공 여부 확인
- [ ] X-Soft 연동 프로토콜 (SOAP/REST)
- [ ] LAPIS 데이터 체계 상세 매핑 규격
- [ ] 민자사업 관리 최소/최대 범위 최종 확정
- [ ] OCR 정확도 기준 (건설 도면 vs 일반 문서)
- [ ] 장기(30년) 데이터 보존 정책
- [ ] CPMS 계정 유지 기간 (60일 이후 1-2개월 연장 근거)

---

## 수정 이력

| 버전 | 날짜 | 작성자 | 변경사항 |
|---------|------|--------|---------|
| 1.0.0 | 2026-04-16 | | IT/Software PM 초기 설계 |
| 2.0.0 | 2026-04-16 | | 건설/인프라 PM 전면 재설계 (MSA, EPMS/CPMS, 민자) |
