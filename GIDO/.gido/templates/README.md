# GIDO 스펙 템플릿

이 디렉토리는 **LLM이 스펙 생성 시 참고**하기 위한 템플릿 모음입니다.

## 4-파일 스펙 체계 (Frontmatter + Body)

GIDO는 **Frontmatter(자동화) + Body(사람)** 하이브리드 방식을 사용합니다:

```
.gido/specs/{feature}/
├── requirements.md    # 요구사항 정의 (EARS + RFC 2119)
├── design.md          # 기술 설계 (아키텍처, 다이어그램)
├── acceptance.md      # 인수 조건 (품질 게이트, Gherkin 시나리오)
└── tasks.md           # 구현 계획 (마일스톤, 의존성 트리, 작업 목록)
```

### Frontmatter + Body 구조

```markdown
# feature.md
---
spec_id: "feature"

# 자동화용 테이블 (CLI가 파싱)
requirements:
  - { id: G-SFR-001, tier: MVP, status: pending }

quality_gates:
  test_coverage: 80
---

## Body (사람이 읽음)

✅ **[G-SFR-001]** MVP
WHEN 사용자가 로그인하면
THE SYSTEM SHALL JWT 토큰을 반환해야 한다 (MUST)
```

### 파일별 역할

| 파일 | Frontmatter (자동화) | Body (사람) |
|------|---------------------|-------------|
| `requirements.md` | requirements[], quality_gates | EARS 요구사항 서술 |
| `design.md` | components[], file_mapping[] | 아키텍처 다이어그램 |
| `acceptance.md` | acceptance[], definition_of_done | Gherkin 시나리오 |
| `tasks.md` | milestones[], tasks[], risks[] | 구현 계획 서술 |

### CLI 자동화 예시

```bash
# Frontmatter 파싱하여 진행률 계산
$ gido spec status user-auth
Requirements: 5/8 implemented (62%)
Tasks: 3/10 completed (30%)
Acceptance: 2/5 passed (40%)

# 요구사항-코드 동기화 검증
$ gido sync user-auth
✅ G-SFR-001: src/auth/login.rs:42 (@spec G-SFR-001)
⚠️ G-SFR-002: Not implemented
✅ G-SFR-003: tests/auth_test.rs:15 (it('G-SFR-003: ...'))
Sync rate: 66%

# 리포트 생성
$ gido spec report user-auth --format html
Generated: user-auth-report.html
```

---

## 사용 방법

### 1. CLI에서 템플릿 사용
```bash
gido spec new my-feature --template cli-cicd
```

### 2. LLM 스펙 생성 시 참고
스펙 작성 시 이 디렉토리의 템플릿을 참고하여 **EARS + RFC 2119** 형식으로 작성하세요.

---

## 기본 템플릿

| 파일 | 설명 |
|------|------|
| `requirements.md` | 요구사항 템플릿 (EARS + RFC 2119) |
| `design.md` | 기술 설계 템플릿 (Mermaid 다이어그램) |
| `acceptance.md` | 인수 조건 템플릿 (Gherkin 시나리오) |
| `tasks.md` | 구현 계획 템플릿 (마일스톤, 의존성 트리) |

---

## 예제 템플릿 (샘플 스펙)

| 템플릿 | 설명 | 티어 구성 |
|--------|------|-----------|
| `cli-cicd` | CI/CD 통합 CLI | MVP 11, Core 10 |
| `docs-site` | 문서 사이트 | MVP 13, Core 4, Product 1 |
| `export-html-ui` | HTML UI 내보내기 | MVP 18, Core 9, Product 7 |
| `spec-sync` | 스펙 동기화 | MVP 21, Core 7, Product 1 |
| `spec-workflow` | 스펙 워크플로우 | MVP 18, Core 17, Product 15, RFP 7 |

---

## 티어 시스템

| 아이콘 | 티어 | 의미 |
|--------|------|------|
| 🟢 | MVP | Minimum Viable Product - 최소 기능, 필수 구현 |
| 🔵 | Core | Core Features - 핵심 기능, 1차 출시 |
| 🟡 | Product | Product Features - 제품 기능, 차후 추가 |
| 🔴 | RFP | Request for Proposal - 제안서 수준, 미래 계획 |

---

## 스펙 형식 (EARS + RFC 2119)

### EARS 패턴

```markdown
# Ubiquitous (항상 적용)
시스템은 **MUST** [기능]을 제공해야 한다

# Event-Driven (이벤트 기반)
WHEN [이벤트 발생]
THE SYSTEM SHALL [행동]해야 한다

# State-Driven (상태 기반)
WHILE [상태]
THE SYSTEM SHALL [행동]해야 한다

# Unwanted Behavior (원치 않는 동작)
IF [조건]
THEN THE SYSTEM SHALL [방지 동작]해야 한다

# Optional Feature (선택 기능)
WHERE [조건]
THE SYSTEM MAY [선택 기능]을 제공할 수 있다
```

### RFC 2119 키워드

| 키워드 | 의미 | 예외 허용 |
|--------|------|-----------|
| **MUST/SHALL** | 절대 필수 | 불가 |
| **SHOULD** | 권장 | 가능 (정당한 사유 필요) |
| **MAY** | 선택적 | 가능 |

### 예시

```markdown
🟢 **[G-SFR-001]** MVP: 사용자 인증
WHEN 사용자가 유효한 이메일과 비밀번호를 입력하면
THE SYSTEM SHALL 인증하고 JWT 토큰을 반환해야 한다 (**MUST**)

🔵 **[G-SFR-002]** Core: 소셜 로그인
WHEN 사용자가 소셜 로그인을 선택하면
THE SYSTEM SHOULD OAuth 제공자를 통해 인증해야 한다 (**SHOULD**)
```

---

## 의존성 트리 시각화 (tasks.md)

### Mermaid 예시

```mermaid
graph TD
    SPEC[현재 스펙]
    DEP1[의존 스펙 1]
    DEP2[의존 스펙 2]

    DEP1 --> SPEC
    DEP2 --> SPEC

    classDef current fill:#4ade80,stroke:#166534
    classDef dependency fill:#60a5fa,stroke:#1d4ed8
    class SPEC current
    class DEP1,DEP2 dependency
```

### 마일스톤 의존성

```mermaid
graph LR
    M1[M1: Foundation] --> M2[M2: Core]
    M2 --> M3[M3: Integration]
    M3 --> M4[M4: Polish]

    classDef primary fill:#4ade80
    classDef secondary fill:#fbbf24
    classDef optional fill:#94a3b8
```

---

## 인수 테스트 (acceptance.md)

### Gherkin 형식

```gherkin
Feature: 사용자 인증
  As a 사용자
  I want to 로그인하고 싶다
  So that 서비스를 이용할 수 있다

  Scenario: 정상 로그인
    Given 유효한 계정이 존재할 때
    When 올바른 이메일과 비밀번호로 로그인하면
    Then JWT 토큰이 반환된다
    And 사용자 정보가 포함된다

  Scenario: 잘못된 비밀번호
    Given 유효한 계정이 존재할 때
    When 잘못된 비밀번호로 로그인하면
    Then 401 에러가 반환된다
    And "Invalid credentials" 메시지가 표시된다
```

---

## 추적 매트릭스

```
Requirement → Design → Task → Acceptance → Test

G-SFR-001 → CoreService → TASK-001 → AC-001 → test_auth.rs
```

| Requirement | Design Component | Task | AC | Test File |
|-------------|------------------|------|-----|-----------|
| G-SFR-001 | CoreService | TASK-001 | AC-001 | test_auth.rs |
| G-SFR-002 | OAuthService | TASK-010 | AC-002 | test_oauth.rs |
