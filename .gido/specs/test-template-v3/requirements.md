# {{Feature Name}} Requirements

> Spec: {{spec-name}}
> Version: 1.0.0
> Created: {{date}}
> Status: Draft

## EARS + RFC 2119 형식 가이드

### EARS 패턴

| 패턴 | 구조 | 예시 |
|------|------|------|
| **When** (이벤트) | When <이벤트>, the <시스템> **SHALL** <반응> | When 사용자가 로그인하면, 시스템은 **SHALL** 토큰을 발급해야 한다 |
| **While** (상태) | While <상태>, the <시스템> **SHALL** <반응> | While 세션이 활성 상태일 때, 시스템은 **SHALL** 하트비트를 유지해야 한다 |
| **Where** (옵션) | Where <옵션>, the <시스템> **MAY** <반응> | Where OAuth가 설정된 경우, 시스템은 **MAY** SSO를 지원할 수 있다 |
| **If-Then** (조건) | If <조건> then the <시스템> **SHALL** <반응> | If 권한이 없으면, 시스템은 **SHALL** 403을 반환해야 한다 |

### RFC 2119 키워드

| 키워드 | 위치 | 의미 | 티어 |
|--------|------|------|------|
| **SHALL** | 시스템 뒤, 동사 앞 | 필수 (= MUST) | MVP, Core |
| **SHALL NOT** | 시스템 뒤, 동사 앞 | 금지 (= MUST NOT) | MVP, Core |
| **SHOULD** | 시스템 뒤, 동사 앞 | 권장 | Product |
| **MAY** | 시스템 뒤, 동사 앞 | 선택 | RFP |

---

## Context

### Current State

- **기존 코드**: [기존에 있는 코드/모듈, 없으면 "없음 (신규 기능)"]
- **인프라**: [현재 인프라 상황]
- **문제점**: [해결해야 할 문제점]

### Dependencies

| Dependency | Version | Purpose |
|------------|---------|---------|
| {{dependency}} | {{version}} | {{purpose}} |

### Related Files

> 추적가능성(RTM)을 위한 요구사항-코드 매핑

| File Path | Relationship | Notes |
|-----------|--------------|-------|
| `{{path}}` | created/modified/referenced | {{notes}} |

---

## Overview

### Purpose

[Brief description of the feature purpose]

### Scope

- **In Scope**: [What is included]
- **Out of Scope**: [What is excluded]

### Stakeholders

| Role | Name | Responsibility |
|------|------|----------------|
| Product Owner | | Approval |
| Tech Lead | | Architecture |
| Developer | | Implementation |

---

## 0. 헌법 준수 (G-COR-CONST)

### 0.1 GIDO 개발 규칙

✅ **[G-COR-CONST-001]** MVP
When 개발자가 새로운 기능을 구현하면, 시스템은 **SHALL** 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다.
- K-TDD-001 준수

✅ **[G-COR-CONST-002]** MVP
When 코드가 머지 요청되면, 시스템은 **SHALL** 해당 기능에 대한 테스트 존재 여부를 검증해야 한다.
- K-TDD-002 준수

✅ **[G-COR-CONST-003]** MVP
When 기능을 구현하면, 시스템은 **SHALL** 이 requirements.md에 명시된 요구사항만 구현해야 한다.
- K-SPEC-001 준수

### 0.2 한국 AI 기본법

✅ **[G-COR-CONST-004]** MVP
When AI 기능이 사용자 데이터를 처리하면, 시스템은 **SHALL** 고영향 AI 여부를 평가하고 해당 시 사용자에게 고지해야 한다.
- KLAW_001, KLAW_002 준수

✅ **[G-COR-CONST-005]** MVP
When 시스템이 사용자 입력을 받으면, 시스템은 **SHALL NOT** 개인정보(주민등록번호, 카드번호 등) 및 기밀정보를 AI에 전달해야 한다.
- KLAW_024-030 준수

---

## 1. Functional Requirements (G-SFR)

### 1.1 {{Domain 1}}

✅ **[G-SFR-XXX-001]** MVP
When {{trigger condition}}, 시스템은 **SHALL** {{action}}해야 한다.

**Implementation Context:**
- **Related Code**: `path/to/module.rs`
- **Test File**: `tests/module_test.rs`

**Acceptance Criteria:**
- [ ] GIVEN {{precondition}} WHEN {{action}} THEN {{expected result}}

✅ **[G-SFR-XXX-002]** MVP
When {{trigger condition}}, 시스템은 **SHALL** {{action}}해야 한다.

**Implementation Context:**
- **Related Code**: `path/to/module.rs`
- **Test File**: `tests/module_test.rs`

**Acceptance Criteria:**
- [ ] GIVEN {{precondition}} WHEN {{action}} THEN {{expected result}}

🔵 **[G-SFR-XXX-003]** Core
While {{state condition}}, 시스템은 **SHALL** {{action}}해야 한다.

### 1.2 {{Domain 2}}

🔵 **[G-SFR-YYY-001]** Core
Where {{optional feature}} 설정된 경우, 시스템은 **SHALL** {{action}}해야 한다.

🟡 **[G-SFR-YYY-002]** Product
When {{trigger condition}}, 시스템은 **SHOULD** {{action}}해야 한다.

---

## 2. System & Deployment Requirements (G-ECR)

### 2.1 Infrastructure

✅ **[G-ECR-INFRA-001]** MVP
When 시스템이 배포되면, 시스템은 **SHALL** Docker 컨테이너로 실행되어야 한다.

🔵 **[G-ECR-INFRA-002]** Core
When 시스템이 확장되면, 시스템은 **SHALL** Kubernetes 환경을 지원해야 한다.

---

## 3. Data Requirements (G-DAR)

### 3.1 Data Model

✅ **[G-DAR-DATA-001]** MVP
When 데이터가 저장되면, 시스템은 **SHALL** PostgreSQL 데이터베이스를 사용해야 한다.

### 3.2 Migration

🔵 **[G-DAR-MIG-001]** Core
When 스키마가 변경되면, 시스템은 **SHALL** 버전 관리된 마이그레이션을 제공해야 한다.

---

## 4. Interface Requirements (G-SIR)

### 4.1 UI Requirements

✅ **[G-SIR-UI-001]** MVP
When UI가 렌더링되면, 시스템은 **SHALL** 320px ~ 1920px 화면 너비를 지원해야 한다.

### 4.2 API Requirements

✅ **[G-SIR-API-001]** MVP
When API가 호출되면, 시스템은 **SHALL** RESTful 엔드포인트를 제공해야 한다.

✅ **[G-SIR-API-002]** MVP
When API가 응답하면, 시스템은 **SHALL** JSON 형식으로 반환해야 한다.

---

## 5. Performance Requirements (G-PER)

### 5.1 Response Time

✅ **[G-PER-RES-001]** MVP
When 사용자가 요청하면, 시스템은 **SHALL** 2초 이내에 응답해야 한다.

🔵 **[G-PER-RES-002]** Core
While 시스템이 운영 중일 때, 시스템은 **SHALL** 100명의 동시 사용자를 지원해야 한다.

---

## 6. Security Requirements (G-SER)

### 6.1 Encryption

✅ **[G-SER-ENC-001]** MVP
When 데이터가 전송되면, 시스템은 **SHALL** TLS 1.2 이상으로 암호화해야 한다.

### 6.2 Authentication

✅ **[G-SER-AUTH-001]** MVP
When 보호된 엔드포인트에 접근하면, 시스템은 **SHALL** 인증을 요구해야 한다.

---

## 7. Quality Requirements (G-QUR)

### 7.1 Reliability

🔵 **[G-QUR-REL-001]** Core
While 시스템이 운영 중일 때, 시스템은 **SHALL** 99.9% 가용성을 유지해야 한다.

### 7.2 Maintainability

🟡 **[G-QUR-MAINT-001]** Product
When 코드가 작성되면, 시스템은 **SHOULD** 80% 이상의 테스트 커버리지를 유지해야 한다.

---

## 8. Standards Requirements (G-STR)

### 8.1 Web Standards

✅ **[G-STR-WEB-001]** MVP
When 웹 페이지가 제공되면, 시스템은 **SHALL** WCAG 2.1 AA 수준의 접근성을 준수해야 한다.

### 8.2 Coding Standards

✅ **[G-STR-CODE-001]** MVP
When 코드가 작성되면, 시스템은 **SHALL** 프로젝트 코딩 컨벤션을 준수해야 한다.

---

## 9. Constraints (G-COR)

### Technical Constraints

- {{constraint 1}}
- {{constraint 2}}

### Business Constraints

- {{constraint 1}}

---

## 10. Test Requirements (G-TER)

### 10.1 GIVEN-WHEN-THEN Scenarios (필수)

> 각 기능 요구사항은 최소 하나의 테스트 시나리오를 가져야 합니다.

#### Scenario 1: {{Scenario Name}}

- **Requirement**: [G-SFR-XXX-001]
- **GIVEN**: {{precondition / initial context}}
- **WHEN**: {{action / trigger}}
- **THEN**: {{expected outcome}}

#### Scenario 2: {{Scenario Name}}

- **Requirement**: [G-SFR-XXX-002]
- **GIVEN**: {{precondition / initial context}}
- **WHEN**: {{action / trigger}}
- **THEN**: {{expected outcome}}

### 10.2 Unit Tests

✅ **[G-TER-UNIT-001]** MVP
When 함수가 구현되면, 시스템은 **SHALL** 해당 함수에 대한 단위 테스트를 포함해야 한다.

### 10.3 Integration Tests

🔵 **[G-TER-INT-001]** Core
When API가 구현되면, 시스템은 **SHALL** 통합 테스트를 포함해야 한다.

---

## 11. Project Management Requirements (G-PMR)

### 11.1 Schedule

✅ **[G-PMR-SCHED-001]** MVP
When 프로젝트가 시작되면, 시스템은 **SHALL** 마일스톤 일정을 정의해야 한다.

---

## 12. Support Requirements (G-PSR)

### 12.1 Documentation

✅ **[G-PSR-DOC-001]** MVP
When 기능이 구현되면, 시스템은 **SHALL** 사용자 매뉴얼을 제공해야 한다.

---

## Tier Classification

| 아이콘 | 티어 | RFC 2119 | 설명 |
|--------|------|----------|------|
| ✅ | MVP | SHALL | 필수 구현 |
| 🔵 | Core | SHALL | 핵심 기능 |
| 🟡 | Product | SHOULD | 권장 기능 |
| 🔴 | RFP | MAY | 선택 기능 |

---

## Revision History

| Version | Date | Author | Changes |
|---------|------|--------|---------|
| 1.0.0 | {{date}} | | Initial draft |
---

## 초기 요구사항 (생성 시 입력)

> test-template-v3 기능 구현

🟢 **[TEST-001]** MVP
When test-template-v3 기능 구현, 시스템은 **SHALL** test-template-v3의 핵심 기능을 구현한다해야 한다.
- **검증 기준**:
  - [ ] 성공 시나리오 테스트
  - [ ] 실패 시나리오 테스트

---

## 관련 문서

- [설계 문서](design.md) - test-template-v3 아키텍처
- [구현 태스크](tasks.md) - test-template-v3 구현 계획
- [인수 조건](acceptance.md) - test-template-v3 검증 시나리오
