# 워크플랫폼 백엔드: Acceptance Criteria

---
spec_id: "workplatform-backend"
phase: "acceptance"
version: "1.0.0"
created_at: "2026-01-27 16:00:00"
updated_at: "2026-01-27 16:00:00"

# 자동화용 인수 조건 테이블
acceptance:
  - { id: AC-001, reqs: [G-SFR-001], test: tests/Feature/Auth/LoginTest.php, status: pending }
  - { id: AC-002, reqs: [G-SFR-002], test: tests/Feature/Auth/RegisterTest.php, status: pending }
  - { id: AC-003, reqs: [G-SFR-003], test: tests/Feature/Auth/SSOTest.php, status: pending }
  - { id: AC-004, reqs: [G-SFR-005, G-SFR-006], test: tests/Feature/Todo/TodoCRUDTest.php, status: pending }
  - { id: AC-005, reqs: [G-SFR-008], test: tests/Feature/Todo/ApprovalLineTest.php, status: pending }
  - { id: AC-006, reqs: [G-SFR-009, G-SFR-013], test: tests/Feature/Todo/ApprovalActionTest.php, status: pending }
  - { id: AC-007, reqs: [G-SFR-010], test: tests/Feature/Todo/AdminApproveTest.php, status: pending }
  - { id: AC-008, reqs: [G-SFR-011], test: tests/Feature/Approval/ApprovalListTest.php, status: pending }
  - { id: AC-009, reqs: [G-SFR-014, G-SFR-015], test: tests/Feature/Approval/ExpenseTest.php, status: pending }
  - { id: AC-010, reqs: [G-SFR-016], test: tests/Feature/Board/BoardCRUDTest.php, status: pending }
  - { id: AC-011, reqs: [G-SFR-021], test: tests/Feature/AI/CacheTest.php, status: pending }
  - { id: AC-012, reqs: [G-SFR-025], test: tests/Feature/Notification/SendTest.php, status: pending }
  - { id: AC-013, reqs: [G-SER-001, G-SER-002, G-SER-003], test: tests/Feature/Security/SecurityTest.php, status: pending }

# 품질 게이트
quality_gates:
  code:
    test_coverage: 75
    lint_warnings: 0
    type_coverage: 90
    doc_coverage: 70
  performance:
    api_response_p95: 500ms
    db_query_p95: 200ms
    cache_hit_rate: 30
    concurrent_users: 1000
  security:
    input_validation: true
    sql_injection_prevention: true
    xss_prevention: true
    csrf_protection: true

# 완료 정의
definition_of_done:
  functional:
    - all_acceptance_tests_pass
    - unit_test_coverage_75
    - integration_tests_pass
    - api_tests_pass
  documentation:
    - api_reference
    - database_schema
    - deployment_guide
  quality:
    - lint_zero_warnings
    - phpstan_level_5
    - security_audit_pass
    - code_review_done
---

## 1. Quality Gate Criteria (품질 게이트 기준)

### 1.1 코드 품질

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 테스트 커버리지 | >= 75% | `phpunit --coverage-html` |
| 린트 경고 | 0 | `phpstan analyse --level=5` |
| 타입 검사 | >= 90% | PHPStan Level 5 |
| 문서 커버리지 | >= 70% | PHPDoc 검증 |

### 1.2 성능 기준

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| API 응답 시간 | < 500ms (p95) | Laravel Telescope |
| DB 쿼리 시간 | < 200ms (p95) | 쿼리 로그 분석 |
| 캐시 적중률 | > 30% | Redis 모니터링 |
| 동시 접속자 | > 1000 | Apache Bench |

### 1.3 보안 기준

| 기준 | 검증 방법 |
|------|-----------|
| 입력 검증 | Form Request 검증 테스트 |
| SQL 인젝션 방지 | Eloquent 사용 확인 |
| XSS 방지 | 이스케이프 확인 |
| CSRF 방지 | CSRF 토큰 확인 |
| 권한 검증 | RBAC 테스트 |

---

## 2. Acceptance Test Scenarios (인수 테스트 시나리오)

### AC-001: 로그인 API

**Requirement Reference**: G-SFR-001

```gherkin
Feature: 사용자 로그인
  As a 사용자
  I want to 로그인하려면
  So that 인증 토큰을 받을 수 있다

  Scenario: 정상 로그인
    Given 등록된 사용자가 있다
    When 이메일과 비밀번호로 POST /api/v4/auth/login 요청한다
    Then 상태 코드 200이 반환된다
    And JWT 토큰이 반환된다
    And 사용자 정보가 반환된다

  Scenario: 잘못된 자격증명
    Given 등록된 사용자가 있다
    When 잘못된 비밀번호로 POST /api/v4/auth/login 요청한다
    Then 상태 코드 401이 반환된다
    And 에러 메시지가 반환된다

  Scenario: 미등록 사용자
    Given 등록되지 않은 이메일이다
    When POST /api/v4/auth/login 요청한다
    Then 상태 코드 401이 반환된다
```

---

### AC-002: 회원가입 API

**Requirement Reference**: G-SFR-002

```gherkin
Feature: 사용자 회원가입
  As a 사용자
  I want to 회원가입하려면
  So that 계정을 생성할 수 있다

  Scenario: 정상 회원가입
    Given 유효한 사용자 정보다
    When POST /api/v4/auth/register 요청한다
    Then 상태 코드 201이 반환된다
    And 사용자가 생성된다
    And 초기 권한이 할당된다

  Scenario: 중복 이메일
    Given 이미 등록된 이메일이다
    When POST /api/v4/auth/register 요청한다
    Then 상태 코드 422가 반환된다
    And "이미 존재하는 이메일입니다" 메시지가 반환된다

  Scenario: 유효성 검증 실패
    Given 유효하지 않은 이메일 형식이다
    When POST /api/v4/auth/register 요청한다
    Then 상태 코드 422가 반환된다
    And 검증 에러가 반환된다
```

---

### AC-003: SSO 연동

**Requirement Reference**: G-SFR-003

```gherkin
Feature: Mattermost SSO
  As a 사용자
  I want to SSO로 로그인하려면
  So that 별도 비밀번호 없이 로그인할 수 있다

  Scenario: SSO 로그인 성공
    Given Mattermost에서 SSO 요청이 온다
    When 사용자 정보가 검증된다
    Then JWT 토큰이 발급된다
    And 사용자가 로그인된다

  Scenario: 미등록 사용자 SSO
    Given Mattermost에서 SSO 요청이 온다
    When 사용자가 DB에 없다
    Then 사용자가 자동 생성된다
    And JWT 토큰이 발급된다
```

---

### AC-004: 업무일지 CRUD

**Requirement Reference**: G-SFR-005, G-SFR-006

```gherkin
Feature: 업무일지 관리
  As a 사용자
  I want to 업무일지를 관리하려면
  So that 업무 내용을 기록할 수 있다

  Scenario: 업무일지 등록
    Given 인증된 사용자다
    When POST /api/v4/todo 요청한다
      | title | 2025-10-28 |
      | morning_data | {"content":"오전 업무"} |
      | afternoon_data | {"content":"오후 업무"} |
    Then 상태 코드 201이 반환된다
    And 업무일지가 생성된다
    And morning_data, afternoon_data가 JSON으로 저장된다

  Scenario: 업무일지 수정
    Given 작성중(approval_status=0)인 업무일지가 있다
    When PUT /api/v4/todo/{id} 요청한다
    Then 상태 코드 200이 반환된다
    And 업무일지가 수정된다

  Scenario: 결재된 업무일지 수정 불가
    Given 결재중(approval_status=2)인 업무일지가 있다
    When PUT /api/v4/todo/{id} 요청한다
    Then 상태 코드 403이 반환된다
    And "이미 결재 요청된 업무일지입니다" 메시지가 반환된다

  Scenario: 업무일지 삭제
    Given 작성중(approval_status=0)인 업무일지가 있다
    When DELETE /api/v4/todo/{id} 요청한다
    Then 상태 코드 200이 반환된다
    And 업무일지가 삭제된다
```

---

### AC-005: 결재라인 자동 생성

**Requirement Reference**: G-SFR-008

```gherkin
Feature: 결재라인 자동 생성
  As a 시스템
  I want to 결재라인을 자동으로 생성하려면
  So that 결재 프로세스가 자동화된다

  Scenario: 결재라인 생성
    Given 업무일지가 결재 요청된다
    When 결재라인 생성 로직이 실행된다
    Then 조직도 기반으로 결재자가 생성된다
    And 팀장 → 본부장 순서로 생성된다
    And 첫 번째 결재자의 status는 2(결재중)이다
    And 나머지 결재자의 status는 0(대기)이다

  Scenario: 휴직자 스킵
    Given 결재라인에 휴직자가 있다
    When 결재라인이 생성된다
    Then 휴직자의 skip_flag는 1이다
    And 휴직자는 결재 순서에서 제외된다

  Scenario: 결재자 스냅샷
    Given 결재라인이 생성된다
    When 결재자 스냅샷이 생성된다
    Then 현재 이름과 직급이 저장된다
    And 나중에 결재자 정보가 변경되어도 스냅샷이 유지된다
```

---

### AC-006: 결재 승인/반려

**Requirement Reference**: G-SFR-009, G-SFR-013

```gherkin
Feature: 결재 승인/반려
  As a 결재자
  I want to 결재를 승인하거나 반려하려면
  So that 결재 프로세스를 진행할 수 있다

  Scenario: 결재 승인 (중간 결재자)
    Given 결재중인 결재가 있다
    And 현재 사용자가 현재 결재자다
    When POST /api/v4/todo/{id}/approve 요청한다
    Then 현재 결재의 status는 3(승인)이 된다
    And 다음 결재자의 status는 2(결재중)가 된다
    And 알림이 발송된다

  Scenario: 결재 승인 (마지막 결재자)
    Given 결재중인 결재가 있다
    And 현재 사용자가 마지막 결재자다
    When POST /api/v4/todo/{id}/approve 요청한다
    Then 현재 결재의 status는 3(승인)이 된다
    And todo의 approval_status는 3(결재완료)가 된다
    And 알림이 발송된다

  Scenario: 결재 반려
    Given 결재중인 결재가 있다
    And 현재 사용자가 현재 결재자다
    When POST /api/v4/todo/{id}/reject 요청한다
    Then 현재 결재의 status는 1(반려)가 된다
    And 이후 모든 결재자의 status는 1(반려)가 된다
    And todo의 approval_status는 1(반려)가 된다
    And 작성자에게 알림이 발송된다
```

---

### AC-007: 관리자 직권 승인

**Requirement Reference**: G-SFR-010

```gherkin
Feature: 관리자 직권 승인
  As a 관리자
  I want to 직권 승인을 하려면
  So that 결재를 즉시 완료할 수 있다

  Scenario: 직권 승인
    Given 관리자(is_admin=true)다
    And 결재중인 업무일지가 있다
    When POST /api/v4/todo/{id}/admin-approve 요청한다
    Then 모든 결재자의 status는 3(승인)이 된다
    And todo의 approval_status는 3(결재완료)가 된다
    And 의견에 "[관리자 직권 승인]" 접두사가 추가된다

  Scenario: 일반 사용자 직권 승인 시도
    Given 일반 사용자(is_admin=false)다
    When POST /api/v4/todo/{id}/admin-approve 요청한다
    Then 상태 코드 403이 반환된다
    And "권한이 없습니다" 메시지가 반환된다
```

---

### AC-008: 결재 목록 API

**Requirement Reference**: G-SFR-011

```gherkin
Feature: 결재 목록 조회
  As a 사용자
  I want to 결재 목록을 조회하려면
  So that 내 결재 현황을 확인할 수 있다

  Scenario: 결재 목록 필터링
    Given 여러 결재 상태의 업무일지가 있다
    When GET /api/v4/approval/undecided?status=2 요청한다
    Then 결재중(approval_status=2)인 목록만 반환된다
    And 페이지네이션 정보가 포함된다

  Scenario: 페이지네이션
    Given 30개의 업무일지가 있다
    When GET /api/v4/approval/undecided?page=1&pageSize=15 요청한다
    Then 15개의 업무일지가 반환된다
    And current_page는 1이다
    And total은 30이다
```

---

### AC-009: 경비 처리

**Requirement Reference**: G-SFR-014, G-SFR-015

```gherkin
Feature: 경비 처리
  As a 사용자
  I want to 경비 내역을 처리하려면
  So that 비용을 정산할 수 있다

  Scenario: 경비 데이터 저장
    Given 업무일지에 경비 내역이 있다
    When 결재가 요청된다
    Then expense_data가 JSON으로 저장된다
    And ApprovalExpense 테이블에 상세 내역이 생성된다
    And 유류비, 개인카드, 법인카드 정보가 분리된다

  Scenario: 경비 내역 구조
    Given expense_data가 있다
    When expense_data를 조회한다
    Then fuel 필드가 있다
      | departure | arrival | distance | amount |
      | 출발지    | 목적지  | 100km    | 50000 |
    And personalCard 배열이 있다
    And corporateCard 배열이 있다
```

---

### AC-010: 게시판 CRUD

**Requirement Reference**: G-SFR-016

```gherkin
Feature: 게시판 관리
  As a 사용자
  I want to 게시글을 관리하려면
  So than 정보를 공유할 수 있다

  Scenario: 게시글 목록 조회
    Given 게시글들이 있다
    When GET /api/v4/board 요청한다
    Then 게시글 목록이 반환된다
    And 페이지네이션이 적용된다
    And 카테고리별 필터링이 가능하다

  Scenario: 게시글 상세 조회
    Given 게시글이 있다
    When GET /api/v4/board/{id} 요청한다
    Then 게시글 상세 정보가 반환된다
    And 작성자 정보가 포함된다
    And 조회수가 증가한다

  Scenario: 게시글 작성
    Given 인증된 사용자다
    When POST /api/v4/board 요청한다
    Then 상태 코드 201이 반환된다
    And 게시글이 생성된다
```

---

### AC-011: AI 캐싱

**Requirement Reference**: G-SFR-021

```gherkin
Feature: AI 응답 캐싱
  As a 시스템
  I want to AI 응답을 캐싱하려면
  So that 중복 요청을 최적화할 수 있다

  Scenario: 캐시 저장
    Given AI가 새로운 응답을 생성한다
    When 응답이 생성된다
    Then 입력이 SHA256으로 해싱된다
    And 응답이 Redis에 저장된다
    And TTL은 7일이다

  Scenario: 캐시 조회
    Given 이전에 캐시된 응답이 있다
    When 동일한 입력으로 요청이 온다
    Then API 호출 없이 캐시가 반환된다
    And 응답 시간이 100ms 이내이다

  Scenario: 캐시 만료
    Given 캐시된 응답이 있다
    And 7일이 경과했다
    When 동일한 입력으로 요청이 온다
    Then 캐시는 만료되었다
    And 새로운 API 호출이 이루어진다
```

---

### AC-012: 알림 발송

**Requirement Reference**: G-SFR-025

```gherkin
Feature: 알림 발송
  As a 시스템
  I want to 알림을 발송하려면
  So that 사용자에게 실시간 정보를 전달할 수 있다

  Scenario: 알림 발송
    Given 알림을 생성할 이벤트가 발생했다
    When NotificationService::sendNotification이 호출된다
    Then 알림이 DB에 저장된다
    And WebSocket으로 브로드캐스트된다
    And 대상 사용자에게 실시간으로 전달된다

  Scenario: 알림 조회
    Given 사용자에게 알림이 있다
    When GET /api/v4/notification 요청한다
    Then 알림 목록이 반환된다
    And unread_count가 포함된다
```

---

### AC-013: 보안 기준

**Requirement Reference**: G-SER-001, G-SER-002, G-SER-003

```gherkin
Feature: 보안 및 권한
  As a 시스템
  I want to 보안을 유지하려면
  So that 데이터를 보호할 수 있다

  Scenario: JWT 인증
    Given 보호된 API 엔드포인트가 있다
    When JWT 토큰 없이 요청한다
    Then 상태 코드 401이 반환된다
    And "인증이 필요합니다" 메시지가 반환된다

  Scenario: Rate Limiting
    Given 사용자가 요청을 보낸다
    When 1분에 100회 이상 요청한다
    Then 상태 코드 429가 반환된다
    And "너무 많은 요청을 보냈습니다" 메시지가 반환된다

  Scenario: RBAC 권한 체크
    Given 관리자 전용 기능이 있다
    When 일반 사용자가 접근한다
    Then 상태 코드 403이 반환된다
    And "권한이 없습니다" 메시지가 반환된다
```

---

## 3. Definition of Done (완료 정의)

### 3.1 기능 완료 기준

- [ ] 모든 인수 테스트 시나리오 통과
- [ ] 단위 테스트 커버리지 75% 이상
- [ ] 통합 테스트 통과
- [ ] API 테스트 통과 (Postman/Newman)

### 3.2 문서화 완료 기준

- [ ] API 레퍼런스 작성 (Swagger/OpenAPI)
- [ ] 데이터베이스 스키마 문서화
- [ ] 배포 가이드 작성
- [ ] 개발자 가이드 작성

### 3.3 품질 완료 기준

- [ ] PHPStan Level 5 통과 (경고 0)
- [ ] 보안 감시 통과
- [ ] 코드 리뷰 완료
- [ ] 린터 규칙 준수

### 3.4 배포 완료 기준

- [ ] 스테이징 환경 배포
- [ ] 부하 테스트 통과 (1000 동시 사용자)
- [ ] 데이터베이스 마이그레이션 완료
- [ ] 모니터링 설정 완료

---

## 4. Verification Methods (검증 방법)

### 4.1 자동화 테스트

```bash
# 단위 테스트
phpunit --testsuite=Unit --coverage-html

# 기능 테스트
phpunit --testsuite=Feature

# 정적 분석
phpstan analyse --level=5

# 코드 스타일
./vendor/bin/pint --test

# 보안 감사
./vendor/bin/enlightn
```

### 4.2 API 테스트

```bash
# Postman/Newman
newman run collection.json

# curls
curl -X POST http://localhost:8000/api/v4/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"test@example.com","password":"password"}'
```

### 4.3 부하 테스트

```bash
# Apache Bench
ab -n 1000 -c 100 http://localhost:8000/api/v4/todo

# Laravel Telescope
php artisan telescope:install
```

### 4.4 수동 검증

| 검증 항목 | 방법 | 도구 |
|----------|------|------|
| API 동작 | Postman | Postman |
| 데이터 무결성 | DB 조회 | MySQL Workbench |
| 성능 모니터링 | 로그 분석 | Laravel Telescope |
| 보안 취약점 | 스캔 | Laravel Enlightn |

---

## 5. Traceability Matrix (추적 매트릭스)

| AC ID | Requirement ID | Test File | Status |
|-------|----------------|-----------|--------|
| AC-001 | G-SFR-001 | tests/Feature/Auth/LoginTest.php | Pending |
| AC-002 | G-SFR-002 | tests/Feature/Auth/RegisterTest.php | Pending |
| AC-003 | G-SFR-003 | tests/Feature/Auth/SSOTest.php | Pending |
| AC-004 | G-SFR-005, G-SFR-006 | tests/Feature/Todo/TodoCRUDTest.php | Pending |
| AC-005 | G-SFR-008 | tests/Feature/Todo/ApprovalLineTest.php | Pending |
| AC-006 | G-SFR-009, G-SFR-013 | tests/Feature/Todo/ApprovalActionTest.php | Pending |
| AC-007 | G-SFR-010 | tests/Feature/Todo/AdminApproveTest.php | Pending |
| AC-008 | G-SFR-011 | tests/Feature/Approval/ApprovalListTest.php | Pending |
| AC-009 | G-SFR-014, G-SFR-015 | tests/Feature/Approval/ExpenseTest.php | Pending |
| AC-010 | G-SFR-016 | tests/Feature/Board/BoardCRUDTest.php | Pending |
| AC-011 | G-SFR-021 | tests/Feature/AI/CacheTest.php | Pending |
| AC-012 | G-SFR-025 | tests/Feature/Notification/SendTest.php | Pending |
| AC-013 | G-SER-001, G-SER-002, G-SER-003 | tests/Feature/Security/SecurityTest.php | Pending |
