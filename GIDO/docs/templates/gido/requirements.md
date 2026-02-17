---
template: gido/requirements
version: 2.0.0
format: ears-rfc2119
description: GIDO 요구사항 템플릿 - EARS + RFC 2119 정규 형식
variables:
  - spec-name
  - date
  - Feature Name
---

# {{Feature Name}} 요구사항

> Spec: {{spec-name}}
> Version: 1.0.0
> Created: {{date}}
> Status: Draft

## EARS + RFC 2119 형식 가이드

### EARS 패턴

| 패턴 | 구조 | 예시 |
|------|------|------|
| **When** (이벤트) | When <이벤트>, THE SYSTEM SHALL <반응> | When 사용자가 로그인하면, THE SYSTEM SHALL 토큰을 발급해야 한다 (MUST) |
| **While** (상태) | While <상태>, THE SYSTEM SHALL <반응> | While 세션이 활성 상태일 때, THE SYSTEM SHALL 하트비트를 유지해야 한다 (MUST) |
| **Where** (옵션) | Where <옵션>, THE SYSTEM MAY <반응> | Where OAuth가 설정된 경우, THE SYSTEM MAY SSO를 지원할 수 있다 (MAY) |
| **If-Then** (조건) | If <조건> THEN THE SYSTEM SHALL <반응> | If 권한이 없으면, THE SYSTEM SHALL 403을 반환해야 한다 (MUST) |

### RFC 2119 키워드

| 키워드 | 위치 | 의미 | 티어 |
|--------|------|------|------|
| **SHALL** | 시스템 뒤, 동사 앞 | 필수 (= MUST) | MVP, Core |
| **SHALL NOT** | 시스템 뒤, 동사 앞 | 금지 (= MUST NOT) | MVP, Core |
| **SHOULD** | 시스템 뒤, 동사 앞 | 권장 | Product |
| **MAY** | 시스템 뒤, 동사 앞 | 선택 | RFP |

---

## 개요 (Overview)

### 목적 (Purpose)

[기능 목적에 대한 간단한 설명]

### 범위 (Scope)

- **포함 (In Scope)**: [포함되는 항목]
- **제외 (Out of Scope)**: [제외되는 항목]

### 이해관계자 (Stakeholders)

| 역할 | 이름 | 책임 |
|------|------|----------------|
| Product Owner | | 승인 |
| Tech Lead | | 아키텍처 |
| Developer | | 구현 |

---

## 0. 헌법 준수 (G-COR-CONST)

### 0.1 GIDO 개발 규칙

🟢 **[G-COR-CONST-001]** MVP
WHEN 개발자가 새로운 기능을 구현하면
THE SYSTEM SHALL 프로덕션 코드 작성 전 실패하는 테스트를 먼저 작성해야 한다 (MUST)
- K-TDD-001 준수

🟢 **[G-COR-CONST-002]** MVP
WHEN 코드가 머지 요청되면
THE SYSTEM SHALL 해당 기능에 대한 테스트 존재 여부를 검증해야 한다 (MUST)
- K-TDD-002 준수

🟢 **[G-COR-CONST-003]** MVP
WHEN 기능을 구현하면
THE SYSTEM SHALL 이 requirements.md에 명시된 요구사항만 구현해야 한다 (MUST)
- K-SPEC-001 준수

### 0.2 한국 AI 기본법

🟢 **[G-COR-CONST-004]** MVP
WHEN AI 기능이 사용자 데이터를 처리하면
THE SYSTEM SHALL 고영향 AI 여부를 평가하고 해당 시 사용자에게 고지해야 한다 (MUST)
- K-LAW_001, K-LAW_002 준수

🟢 **[G-COR-CONST-005]** MVP
WHEN 시스템이 사용자 입력을 받으면
THE SYSTEM SHALL NOT 개인정보(주민등록번호, 카드번호 등) 및 기밀정보를 AI에 전달해야 한다 (MUST)
- K-LAW_024-030 준수

---

## 1. 기능 요구사항 (Functional Requirements)

### 1.1 {{도메인 1}}

🟢 **[G-SFR-XXX-001]** MVP
WHEN {{트리거 조건}}
THE SYSTEM SHALL {{동작}}해야 한다 (MUST)
- **수용 기준 (Acceptance Criteria)**:
  - [ ] {{기준 1}}
  - [ ] {{기준 2}}

🟢 **[G-SFR-XXX-002]** MVP
WHEN {{트리거 조건}}
THE SYSTEM SHALL {{동작}}해야 한다 (MUST)

🔵 **[G-SFR-XXX-003]** Core
WHILE {{상태 조건}}
THE SYSTEM SHALL {{동작}}해야 한다 (MUST)

### 1.2 {{도메인 2}}

🔵 **[G-SFR-YYY-001]** Core
WHERE {{선택적 기능}} 설정된 경우
THE SYSTEM SHALL {{동작}}해야 한다 (MUST)

🟡 **[G-SFR-YYY-002]** Product
WHEN {{트리거 조건}}
THE SYSTEM SHOULD {{동작}}해야 한다 (SHOULD)

---

## 2. 비기능 요구사항 (Non-Functional Requirements)

### 2.1 성능 (G-SNR-PERF)

🟢 **[G-SNR-PERF-001]** MVP
WHEN 사용자가 요청하면
THE SYSTEM SHALL 2초 이내에 응답해야 한다 (MUST)

🔵 **[G-SNR-PERF-002]** Core
WHILE 시스템이 운영 중일 때
THE SYSTEM SHALL 100명의 동시 사용자를 지원해야 한다 (MUST)

### 2.2 보안 (G-SNR-SEC)

🟢 **[G-SNR-SEC-001]** MVP
WHEN 데이터가 전송되면
THE SYSTEM SHALL TLS 1.2 이상으로 암호화해야 한다 (MUST)

🟢 **[G-SNR-SEC-002]** MVP
WHEN 보호된 엔드포인트에 접근하면
THE SYSTEM SHALL 인증을 요구해야 한다 (MUST)

### 2.3 신뢰성 (G-SNR-REL)

🔵 **[G-SNR-REL-001]** Core
WHILE 시스템이 운영 중일 때
THE SYSTEM SHALL 99.9% 가용성을 유지해야 한다 (MUST)

---

## 3. 인터페이스 요구사항 (Interface Requirements)

### 3.1 UI 요구사항 (G-UIR)

🟢 **[G-UIR-001]** MVP
WHEN UI가 렌더링되면
THE SYSTEM SHALL 320px ~ 1920px 화면 너비를 지원해야 한다 (MUST)

### 3.2 API 요구사항 (G-BIR-API)

🟢 **[G-BIR-API-001]** MVP
WHEN API가 호출되면
THE SYSTEM SHALL RESTful 엔드포인트를 제공해야 한다 (MUST)

🟢 **[G-BIR-API-002]** MVP
WHEN API가 응답하면
THE SYSTEM SHALL JSON 형식으로 반환해야 한다 (MUST)

---

## 4. 제약조건 (Constraints)

### 기술적 제약조건

- {{제약 1}}
- {{제약 2}}

### 비즈니스 제약조건

- {{제약 1}}

---

## 5. 가정사항 (Assumptions)

- {{가정 1}}
- {{가정 2}}

---

## 티어 분류 (Tier Classification)

| 아이콘 | 티어 | RFC 2119 | 설명 |
|--------|------|----------|------|
| 🟢 | MVP | SHALL | 필수 구현 |
| 🔵 | Core | SHALL | 핵심 기능 |
| 🟡 | Product | SHOULD | 권장 기능 |
| 🔴 | RFP | MAY | 선택 기능 |

---

## 변경 이력 (Revision History)

| 버전 | 날짜 | 작성자 | 변경내용 |
|---------|------|--------|---------|
| 1.0.0 | {{date}} | | 초기 초안 |
