# GIDO NIA-TRUST+ 통합 방법론

---

## 1. 개요

본 문서는 **Spec-Driven Development (SDD)** 와 **NIA 표준 방법론**을 통합한 **GIDO NIA-TRUST+** 방법론을 정의한다.

### 1.1 핵심 철학

> **"SDD의 실용성 + NIA의 체계성 = GIDO TRUST+"**

| 구분 | SDD | NIA | GIDO 통합 |
|------|-----|-----|-----------|
| 명세 | EARS + RFC 2119 | 요구사항 명세서 | **EARS 기반 통합 명세** |
| 추적 | 요구-설계-코드 연결 | RTM, Issue Tracker | **RTM + 태스크 히스토리** |
| 속도 | 스페 iteration | 반복 개발 | **Rapid + 신속 리스크 대응** |
| 사용자 | - | 사용자 중심 | **User Story + 피드백** |
| 표준 | 3개 파일 | 전자정부 프레임워크 | **Unified Templates** |
| 보안 | G-SER | 보안 체크리스트 | **G-SER 통합** |
| 테스트 | TDD | Acceptance Test | **acceptance.md + TDD** |

---

## 2. NIA-TRUST+ 방법론

### 2.1 T: Traceability & Trackability (추적성)

**[Step 1] 요구사항-설계-코드 연결**
```yaml
요구사항 (G-SFR-001)
  ↓ 설계 (design.md #2.1)
  ↓ 코드 (MemberService.java)
  ↓ 테스트 (MemberServiceTest.java)
```

**[Step 2] 태스크 상태 관리**
```yaml
# tasks.md 기반 상태 관리
Pending → In Progress → Review → Done
각 태스크는 요구사항 ID, 코드 경로 연결됨
```

**[구현 도구]**
- **RTM (Requirement Traceability Matrix)**: 요구사항-설계-코드 매핑
- **Commit Message**: `feat(spec): G-SFR-001 회원 로그인 구현` 형식
- **Git Blame**: 코드에서 요구사항 추적 가능

### 2.2 R: Rapid & Readable (신속성 & 가독성)

**[Rapid] 반복 개발 및 빠른 리스크 대응**
```yaml
# 1-Sprint (1주)
MVP 요구사항만 구현
리뷰 → 피드백 → 수정

# 2-Sprint (1주)
Core 요구사항 추가
점진적 기능 확장
```

**[Readable] EARS 형식 명세**
```gherkin
WHEN 사용자가 로그인을 요청하면
THE SYSTEM SHALL JWT 토큰을 발급해야 한다
```

**[구현 도구]**
- **EARS 문법 가이드**: 표준화된 요구사항 작성
- **Markdown Specs**: 가독성 높은 문서화

### 2.3 U: User-centric & Unified (사용자 중심 & 통합)

**[User-centric] 실제 사용자 피드백**
```gherkin
# User Story 예시
Feature: 회원 관리
  Scenario: 관리자가 사용자를 등록
    Given 관리자로 로그인하고 회원 관리 페이지에 있다
    When 유효한 사용자 정보를 입력하고 등록한다
    Then 해당 사용자가 시스템에 추가되고 알림이 발송된다
```

**[Unified] 3개 파일 템플릿**
```
.gido/specs/{spec_id}/
├── requirements.md  # EARS + YAML Frontmatter
├── design.md        # 아키텍처, ERD, API
└── tasks.md          # Phase별 작업, 상태 관리
```

### 2.4 S: Standard & Secured (표준 준수 & 보안)

**[Standard] 공공 가이드 준수**
- 전자정부 프레임워크 (eGovFrame)
- OWASP Top 10
- GIDO Constitution

**[Secured] G-SER 기반 보안**
```yaml
# G-SER 체크리스트
G-SER-001: JWT 인증 (MUST)
G-SER-002: 비밀번호 암호화 (MUST)
G-SER-003: 입력 검증 (MUST)
G-SER-004: RBAC 권한 (MUST)
```

### 2.5 T: Test-driven & Tested (테스트 주도 & 검증)

**[Test-driven] TDD 사이클**
```mermaid
graph LR
    A[Red: 실패] --> B[Green: 통과]
    B --> C[Refactor: 리팩토링]
```

**[Tested] Acceptance 기반 검증**
```gherkin
# acceptance.md
Given: 테스트 전제 조건
When: 사용자 동작
Then: 예상 결과 검증
```

---

## 3. 통합 프로세스

### 3.1 전체 워크플로우

```mermaid
graph TB
    A[1. 요구사항 명세<br/>EARS + G-SER] --> B[2. 설계<br/>design.md]
    B --> C[3. 구현<br/>TDD + Commit Message]
    C --> D[4. 검증<br/>Acceptance Test]
    D --> E[5. 리뷰<br/>TRUST 5 점수]
    E -->|수정 필요| A
    E -->|완료| F[산출물]

    A -.->|추적| G[RTM]
    C -.->|추적| G
    D -.->|추적| G
```

### 3.2 Phase 별 실행

| Phase | 주요 활동 | 산출물 |
|-------|----------|--------|
| **Plan** | 요구사항 명세 | requirements.md |
| **Design** | 아키텍처 설계 | design.md |
| **Develop** | TDD 기반 개발 | 소스 코드, 테스트 |
| **Verify** | 인수 조건 검증 | acceptance.md, 테스트 리포트 |
| **Review** | TRUST 5 품질 평가 | 점수, 리뷰 코멘트 |

---

## 4. 도구 적용 가이드

### 4.1 requirements.md 작성

```yaml
---
spec_id: "example-spec"
version: "1.0.0"
title: "예시 스펙"
status: draft
priority: high
tier: MVP
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 요구사항 테이블
requirements:
  functional:
    - { id: G-SFR-001, tier: MVP, priority: MUST, status: pending }
    - { id: G-SFR-002, tier: Core, priority: SHOULD, status: pending }
  security:
    - { id: G-SER-001, tier: MVP, priority: MUST, status: pending }

---

## 2. 기능 요구사항 (G-SFR-*)

🟢 **[G-SFR-001]** MVP
WHEN [조건]
THE SYSTEM SHALL [행동]해야 한다 (**MUST**)

> Source: 파일 경로
```

### 4.2 design.md 작성

```markdown
## 1. 아키텍처 개요

### 1.1 시스템 아키텍처
```mermaid
graph TB
    A[Client] --> B[API]
    B --> C[Service]
    C --> D[Database]
```

### 1.2 데이터베이스 설계
```mermaid
erDiagram
    MEMBER ||--o{ ROLE : has
```

### 1.3 API 설계
| Method | Endpoint | 설명 |
```

### 4.3 tasks.md 작성

```markdown
## 2. Phase별 작업

### 2.1 Phase 1 (2주)
| Task ID | 작업명 | 상태 | 요구사항 연결 |
|---------|--------|------|---------------|
| T-P1-T1 | 로그인 API 개발 | ☐ | G-SFR-001 |
```

### 4.4 acceptance.md 작성

```markdown
## 3. Gherkin 시나리오

```gherkin
Feature: 기능명
  Scenario: 정상 흐름
    Given 사용자가 로그인 페이지에 있다
    When 유효한 정보를 입력한다
    Then 로그인이 성공한다
```

## 5. 품질 게이트

### 5.1 TRUST 5 점수 기준

| 항목 | 가중치 | 평가 기준 |
|------|--------|----------|
| Traceability | 20% | RTM 완성도 |
| Rapid | 15% | Sprint 달성률 |
| Readable | 15% | EARS 준수율 |
| User-centric | 15% | User Story 반영 |
| Unified | 15% | 3개 파일 준수 |
| Standard | 10% | 가이드 준수 |
| Secured | 10% | G-SER 포함 |

### 5.2 점수 환산公式

```
TRUST+ 점수 =
  (Traceability × 0.20) +
  (Rapid × 0.15) +
  (Readable × 0.15) +
  (User-centric × 0.15) +
  (Unified × 0.15) +
  (Standard × 0.10) +
  (Secured × 0.10)
```

---

## 6. NIA 표준 준수 체크리스트

### 6.1 전자정부 표준 (eGovFrame)

| 항목 | 준수 여부 | 확인 |
|------|-----------|------|
| eGovFrame 5.0.0 호환 | ☐ | |
| 전자정부 공통 서비스 사용 | ☐ | |
| 보안 인증 (전자서명, VPN) | ☐ | |
| 개발 프레임워크 준수 | ☐ | |

### 6.2 NIA 보안 가이드

| 항목 | 준수 여부 | 확인 |
|------|-----------|------|
| OWASP Top 10 대응 | ☐ | |
| SQL Injection 방지 | ☐ | |
| XSS 방지 | ☐ | |
| CSRF 토큰 사용 | ☐ | |
| 비밀번호 정책 (SHA256+) | ☐ | |

---

## 7. 실행 예시

### 7.1 신규 스펙 생성

```bash
# 1. 스펙 생성
gido spec new edu-platform

# 2. requirements.md 작성
cd .gido/specs/edu-platform
# EARS + G-SER로 요구사항 명세

# 3. design.md 작성
# 아키텍처, ERD, API 설계

# 4. tasks.md 작성
# Phase별 작업 정의

# 5. acceptance.md 작성
# Gherkin 시나리오 작성

# 6. 품질 검증
gido quality edu-platform
# TRUST+ 점수 확인
```

### 7.2 개발 사이클

```bash
# 1. Plan Phase
요구사항 명세 완료

# 2. Design Phase
설계 문서 작성 완료

# 3. Develop Phase (TDD)
# Red: 실패 테스트 작성
TEST-FAIL: MemberServiceTest.testLogin()
# Green: 최소 구현
CODE: login() 기본 구현
# Refactor: 리팩토링

# 4. Verify Phase
# Acceptance Test 실행
gido verify edu-platform

# 5. Review Phase
# TRUST+ 점수 확인
gido quality edu-platform
```

---

## 8. 도구 매핑

| 기능 | SDD | NIA | GIDO |
|------|-----|-----|------|
| 명세 | EARS | 요구사항 명세서 | EARS + YAML |
| 추적 | - | RTM | RTM + Git Blame |
| 속도 | Sprint | 반복 개발 | Rapid + DevOps |
| 사용자 | - | User Story | User Story |
| 표준 | 3개 파일 | 전자정부 | Unified Templates |
| 보안 | G-SER | 보안 체크리스트 | G-SER 통합 |
| 테스트 | TDD | Acceptance | TDD + Acceptance |

---

## 9. 참고 문헌

### 9.1 NIA 문서
- NIA "소프트웨어 개발 가이드라인"
- NIA "전자정부 서비스 구축 가이드"
- NIA "정보화 시스템 보안 가이드"

### 9.2 SDD 문서
- "Easy Approach to Requirements Syntax (EARS)"
- "RFC 2119: Key words for use in RFCs"
- GIDO Constitution

---

**버전**: 1.0.0
**작성일**: 2026-01-27
**유지관리자**: GIDO Team
