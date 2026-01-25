# GIDO 통합 요구사항 명세서 템플릿 (Unified Specification Template)

본 템플릿은 **개발 자동화**와 **관리/비즈니스** 양쪽을 지원하는 통합 스펙 형식입니다.

---

## YAML 프론트매터 스키마

```yaml
---
# ═══════════════════════════════════════════════════════════════════
# 메타데이터 (Metadata)
# ═══════════════════════════════════════════════════════════════════
spec_id: "{feature-name}"           # 고유 식별자 (kebab-case)
version: "1.0.0"                    # 시맨틱 버전
title: "{기능명}"                   # 한글 제목
title_en: "{Feature Name}"          # 영문 제목

# 상태 관리
status: draft | review | approved | implemented | archived
priority: critical | high | medium | low
phase: "1.0"                        # 마일스톤/페이즈 번호

# 일정 (관리용)
created_at: "2026-01-25"
updated_at: "2026-01-25"
target_date: "2026-03-01"           # 목표 완료일
actual_date: null                   # 실제 완료일

# 담당자 (관리용)
owner: "{담당자명}"
team: "{팀명}"
stakeholders:
  - name: "{이해관계자}"
    role: "PM | PL | Developer | QA | Client"

# 의존성
dependencies:
  - spec_id: "{other-spec}"
    type: "requires | blocks | relates"
related_files:
  - "src/features/{feature}/"
  - "tests/{feature}/"

# 태그 (검색/필터용)
tags:
  - "{domain}"
  - "{technology}"
  - "{keyword}"

# 비용/공수 (비즈니스용)
estimation:
  effort_days: 5                    # 예상 공수 (일)
  complexity: low | medium | high   # 복잡도
  risk_level: low | medium | high   # 리스크 수준

# 품질 게이트
quality_gates:
  test_coverage: 80                 # 최소 테스트 커버리지 (%)
  security_review: required         # required | optional | not_required
  performance_test: required        # required | optional | not_required
---
```

---

## 통합 요구사항 분류 체계 (Unified Classification)

### 매핑 테이블: GIDO ↔ 정부RFP ↔ 국제표준

| GIDO 코드 | 정부RFP 코드 | ISO/IEEE | 카테고리명 | 설명 |
|-----------|--------------|----------|------------|------|
| **G-SYS** | ECR | - | 시스템 장비구성 | H/W, S/W, 인프라 구성 요건 |
| **G-STD** | STR | - | 표준 요구사항 | 법령, 기술표준, 접근성 지침 |
| **G-FUN** | SFR | ISO 25010 | 기능 요구사항 | 시스템 기능 및 동작 |
| **G-PER** | PER | ISO 25010 | 성능 요구사항 | 처리속도, 가용성, 확장성 |
| **G-INF** | SIR/INR | - | 인터페이스 요구사항 | UI/UX, 시스템 연계 |
| **G-DAT** | DAR | - | 데이터 요구사항 | DB 설계, 데이터 품질 |
| **G-TST** | TER | IEEE 829 | 테스트 요구사항 | 테스트 전략 및 기준 |
| **G-SEC** | SER | ISO 27001 | 보안 요구사항 | 기밀성, 무결성, 접근통제 |
| **G-QUA** | QUR | ISO 25010 | 품질 요구사항 | 신뢰성, 유지보수성 |
| **G-CON** | COR | - | 제약 요구사항 | 법적/기술적 제약조건 |
| **G-MGT** | PMR | PMBOK | 프로젝트 관리 | 일정, 인력, 산출물 |
| **G-SUP** | PSR | - | 프로젝트 지원 | 교육, 기술지원, 하자보수 |

### 요구사항 ID 형식

```
{PREFIX}-{CATEGORY}-{SEQ}

예시:
- G-FUN-AUTH-001    (GIDO 형식)
- SFR-AUTH-001      (정부RFP 형식)
- AUTH-FUN-001      (기능 중심 형식)
```

---

## 문서 본문 템플릿

```markdown
---
spec_id: "user-auth"
version: "1.0.0"
title: "사용자 인증"
title_en: "User Authentication"
status: approved
priority: high
phase: "1.0"
created_at: "2026-01-25"
updated_at: "2026-01-25"
target_date: "2026-02-15"
owner: "홍길동"
team: "Backend"
dependencies:
  - spec_id: "user-management"
    type: "requires"
related_files:
  - "src/auth/"
  - "tests/auth/"
tags:
  - "authentication"
  - "security"
  - "jwt"
estimation:
  effort_days: 5
  complexity: medium
  risk_level: low
quality_gates:
  test_coverage: 85
  security_review: required
  performance_test: optional
---

# 사용자 인증 (User Authentication)

## 1. 용어 정의 (RFC 2119)

| 키워드 | 의미 | 설명 |
|--------|------|------|
| **MUST** | 필수 | 절대적으로 요구되는 사항 |
| **MUST NOT** | 금지 | 절대적으로 금지되는 사항 |
| **SHOULD** | 권장 | 특별한 사유 없이는 구현 권장 |
| **SHOULD NOT** | 비권장 | 특별한 사유 없이는 구현 비권장 |
| **MAY** | 선택 | 선택적 구현 사항 |

## 2. 구문 규칙 (EARS Pattern)

| 패턴 | 구문 | 용도 |
|------|------|------|
| Ubiquitous | `The system SHALL <action>` | 보편적 요건 |
| Event-driven | `WHEN <trigger>, the system SHALL <action>` | 이벤트 반응 |
| State-driven | `WHILE <state>, the system SHALL <action>` | 상태 기반 동작 |
| Optional | `WHERE <feature> is included, the system SHALL <action>` | 선택적 기능 |
| Unwanted | `IF <condition>, THEN the system SHALL <action>` | 예외 처리 |

---

## 3. 요구사항 상세

### 3.1. 시스템/인프라 (G-SYS / ECR)

```yaml
# 요구사항 블록 (자동화용)
- id: G-SYS-AUTH-001
  title: "인증 서버 구성"
  ears: ubiquitous
  level: MUST
  description: |
    시스템은 인증 전용 서버를 독립적으로 구성해야 한다.
  rationale: "보안 격리 및 확장성 확보"
  acceptance:
    - "인증 서버가 별도 인스턴스로 구동됨"
    - "다른 서비스와 네트워크 분리됨"
  source: "[RFP-ECR-001]"
  status: pending
```

**[G-SYS-AUTH-001] 인증 서버 구성**
- 시스템은 **MUST** 인증 전용 서버를 독립적으로 구성해야 한다.
- 근거: 보안 격리 및 확장성 확보
- 출처: [RFP-ECR-001]

### 3.2. 표준 (G-STD / STR)

```yaml
- id: G-STD-AUTH-001
  title: "OAuth 2.0 표준 준수"
  ears: ubiquitous
  level: MUST
  description: |
    시스템은 OAuth 2.0 표준(RFC 6749)을 준수하여 인증을 구현해야 한다.
  acceptance:
    - "Authorization Code Flow 지원"
    - "PKCE 확장 지원"
  source: "[RFP-STR-002]"
```

**[G-STD-AUTH-001] OAuth 2.0 표준 준수**
- 시스템은 **MUST** OAuth 2.0 표준(RFC 6749)을 준수해야 한다.

### 3.3. 기능 (G-FUN / SFR)

```yaml
- id: G-FUN-AUTH-001
  title: "로그인 인증"
  ears: event-driven
  trigger: "사용자가 유효한 이메일과 비밀번호를 입력하면"
  level: MUST
  description: |
    시스템은 인증하고 JWT 토큰을 반환해야 한다.
  acceptance:
    - "200 OK + access_token, refresh_token 반환"
    - "토큰 만료시간 포함"
  test_cases:
    - "TC-AUTH-001: 정상 로그인"
    - "TC-AUTH-002: 잘못된 비밀번호"
  source: "[RFP-SFR-001]"
```

**[G-FUN-AUTH-001] 로그인 인증**
- **WHEN** 사용자가 유효한 이메일과 비밀번호를 입력하면,
- 시스템은 **MUST** 인증하고 JWT 토큰을 반환해야 한다.

```yaml
- id: G-FUN-AUTH-002
  title: "SNS 간편 로그인"
  ears: event-driven
  trigger: "사용자가 SNS 로그인 버튼을 클릭하면"
  level: SHOULD
  description: |
    시스템은 네이버, 카카오, 구글 계정으로 간편 로그인을 제공해야 한다.
  providers:
    - naver
    - kakao
    - google
  source: "[RFP-SFR-010]"
```

**[G-FUN-AUTH-002] SNS 간편 로그인**
- **WHEN** 사용자가 SNS 로그인 버튼을 클릭하면,
- 시스템은 **SHOULD** 네이버, 카카오, 구글 계정으로 로그인을 제공해야 한다.

### 3.4. 성능 (G-PER / PER)

```yaml
- id: G-PER-AUTH-001
  title: "인증 응답 시간"
  ears: ubiquitous
  level: MUST
  description: |
    시스템은 인증 요청에 대해 1초 이내에 응답해야 한다.
  metrics:
    response_time_p95: "< 1000ms"
    response_time_p99: "< 2000ms"
  load_conditions:
    concurrent_users: 1000
    requests_per_second: 500
  source: "[RFP-PER-001]"
```

**[G-PER-AUTH-001] 인증 응답 시간**
- 시스템은 **MUST** 인증 요청에 대해 1초 이내에 응답해야 한다.
- 조건: 동시 사용자 1,000명, 초당 500 요청

```yaml
- id: G-PER-AUTH-002
  title: "장애 복구 시간"
  ears: event-driven
  trigger: "인증 서버 장애 발생 시"
  level: MUST
  description: |
    시스템은 5분 이내에 Fail-over를 수행하여 서비스 연속성을 보장해야 한다.
  metrics:
    rto: "5min"
    rpo: "0"
  source: "[RFP-PER-002]"
```

**[G-PER-AUTH-002] 장애 복구**
- **WHEN** 인증 서버 장애 발생 시,
- 시스템은 **MUST** 5분 이내에 Fail-over를 수행해야 한다.

### 3.5. 인터페이스 (G-INF / SIR·INR)

```yaml
- id: G-INF-AUTH-001
  title: "로그인 UI 반응형"
  ears: state-driven
  state: "모바일 기기로 접속하는 경우"
  level: MUST
  description: |
    시스템은 반응형 웹 기술을 적용하여 최적화된 로그인 화면을 제공해야 한다.
  breakpoints:
    mobile: "< 768px"
    tablet: "768px - 1024px"
    desktop: "> 1024px"
  source: "[RFP-SIR-001]"
```

**[G-INF-AUTH-001] 로그인 UI 반응형**
- **WHILE** 모바일 기기로 접속하는 경우,
- 시스템은 **MUST** 반응형 웹으로 최적화된 화면을 제공해야 한다.

### 3.6. 데이터 (G-DAT / DAR)

```yaml
- id: G-DAT-AUTH-001
  title: "세션 데이터 저장"
  ears: ubiquitous
  level: MUST
  description: |
    시스템은 세션 정보를 Redis에 저장하고 TTL을 설정해야 한다.
  schema:
    session_id: "string (UUID)"
    user_id: "string"
    created_at: "timestamp"
    expires_at: "timestamp"
  ttl: "24h"
  source: "[RFP-DAR-001]"
```

**[G-DAT-AUTH-001] 세션 데이터 저장**
- 시스템은 **MUST** 세션 정보를 Redis에 저장하고 TTL(24h)을 설정해야 한다.

### 3.7. 테스트 (G-TST / TER)

```yaml
- id: G-TST-AUTH-001
  title: "인증 단위 테스트"
  ears: ubiquitous
  level: MUST
  description: |
    인증 모듈은 80% 이상의 코드 커버리지를 유지해야 한다.
  coverage:
    line: ">= 80%"
    branch: ">= 70%"
  test_types:
    - unit
    - integration
  source: "[RFP-TER-001]"
```

**[G-TST-AUTH-001] 인증 단위 테스트**
- 인증 모듈은 **MUST** 80% 이상의 코드 커버리지를 유지해야 한다.

### 3.8. 보안 (G-SEC / SER)

```yaml
- id: G-SEC-AUTH-001
  title: "비밀번호 암호화"
  ears: event-driven
  trigger: "사용자가 비밀번호를 입력할 때"
  level: MUST
  description: |
    시스템은 일방향 암호화 함수(bcrypt, Argon2)를 사용하여 저장해야 한다.
  algorithm: "bcrypt | argon2id"
  min_cost: 12
  source: "[RFP-SER-002]"
```

**[G-SEC-AUTH-001] 비밀번호 암호화**
- **WHEN** 사용자가 비밀번호를 입력할 때,
- 시스템은 **MUST** 일방향 암호화(bcrypt/Argon2)로 저장해야 한다.

```yaml
- id: G-SEC-AUTH-002
  title: "로그인 시도 제한"
  ears: event-driven
  trigger: "사용자가 5회 이상 로그인에 실패할 경우"
  level: MUST
  description: |
    시스템은 접속을 중단시키고 계정을 잠금 처리해야 한다.
  lockout:
    max_attempts: 5
    lockout_duration: "30min"
    reset_after: "24h"
  source: "[RFP-SER-003]"
```

**[G-SEC-AUTH-002] 로그인 시도 제한**
- **WHEN** 사용자가 5회 이상 로그인에 실패할 경우,
- 시스템은 **MUST** 계정을 30분간 잠금 처리해야 한다.

### 3.9. 품질 (G-QUA / QUR)

```yaml
- id: G-QUA-AUTH-001
  title: "가용성 보장"
  ears: ubiquitous
  level: MUST
  description: |
    인증 서비스는 연간 99.9% 이상의 가용성을 보장해야 한다.
  sla:
    availability: "99.9%"
    downtime_monthly: "< 43min"
  source: "[RFP-QUR-001]"
```

**[G-QUA-AUTH-001] 가용성 보장**
- 인증 서비스는 **MUST** 연간 99.9% 이상의 가용성을 보장해야 한다.

### 3.10. 제약 (G-CON / COR)

```yaml
- id: G-CON-AUTH-001
  title: "개인정보보호법 준수"
  ears: ubiquitous
  level: MUST
  description: |
    시스템은 개인정보보호법 및 정보통신망법을 준수해야 한다.
  regulations:
    - "개인정보보호법"
    - "정보통신망법"
    - "전자서명법"
  source: "[RFP-COR-001]"
```

**[G-CON-AUTH-001] 개인정보보호법 준수**
- 시스템은 **MUST** 개인정보보호법 및 정보통신망법을 준수해야 한다.

### 3.11. 프로젝트 관리 (G-MGT / PMR)

```yaml
- id: G-MGT-AUTH-001
  title: "인증 모듈 산출물"
  ears: ubiquitous
  level: MUST
  description: |
    인증 모듈 개발 완료 시 다음 산출물을 제출해야 한다.
  deliverables:
    - "설계 문서 (API 명세서)"
    - "소스 코드"
    - "테스트 결과서"
    - "사용자 매뉴얼"
  milestone: "Phase 1.0"
  source: "[RFP-PMR-001]"
```

**[G-MGT-AUTH-001] 산출물 제출**
- 인증 모듈 개발 완료 시 **MUST** 설계문서, 소스코드, 테스트결과서를 제출해야 한다.

### 3.12. 프로젝트 지원 (G-SUP / PSR)

```yaml
- id: G-SUP-AUTH-001
  title: "인증 모듈 기술지원"
  ears: ubiquitous
  level: SHOULD
  description: |
    시스템은 운영 개시 후 1년간 기술지원을 제공해야 한다.
  support:
    duration: "12months"
    sla_response: "4h (business hours)"
    channels:
      - "이메일"
      - "전화"
      - "원격지원"
  source: "[RFP-PSR-001]"
```

**[G-SUP-AUTH-001] 기술지원**
- 시스템은 **SHOULD** 운영 개시 후 1년간 기술지원을 제공해야 한다.

---

## 4. 수락 기준 (Acceptance Criteria)

```yaml
acceptance_criteria:
  - id: AC-001
    requirement: G-FUN-AUTH-001
    given: "사용자가 로그인 페이지에 있고"
    when: "유효한 이메일과 비밀번호를 입력하면"
    then: "JWT 토큰을 반환받아 대시보드로 이동한다"
    status: pending

  - id: AC-002
    requirement: G-SEC-AUTH-002
    given: "사용자가 4회 로그인 실패 상태이고"
    when: "5번째 로그인 시도가 실패하면"
    then: "계정이 30분간 잠금되고 안내 메시지가 표시된다"
    status: pending
```

### 체크리스트

- [ ] [G-FUN-AUTH-001] 로그인 인증 동작
- [ ] [G-FUN-AUTH-002] SNS 간편 로그인 동작
- [ ] [G-SEC-AUTH-001] 비밀번호 암호화 적용
- [ ] [G-SEC-AUTH-002] 로그인 시도 제한 동작
- [ ] [G-PER-AUTH-001] 인증 응답 시간 1초 이내
- [ ] [G-TST-AUTH-001] 테스트 커버리지 80% 이상

---

## 5. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-25 | 최초 작성 | GIDO |

---

## 6. 출처 매핑 (Source Reference)

| 요구사항 ID | RFP 출처 | 페이지 |
|-------------|----------|--------|
| G-FUN-AUTH-001 | [RFP-SFR-001] | p.15 |
| G-SEC-AUTH-001 | [RFP-SER-002] | p.28 |
| G-PER-AUTH-001 | [RFP-PER-001] | p.22 |
```

---

## 자동화 지원 기능

### 1. 상태 필터링 (CLI 자동화)

```bash
# 미완료 요구사항 조회
gido spec list --status pending

# 보안 요구사항만 조회
gido spec list --category G-SEC

# 고우선순위 조회
gido spec list --priority high --priority critical
```

### 2. 의존성 그래프 생성

```bash
# 의존성 시각화
gido spec graph --output mermaid

# 출력 예시:
# graph TD
#   user-auth --> user-management
#   user-auth --> notification
```

### 3. 진행률 대시보드

```bash
# 스펙별 진행률
gido spec progress

# 출력 예시:
# user-auth: ████████░░ 80% (16/20 requirements)
# - G-FUN: 100% (8/8)
# - G-SEC: 75% (3/4)
# - G-PER: 50% (2/4)
```

### 4. 보고서 생성 (관리용)

```bash
# Excel 보고서 생성
gido export --format xlsx --template management

# PDF 보고서 생성
gido export --format pdf --template client
```

---

## 템플릿 선택 가이드

| 용도 | 권장 카테고리 | 필수 필드 |
|------|---------------|-----------|
| **개발팀 내부** | G-FUN, G-DAT, G-TST | spec_id, acceptance, test_cases |
| **보안 감사** | G-SEC, G-CON | level, source, regulations |
| **고객 제출** | 전체 | 모든 필드 + source mapping |
| **MVP 빠른 개발** | G-FUN, G-PER | spec_id, level, acceptance |
