---
template: gido/requirements
version: 2.0.0
format: ears-rfc2119
---

# KLIC Migration Requirements

> Spec: klic-migration
> Version: 1.0.0
> Created: 2026-04-05
> Status: Draft

## EARS + RFC 2119 형식 가이드

### EARS 패턴

| 패턴 | 구조 | 예시 |
|------|------|------|
| **When** (이벤트) | When <이벤트>, 시스템은 **SHALL** <반응> | When 마이그레이션이 시작되면, 시스템은 **SHALL** 소스 데이터를 읽어야 한다 |
| **While** (상태) | While <상태>, 시스템은 **SHALL** <반응> | While 마이그레이션이 진행 중일 때, 시스템은 **SHALL** 원본 서비스를 유지해야 한다 |
| **Where** (옵션) | Where <옵션>, 시스템은 **MAY** <반응> | Where 대용량 파일이 존재하면, 시스템은 **MAY** 청크 단위 전송할 수 있다 |
| **If-Then** (조건) | If <조건> then 시스템은 **SHALL** <반응> | If 정합성 검증이 실패하면, 시스템은 **SHALL** 롤백해야 한다 |

### RFC 2119 키워드

| 키워드 | 의미 | 티어 |
|--------|------|------|
| **SHALL** | 필수 | MVP, Core |
| **SHOULD** | 권장 | Product |
| **MAY** | 선택 | RFP |

---

## Context

### Current State

- **기존 코드**: 다중 소스 시스템 (상용 DB + 오픈소스 DB + 파일/비정형 데이터)
- **인프라**: DB 중간 규모 (100MB~10GB), 파일 초대형 (1TB+)
- **문제점**: 레거시 시스템에서 신규 아키텍처로 데이터 이관 필요

### Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| Rust | 1.75+ | CLI + Core |
| tokio | 1.x | Async runtime |
| sqlx | 0.7+ | PostgreSQL/MySQL driver |
| oracle | 0.5+ | Oracle DB driver |
| tiberius | 0.12+ | MS-SQL driver |
| Debezium | 2.x | CDC (Change Data Capture) |
| Apache Kafka | 3.x | Message queue for CDC events |
| **fpsync** | 1.x | 병렬 파일 동기화 |
| **fpart** | 1.x | 파일 청킹 엔진 |
| **rsync** | 3.x | 파일 전송 |
| React | 18+ | Dashboard UI |
| TypeScript | 5.x | Dashboard type safety |

### Related Files

| File Path | Relationship | Notes |
|-----------|--------------|-------|
| (TBD) | | |

---

## Overview

### Purpose

KLIC 시스템의 데이터를 무중단으로 신규 아키텍처로 이관한다.

### Scope

- **In Scope**:
  - 사용자 데이터 이관 (계정, 권한, 설정)
  - 콘텐츠 데이터 이관 (게시물, 파일, 로그)
  - API/연동 데이터 이관 (토큰, 웹훅, 외부 연동 정보)
  - 무중단 마이그레이션 프로세스
  - 데이터 정합성 검증 (자동+수동)

- **Out of Scope**:
  - 신규 시스템 기능 개발
  - 레거시 시스템 유지보수

### Stakeholders

| Role | Name | Responsibility |
|------|------|----------------|
| Product Owner | | Approval |
| Tech Lead | | Architecture |
| Developer | | Implementation |

---

## 0. 헌법 준수 (G-COR-CONST)

### 0.1 GIDO 개발 규칙

🟢 **[G-COR-CONST-001]** MVP
When 개발자가 마이그레이션 기능을 구현하면, 시스템은 **SHALL** 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다.
- K-TDD-001 준수

🟢 **[G-COR-CONST-002]** MVP
When 마이그레이션 코드가 머지 요청되면, 시스템은 **SHALL** 해당 기능에 대한 테스트 존재 여부를 검증해야 한다.
- K-TDD-002 준수

🟢 **[G-COR-CONST-003]** MVP
When 기능을 구현하면, 시스템은 **SHALL** 이 requirements.md에 명시된 요구사항만 구현해야 한다.
- K-SPEC-001 준수

### 0.2 한국 AI 기본법

🟢 **[G-COR-CONST-004]** MVP
When 마이그레이션이 사용자 데이터를 처리하면, 시스템은 **SHALL** 개인정보 암호화 및 마스킹을 적용해야 한다.
- KLAW_015 준수

🟢 **[G-COR-CONST-005]** MVP
When 시스템이 민감 데이터를 처리하면, 시스템은 **SHALL NOT** 로그에 평문으로 출력해야 한다.
- KLAW_024-030 준수

---

## 1. Functional Requirements (G-SFR)

### 1.1 데이터 추출 (Extraction)

🟢 **[G-SFR-EXT-001]** MVP
When 마이그레이션이 시작되면, 시스템은 **SHALL** 소스 시스템에서 데이터를 추출해야 한다.
- **Acceptance Criteria**:
  - [ ] 상용 DB (Oracle, MS-SQL) 연결 지원
  - [ ] 오픈소스 DB (PostgreSQL, MySQL) 연결 지원
  - [ ] 파일/비정형 데이터 (CSV, JSON, XML) 읽기 지원

🟢 **[G-SFR-EXT-002]** MVP
When 대용량 데이터를 추출하면, 시스템은 **SHALL** 배치 단위로 처리해야 한다.
- **Acceptance Criteria**:
  - [ ] 청크 크기 설정 가능 (기본 1000행)
  - [ ] 메모리 사용량 제한

### 1.2 데이터 변환 (Transformation)

🟢 **[G-SFR-TRF-001]** MVP
When 데이터가 추출되면, 시스템은 **SHALL** 타겟 스키마에 맞게 변환해야 한다.
- **Acceptance Criteria**:
  - [ ] 데이터 타입 매핑
  - [ ] 필드명 매핑
  - [ ] 필수 필드 검증

🔵 **[G-SFR-TRF-002]** Core
When 변환 규칙이 필요하면, 시스템은 **SHALL** 사용자 정의 변환 스크립트를 지원해야 한다.
- **Acceptance Criteria**:
  - [ ] JavaScript/Python 스크립트 실행
  - [ ] 변환 규칙 버전 관리

### 1.3 파일 마이그레이션 (fpsync + fpart)

🟢 **[G-SFR-FILE-001]** MVP
When 대용량 파일 마이그레이션이 필요하면, 시스템은 **SHALL** fpsync + fpart를 사용하여 병렬 처리해야 한다.
- **Acceptance Criteria**:
  - [ ] fpart로 파일 청킹 (크기/개수 기준)
  - [ ] N개 rsync 워커 병렬 실행
  - [ ] 진행률 추적

🟢 **[G-SFR-FILE-002]** MVP
When 파일 전송이 완료되면, 시스템은 **SHALL** 소스/타겟 파일 정합성을 검증해야 한다.
- **Acceptance Criteria**:
  - [ ] 파일 크기 검증
  - [ ] 체크섬 검증 (md5/sha256)
  - [ ] 파일 수 검증

🔵 **[G-SFR-FILE-003]** Core
When 파일 전송 중 네트워크 오류가 발생하면, 시스템은 **SHALL** 실패한 파일만 재시도해야 한다.
- **Acceptance Criteria**:
  - [ ] 실패 파일 목록 저장
  - [ ] 부분 재시도 (--partial, --append-verify)

### 1.4 파일 마이그레이션 (fpsync + fpart)

🟢 **[G-SFR-FILE-001]** MVP
When 대용량 파일 마이그레이션이 필요하면, 시스템은 **SHALL** fpsync + fpart를 사용하여 병렬 처리해야 한다.
- **Acceptance Criteria**:
  - [ ] fpart로 파일 청킹 (크기/개수 기준)
  - [ ] N개 rsync 워커 병렬 실행
  - [ ] 진행률 추적

🟢 **[G-SFR-FILE-002]** MVP
When 파일 전송이 완료되면, 시스템은 **SHALL** 소스/타겟 파일 정합성을 검증해야 한다.
- **Acceptance Criteria**:
  - [ ] 파일 크기 검증
  - [ ] 체크섬 검증 (md5/sha256)
  - [ ] 파일 수 검증

🔵 **[G-SFR-FILE-003]** Core
When 파일 전송 중 네트워크 오류가 발생하면, 시스템은 **SHALL** 실패한 파일만 재시도해야 한다.
- **Acceptance Criteria**:
  - [ ] 실패 파일 목록 저장
  - [ ] 부분 재시도 (--partial, --append-verify)

### 1.5 데이터 적재 (Loading)

🟢 **[G-SFR-LOD-001]** MVP
When 데이터가 변환되면, 시스템은 **SHALL** 타겟 시스템에 적재해야 한다.
- **Acceptance Criteria**:
  - [ ] PostgreSQL, MySQL 적재 지원
  - [ ] 상용 DB 적재 지원
  - [ ] 트랜잭션 기반 원자성 보장

🔵 **[G-SFR-LOD-002]** Core
When 적재가 실패하면, 시스템은 **SHALL** 실패한 레코드만 재시도해야 한다.
- **Acceptance Criteria**:
  - [ ] 실패 로그 저장
  - [ ] 부분 재시도 기능

### 1.6 무중단 마이그레이션

🟢 **[G-SFR-ZDT-001]** MVP
While 마이그레이션이 진행 중일 때, 시스템은 **SHALL** 원본 서비스를 정상 유지해야 한다.
- **Acceptance Criteria**:
  - [ ] 소스 DB 읽기 전용 모드 미적용
  - [ ] 서비스 응답 시간 영향 최소화 (<10% 증가)

🔵 **[G-SFR-ZDT-002]** Core
When 마이그레이션 중 데이터 변경이 발생하면, 시스템은 **SHALL** 변경분을 동기화해야 한다.
- **Acceptance Criteria**:
  - [ ] CDC (Change Data Capture) 지원
  - [ ] 실시간 동기화

### 1.7 정합성 검증

🟢 **[G-SFR-VAL-001]** MVP
When 마이그레이션이 완료되면, 시스템은 **SHALL** 데이터 정합성을 검증해야 한다.
- **Acceptance Criteria**:
  - [ ] 행 수 일치 검증
  - [ ] 체크섬 검증
  - [ ] 샘플링 수동 검증

🔵 **[G-SFR-VAL-002]** Core
If 정합성 검증이 실패하면, 시스템은 **SHALL** 자동 롤백해야 한다.
- **Acceptance Criteria**:
  - [ ] 롤백 스크립트 자동 생성
  - [ ] 롤백 실행 및 검증

---

## 2. System & Deployment Requirements (G-ECR)

### 2.1 Infrastructure

🟢 **[G-ECR-INFRA-001]** MVP
When 마이그레이션 도구가 배포되면, 시스템은 **SHALL** Docker 컨테이너로 실행되어야 한다.

🔵 **[G-ECR-INFRA-002]** Core
When 대용량 마이그레이션이 필요하면, 시스템은 **SHALL** 수평 확장을 지원해야 한다.
- **Acceptance Criteria**:
  - [ ] 워커 노드 추가 가능
  - [ ] 작업 분배 자동화

---

## 3. Data Requirements (G-DAR)

### 3.1 Data Model

🟢 **[G-DAR-KLICMIG-DATA-001]** MVP
When 사용자 데이터가 이관되면, 시스템은 **SHALL** 다음 필드를 포함해야 한다.
- 계정: ID, 이메일, 이름, 권한, 생성일, 수정일
- 권한: 사용자ID, 역할, 권한명
- 설정: 사용자ID, 키, 값

🟢 **[G-DAR-KLICMIG-DATA-002]** MVP
When 콘텐츠 데이터가 이관되면, 시스템은 **SHALL** 다음 필드를 포함해야 한다.
- 게시물: ID, 제목, 본문, 작성자ID, 생성일, 수정일
- 파일: ID, 경로, 크기, MIME타입, 업로더ID
- 로그: ID, 액션, 사용자ID, 타임스탬프

### 3.2 Migration

🟢 **[G-DAR-MIG-001]** MVP
When 마이그레이션이 실행되면, 시스템은 **SHALL** 진행 상황을 추적해야 한다.
- **Acceptance Criteria**:
  - [ ] 진행률 (%)
  - [ ] 처리된 행 수
  - [ ] 예상 완료 시간

---

## 4. Interface Requirements (G-SIR)

### 4.1 CLI Interface

🟢 **[G-SIR-CLI-001]** MVP
When 마이그레이션 도구가 실행되면, 시스템은 **SHALL** CLI 인터페이스를 제공해야 한다.

```bash
# 마이그레이션 실행
klic-migrate run --config migration.yaml

# 진행 상황 확인
klic-migrate status

# 검증 실행
klic-migrate validate

# 롤백 실행
klic-migrate rollback
```

### 4.2 Dashboard Interface

🔵 **[G-SIR-KLICMIG-UI-001]** Core
When 마이그레이션이 진행 중일 때, 시스템은 **SHALL** 대시보드를 제공해야 한다.
- **Acceptance Criteria**:
  - [ ] 실시간 진행률 표시
  - [ ] 에러 로그 조회
  - [ ] 성능 메트릭

---

## 5. Performance Requirements (G-PER)

### 5.1 Throughput

🟢 **[G-PER-THR-001]** MVP
When 마이그레이션이 실행되면, 시스템은 **SHALL** 초당 10,000행 이상 처리해야 한다.

🔵 **[G-PER-THR-002]** Core
When 대용량 파일을 처리하면, 시스템은 **SHALL** 초당 100MB 이상 전송해야 한다.

### 5.2 Response Time

🟢 **[G-PER-KLICMIG-RES-001]** MVP
While 마이그레이션이 진행 중일 때, 시스템은 **SHALL** 원본 서비스 응답 시간에 10% 이상 영향을 주지 않아야 한다.

---

## 6. Security Requirements (G-SER)

### 6.1 Data Protection

🟢 **[G-SER-KLICMIG-ENC-001]** MVP
When 데이터가 전송되면, 시스템은 **SHALL** TLS 1.2 이상으로 암호화해야 한다.

🟢 **[G-SER-KLICMIG-ENC-002]** MVP
When 민감 데이터를 처리하면, 시스템은 **SHALL** 마스킹 또는 암호화를 적용해야 한다.
- **Acceptance Criteria**:
  - [ ] 주민등록번호 마스킹
  - [ ] 비밀번호 해시 유지
  - [ ] 카드번호 마스킹

### 6.2 Access Control

🟢 **[G-SER-KLICMIG-AUTH-001]** MVP
When 마이그레이션 도구가 실행되면, 시스템은 **SHALL** 인증을 요구해야 한다.

---

## 7. Quality Requirements (G-QUR)

### 7.1 Reliability

🔵 **[G-QUR-KLICMIG-REL-001]** Core
When 마이그레이션이 실패하면, 시스템은 **SHALL** 중단 지점에서 재개해야 한다.
- **Acceptance Criteria**:
  - [ ] 체크포인트 저장
  - [ ] 재개 기능

### 7.2 Maintainability

🟡 **[G-QUR-KLICMIG-MAINT-001]** Product
When 마이그레이션 코드가 작성되면, 시스템은 **SHOULD** 80% 이상의 테스트 커버리지를 유지해야 한다.

---

## 8. Standards Requirements (G-STR)

### 8.1 Coding Standards

🟢 **[G-STR-CODE-001]** MVP
When 코드가 작성되면, 시스템은 **SHALL** 프로젝트 코딩 컨벤션을 준수해야 한다.

---

## 9. Constraints (G-COR)

### Technical Constraints

- 소스 시스템: 상용 DB, 오픈소스 DB, 파일/비정형 데이터
- 타겟 시스템: 오픈소스 DB, 상용 DB
- 무중단 마이그레이션 필수

### Business Constraints

- DB 규모: 100MB ~ 10GB
- 파일 규모: 1TB 이상
- 마이그레이션 기간: (TBD)

---

## 10. Test Requirements (G-TER)

### 10.1 GIVEN-WHEN-THEN Scenarios (필수)

#### Scenario 1: 기본 마이그레이션

- **Requirement**: [G-SFR-EXT-001], [G-SFR-LOD-001]
- **GIVEN**: 소스 DB에 10,000행의 사용자 데이터가 있음
- **WHEN**: 마이그레이션 실행
- **THEN**: 타겟 DB에 10,000행이 정확히 적재됨

#### Scenario 2: 무중단 검증

- **Requirement**: [G-SFR-ZDT-001]
- **GIVEN**: 마이그레이션이 진행 중
- **WHEN**: 사용자가 원본 서비스에 요청
- **THEN**: 응답 시간이 10% 이상 증가하지 않음

#### Scenario 3: 정합성 검증

- **Requirement**: [G-SFR-VAL-001]
- **GIVEN**: 마이그레이션 완료
- **WHEN**: 검증 실행
- **THEN**: 행 수 일치, 체크섬 일치

#### Scenario 4: 롤백

- **Requirement**: [G-SFR-VAL-002]
- **GIVEN**: 정합성 검증 실패
- **WHEN**: 롤백 실행
- **THEN**: 타겟 DB가 롤백 전 상태로 복원됨

### 10.2 Unit Tests

🟢 **[G-TER-KLICMIG-UNIT-001]** MVP
When 마이그레이션 함수가 구현되면, 시스템은 **SHALL** 해당 함수에 대한 단위 테스트를 포함해야 한다.

### 10.3 Integration Tests

🔵 **[G-TER-KLICMIG-INT-001]** Core
When 마이그레이션 파이프라인이 구현되면, 시스템은 **SHALL** 통합 테스트를 포함해야 한다.

---

## 11. Project Management Requirements (G-PMR)

### 11.1 Schedule

🟢 **[G-PMR-SCHED-001]** MVP
When 프로젝트가 시작되면, 시스템은 **SHALL** 마일스톤 일정을 정의해야 한다.

| Milestone | Description | Status |
|-----------|-------------|--------|
| M1 | 분석 및 설계 | Pending |
| M2 | 마이그레이션 도구 개발 | Pending |
| M3 | 테스트 이관 | Pending |
| M4 | 운영 이관 | Pending |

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
| 1.0.0 | 2026-04-05 | | Initial draft |
