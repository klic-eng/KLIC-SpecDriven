# Phase 1: 인증/권한 시스템 - 인수 조건

---
spec_id: "edu-homepage-platform/phase-1-auth"
phase: "acceptance"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 인수 조건 테이블
acceptance:
  # 인증 관련
  - { id: AC-001, reqs: [G-SER-001], test: "PasswordUtilTest.java", status: pending }
  - { id: AC-002, reqs: [G-SER-002], test: "JwtTokenProviderTest.java", status: pending }
  - { id: AC-003, reqs: [G-SER-003], test: "SecurityConfigTest.java", status: pending }
  - { id: AC-004, reqs: [G-SFR-LO-002, G-SFR-LO-003, G-INR-001], test: "AuthServiceTest.java", status: pending }
  - { id: AC-005, reqs: [G-SFR-LO-004], test: "AccountLockTest.java", status: pending }
  - { id: AC-006, reqs: [G-SFR-LO-005], test: "LogoutTest.java", status: pending }
  - { id: AC-007, reqs: [G-SFR-LO-009], test: "TokenRefreshTest.java", status: pending }
  # 회원관리 관련
  - { id: AC-008, reqs: [G-SFR-MM-001], test: "MemberMapperTest.java", status: pending }
  - { id: AC-009, reqs: [G-SFR-MM-001, G-SFR-MM-002, G-SFR-MM-003, G-SFR-MM-004, G-INR-002], test: "MemberServiceTest.java", status: pending }
  - { id: AC-010, reqs: [G-SFR-MM-005], test: "MemberApprovalTest.java", status: pending }
  - { id: AC-011, reqs: [G-SFR-MM-006], test: "PasswordResetTest.java", status: pending }
  - { id: AC-012, reqs: [G-SFR-MM-007], test: "AccountUnlockTest.java", status: pending }
  # 권한관리 관련
  - { id: AC-013, reqs: [G-SFR-AU-001], test: "AuthorityMapperTest.java", status: pending }
  - { id: AC-014, reqs: [G-SFR-AU-001, G-SFR-AU-002, G-SFR-AU-003, G-INR-003], test: "AuthorityServiceTest.java", status: pending }
  - { id: AC-015, reqs: [G-SFR-AU-004], test: "AuthorityMappingTest.java", status: pending }
  # Frontend 관련
  - { id: AC-016, reqs: [G-SFR-LO-001, G-INR-004], test: "LoginPage.spec.ts", status: pending }
  - { id: AC-017, reqs: [G-SFR-LO-006], test: "FindIdPage.spec.ts", status: pending }
  - { id: AC-018, reqs: [G-SFR-LO-007], test: "FindPwPage.spec.ts", status: pending }
  - { id: AC-019, reqs: [G-SFR-LO-008], test: "PasswordChange.spec.ts", status: pending }
  - { id: AC-020, reqs: [G-INR-005], test: "MemberManagement.spec.ts", status: pending }
  - { id: AC-021, reqs: [], test: "AuthorityManagement.spec.ts", status: pending }
  # 통합 테스트
  - { id: AC-022, reqs: [G-COR-CONST-001], test: "AuthIntegrationTest.java", status: pending }
  - { id: AC-023, reqs: [], test: "e2e/auth.spec.ts", status: pending }

# 품질 게이트
quality_gates:
  code:
    test_coverage: 80
    lint_warnings: 0
    type_coverage: 100
    doc_coverage: 80
  performance:
    response_time_p95: 300ms
    memory_limit: 512MB
    startup_time: 10s
  security:
    input_validation: true
    sensitive_data_protection: true
    password_encryption: true
    jwt_secure_storage: true

# 완료 정의
definition_of_done:
  functional:
    - all_acceptance_tests_pass
    - unit_test_coverage_80
    - integration_tests_pass
    - e2e_tests_pass
  documentation:
    - api_swagger_docs
    - changelog_updated
  quality:
    - lint_zero_warnings
    - type_check_pass
    - security_review_done
    - code_review_done
---

## 1. Quality Gate Criteria (품질 게이트 기준)

### 1.1 코드 품질

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 테스트 커버리지 | >= 80% | `mvn jacoco:report` / `npm run coverage` |
| 린트 경고 | 0 | `mvn checkstyle:check` / `npm run lint` |
| TypeScript strict | 100% | `tsc --noEmit` |
| Javadoc 커버리지 | >= 80% | public 메서드 문서화 |

### 1.2 성능 기준

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 로그인 API 응답 시간 | < 300ms (p95) | JMeter 부하 테스트 |
| 토큰 검증 시간 | < 50ms | 벤치마크 |
| 회원 목록 조회 | < 200ms (p95) | JMeter 부하 테스트 |
| 메모리 사용량 | < 512MB | 프로파일링 |
| 동시 접속 | >= 1,000명 | JMeter 부하 테스트 |

### 1.3 보안 기준

| 기준 | 검증 방법 |
|------|-----------|
| 비밀번호 암호화 | Salt + SHA-256 해시 저장 확인 |
| JWT 토큰 보안 | HttpOnly, Secure Cookie 확인 |
| 입력 검증 | SQL Injection, XSS 테스트 |
| 권한 검증 | RBAC 테스트 케이스 |
| 로그 필터링 | 민감 정보 마스킹 확인 |

---

## 2. Acceptance Test Scenarios (인수 테스트 시나리오)

### AC-001: 비밀번호 암호화

**Requirement Reference**: G-SER-001

```gherkin
Feature: 비밀번호 암호화
  As a 시스템
  I want to 비밀번호를 안전하게 저장
  So that 비밀번호 유출 시 원문 노출 방지

  Scenario: 비밀번호 암호화 저장
    Given 평문 비밀번호 "Password123!"
    When 비밀번호를 암호화하면
    Then Salt가 생성되어야 한다
    And SHA-256 해시값이 생성되어야 한다
    And 동일 비밀번호라도 Salt가 다르면 해시값이 달라야 한다

  Scenario: 비밀번호 검증
    Given 저장된 Salt와 해시값
    When 입력된 비밀번호를 검증하면
    Then 올바른 비밀번호는 true 반환
    And 잘못된 비밀번호는 false 반환
```

---

### AC-002: JWT 토큰 발급 및 검증

**Requirement Reference**: G-SER-002

```gherkin
Feature: JWT 토큰 관리
  As a 시스템
  I want to JWT 토큰을 안전하게 발급/검증
  So that Stateless 인증 구현

  Scenario: Access Token 발급
    Given 인증된 사용자 ID "testuser"
    And 권한 목록 ["ROLE_USER"]
    When Access Token을 발급하면
    Then 토큰이 생성되어야 한다
    And 만료 시간이 15분이어야 한다
    And 토큰에서 사용자 ID를 추출할 수 있어야 한다

  Scenario: Refresh Token 발급
    Given 인증된 사용자 ID "testuser"
    When Refresh Token을 발급하면
    Then 토큰이 생성되어야 한다
    And 만료 시간이 7일이어야 한다
    And DB에 저장되어야 한다

  Scenario: 만료된 토큰 검증
    Given 만료된 JWT 토큰
    When 토큰을 검증하면
    Then ExpiredJwtException이 발생해야 한다
```

---

### AC-003: Spring Security 설정

**Requirement Reference**: G-SER-003

```gherkin
Feature: Spring Security 설정
  As a 시스템
  I want to 요청별 인증/권한 검증
  So that 보안 정책 적용

  Scenario: 인증 없이 로그인 API 접근
    Given 인증 토큰이 없는 상태
    When POST /api/v1/auth/login.do 요청하면
    Then 200 또는 401 응답 (로직에 따라)

  Scenario: 인증 없이 회원 목록 API 접근
    Given 인증 토큰이 없는 상태
    When GET /api/v1/mber/selectMberList.do 요청하면
    Then 401 Unauthorized 응답

  Scenario: ROLE_USER로 회원 목록 API 접근
    Given ROLE_USER 권한의 토큰
    When GET /api/v1/mber/selectMberList.do 요청하면
    Then 403 Forbidden 응답

  Scenario: ROLE_ADMIN으로 회원 목록 API 접근
    Given ROLE_ADMIN 권한의 토큰
    When GET /api/v1/mber/selectMberList.do 요청하면
    Then 200 OK 응답
```

---

### AC-004: 로그인 처리

**Requirement Reference**: G-SFR-LO-002, G-SFR-LO-003, G-INR-001

```gherkin
Feature: 로그인 처리
  As a 사용자
  I want to ID/비밀번호로 로그인
  So that 시스템에 접근

  Scenario: 정상 로그인
    Given 정상 상태의 회원 "testuser" 비밀번호 "Password123!"
    When POST /api/v1/auth/login.do {"mberId": "testuser", "password": "Password123!"}
    Then 200 OK 응답
    And accessToken이 반환되어야 한다
    And refreshToken이 반환되어야 한다
    And tokenType이 "Bearer"이어야 한다
    And expiresIn이 900이어야 한다

  Scenario: 잘못된 비밀번호
    Given 정상 상태의 회원 "testuser"
    When POST /api/v1/auth/login.do {"mberId": "testuser", "password": "WrongPW!"}
    Then 401 Unauthorized 응답
    And error가 "AUTH_FAILED"이어야 한다
    And loginFailCnt가 증가해야 한다

  Scenario: 존재하지 않는 사용자
    Given 존재하지 않는 회원 ID "nonexistent"
    When POST /api/v1/auth/login.do {"mberId": "nonexistent", "password": "any"}
    Then 401 Unauthorized 응답
    And error가 "AUTH_FAILED"이어야 한다

  Scenario: 승인대기 상태 사용자
    Given 승인대기 상태의 회원 "pending_user"
    When POST /api/v1/auth/login.do {"mberId": "pending_user", "password": "Password123!"}
    Then 401 Unauthorized 응답
    And error가 "ACCOUNT_PENDING"이어야 한다
```

---

### AC-005: 계정 잠금

**Requirement Reference**: G-SFR-LO-004

```gherkin
Feature: 계정 잠금
  As a 시스템
  I want to 로그인 실패 5회 시 계정 잠금
  So that 브루트포스 공격 방지

  Scenario: 로그인 실패 횟수 누적
    Given 정상 상태의 회원 "testuser" (실패 횟수 0)
    When 잘못된 비밀번호로 로그인 시도
    Then loginFailCnt가 1 증가

  Scenario: 5회 실패 시 계정 잠금
    Given 정상 상태의 회원 "testuser" (실패 횟수 4)
    When 잘못된 비밀번호로 로그인 시도
    Then loginFailCnt가 5가 됨
    And MBER_STTUS가 'L'(잠금)으로 변경
    And 423 Locked 응답
    And error가 "ACCOUNT_LOCKED"이어야 한다

  Scenario: 잠긴 계정으로 로그인 시도
    Given 잠금 상태의 회원 "locked_user"
    When 올바른 비밀번호로 로그인 시도
    Then 423 Locked 응답
    And error가 "ACCOUNT_LOCKED"이어야 한다

  Scenario: 로그인 성공 시 실패 횟수 초기화
    Given 정상 상태의 회원 "testuser" (실패 횟수 3)
    When 올바른 비밀번호로 로그인 성공
    Then loginFailCnt가 0으로 초기화
```

---

### AC-006: 로그아웃

**Requirement Reference**: G-SFR-LO-005

```gherkin
Feature: 로그아웃
  As a 사용자
  I want to 로그아웃
  So that 세션 종료

  Scenario: 정상 로그아웃
    Given 로그인된 상태의 Access Token
    When POST /api/v1/auth/logout.do
    Then 200 OK 응답
    And Refresh Token이 DB에서 삭제되어야 한다
    And 해당 Access Token으로 API 호출 시 401 응답
```

---

### AC-007: 토큰 갱신

**Requirement Reference**: G-SFR-LO-009

```gherkin
Feature: 토큰 갱신
  As a 시스템
  I want to Refresh Token으로 Access Token 갱신
  So that 사용자 재로그인 방지

  Scenario: 정상 토큰 갱신
    Given 유효한 Refresh Token
    When POST /api/v1/auth/refresh.do {"refreshToken": "..."}
    Then 200 OK 응답
    And 새로운 accessToken이 반환되어야 한다

  Scenario: 만료된 Refresh Token
    Given 만료된 Refresh Token
    When POST /api/v1/auth/refresh.do {"refreshToken": "..."}
    Then 401 Unauthorized 응답
    And error가 "REFRESH_TOKEN_EXPIRED"이어야 한다

  Scenario: 존재하지 않는 Refresh Token
    Given DB에 없는 Refresh Token
    When POST /api/v1/auth/refresh.do {"refreshToken": "..."}
    Then 401 Unauthorized 응답
    And error가 "INVALID_TOKEN"이어야 한다
```

---

### AC-008: 회원 Mapper

**Requirement Reference**: G-SFR-MM-001

```gherkin
Feature: 회원 데이터 접근
  As a 시스템
  I want to 회원 데이터 CRUD
  So that 회원 관리 가능

  Scenario: 회원 목록 조회
    Given DB에 회원 데이터 존재
    When selectMemberList 호출
    Then 회원 목록이 반환되어야 한다
    And 페이징이 적용되어야 한다

  Scenario: 회원 검색
    Given 검색 조건 (searchType: "mberNm", keyword: "홍")
    When selectMemberList 호출
    Then 이름에 "홍"이 포함된 회원만 반환

  Scenario: 회원 상세 조회
    Given 회원 ID "testuser"
    When selectMemberById 호출
    Then 해당 회원 정보가 반환되어야 한다
    And 권한 목록이 포함되어야 한다
```

---

### AC-009: 회원 CRUD

**Requirement Reference**: G-SFR-MM-001~004, G-INR-002

```gherkin
Feature: 회원 CRUD
  As a 관리자
  I want to 회원 등록/조회/수정/삭제
  So that 회원 관리

  Scenario: 회원 등록
    Given 관리자 권한으로 로그인
    When POST /api/v1/mber/insertMber.do
      | mberId | testuser |
      | password | Password123! |
      | mberNm | 테스트 |
      | mberEmail | test@example.com |
    Then 201 Created 응답
    And DB에 회원이 생성되어야 한다
    And MBER_STTUS가 'P'(승인대기)이어야 한다

  Scenario: 회원 ID 중복
    Given 이미 존재하는 회원 ID "existing"
    When POST /api/v1/mber/insertMber.do {"mberId": "existing", ...}
    Then 400 Bad Request 응답
    And error가 "DUPLICATE_ID"이어야 한다

  Scenario: 회원 수정
    Given 관리자 권한으로 로그인
    And 기존 회원 "testuser"
    When PUT /api/v1/mber/updateMber.do {"mberId": "testuser", "mberNm": "수정됨"}
    Then 200 OK 응답
    And MBER_NM이 "수정됨"으로 변경되어야 한다
    And LAST_UPDT_DT가 갱신되어야 한다
```

---

### AC-010: 회원 승인/반려

**Requirement Reference**: G-SFR-MM-005

```gherkin
Feature: 회원 승인/반려
  As a 관리자
  I want to 회원 승인/반려
  So that 가입 승인 관리

  Scenario: 회원 승인
    Given 승인대기 상태의 회원 "pending_user"
    When POST /api/v1/mber/approveMber.do {"mberId": "pending_user"}
    Then 200 OK 응답
    And MBER_STTUS가 'A'(정상)으로 변경
    And 승인 알림 이메일 발송 (선택)

  Scenario: 회원 반려
    Given 승인대기 상태의 회원 "pending_user"
    When POST /api/v1/mber/rejectMber.do {"mberId": "pending_user", "reason": "부적합"}
    Then 200 OK 응답
    And MBER_STTUS가 'W'(탈퇴)로 변경
    And 반려 사유가 기록되어야 한다

  Scenario: 이미 승인된 회원 승인 시도
    Given 정상 상태의 회원 "active_user"
    When POST /api/v1/mber/approveMber.do {"mberId": "active_user"}
    Then 400 Bad Request 응답
    And error가 "ALREADY_APPROVED"이어야 한다
```

---

### AC-011: 비밀번호 초기화

**Requirement Reference**: G-SFR-MM-006

```gherkin
Feature: 비밀번호 초기화
  As a 관리자
  I want to 회원 비밀번호 초기화
  So that 비밀번호 분실 시 지원

  Scenario: 비밀번호 초기화
    Given 정상 상태의 회원 "testuser"
    When POST /api/v1/mber/resetPassword.do {"mberId": "testuser"}
    Then 200 OK 응답
    And 8자리 임시 비밀번호가 생성되어야 한다
    And PASSWORD가 새 해시값으로 변경되어야 한다
    And 임시 비밀번호가 응답에 포함되어야 한다 (또는 이메일 발송)

  Scenario: 초기화된 비밀번호로 로그인
    Given 비밀번호가 초기화된 회원 "testuser"
    When 임시 비밀번호로 로그인
    Then 로그인 성공
    And 비밀번호 변경 강제 플래그가 설정되어야 한다
```

---

### AC-012: 계정 잠금 해제

**Requirement Reference**: G-SFR-MM-007

```gherkin
Feature: 계정 잠금 해제
  As a 관리자
  I want to 잠긴 계정 해제
  So that 회원 지원

  Scenario: 계정 잠금 해제
    Given 잠금 상태의 회원 "locked_user" (LOGIN_FAIL_CNT: 5)
    When POST /api/v1/mber/unlockAccount.do {"mberId": "locked_user"}
    Then 200 OK 응답
    And LOGIN_FAIL_CNT가 0으로 초기화
    And MBER_STTUS가 'A'(정상)으로 변경

  Scenario: 정상 계정 잠금 해제 시도
    Given 정상 상태의 회원 "active_user"
    When POST /api/v1/mber/unlockAccount.do {"mberId": "active_user"}
    Then 400 Bad Request 응답
    And error가 "NOT_LOCKED"이어야 한다
```

---

### AC-013: 권한 Mapper

**Requirement Reference**: G-SFR-AU-001

```gherkin
Feature: 권한 데이터 접근
  As a 시스템
  I want to 권한 데이터 CRUD
  So that 권한 관리 가능

  Scenario: 권한 목록 조회
    Given DB에 권한 데이터 존재
    When selectAuthorityList 호출
    Then 권한 목록이 반환되어야 한다
    And 각 권한의 회원 수가 포함되어야 한다

  Scenario: 권한별 회원 목록 조회
    Given 권한 코드 "ROLE_ADMIN"
    When selectMemberByAuthority 호출
    Then 해당 권한을 가진 회원 목록이 반환되어야 한다
```

---

### AC-014: 권한 CRUD

**Requirement Reference**: G-SFR-AU-001~003, G-INR-003

```gherkin
Feature: 권한 CRUD
  As a 총관리자
  I want to 권한 등록/조회/수정/삭제
  So that 권한 관리

  Scenario: 권한 등록
    Given 총관리자 권한으로 로그인
    When POST /api/v1/author/insertAuthor.do
      | authorCode | ROLE_EDITOR |
      | authorNm | 편집자 |
      | authorDc | 콘텐츠 편집 권한 |
    Then 201 Created 응답
    And DB에 권한이 생성되어야 한다

  Scenario: 권한 코드 중복
    Given 이미 존재하는 권한 코드 "ROLE_ADMIN"
    When POST /api/v1/author/insertAuthor.do {"authorCode": "ROLE_ADMIN", ...}
    Then 400 Bad Request 응답
    And error가 "DUPLICATE_CODE"이어야 한다

  Scenario: 권한 삭제 (매핑된 회원 있음)
    Given 회원이 매핑된 권한 "ROLE_ADMIN"
    When DELETE /api/v1/author/deleteAuthor.do?authorCode=ROLE_ADMIN
    Then 400 Bad Request 응답
    And error가 "HAS_MAPPED_MEMBERS"이어야 한다

  Scenario: 권한 삭제 (매핑된 회원 없음)
    Given 매핑된 회원이 없는 권한 "ROLE_EMPTY"
    When DELETE /api/v1/author/deleteAuthor.do?authorCode=ROLE_EMPTY
    Then 200 OK 응답
    And DB에서 권한이 삭제되어야 한다
```

---

### AC-015: 회원-권한 매핑

**Requirement Reference**: G-SFR-AU-004

```gherkin
Feature: 회원-권한 매핑
  As a 총관리자
  I want to 회원에게 권한 부여/회수
  So that 권한 할당

  Scenario: 권한 부여
    Given 회원 "testuser"와 권한 "ROLE_ADMIN"
    When POST /api/v1/author/grantAuthor.do {"mberId": "testuser", "authorCode": "ROLE_ADMIN"}
    Then 200 OK 응답
    And COMTN_MBER_AUTHOR에 매핑이 생성되어야 한다
    And GRANT_DT와 GRANT_USER_ID가 기록되어야 한다

  Scenario: 권한 회수
    Given 회원 "testuser"가 "ROLE_ADMIN" 권한 보유
    When POST /api/v1/author/revokeAuthor.do {"mberId": "testuser", "authorCode": "ROLE_ADMIN"}
    Then 200 OK 응답
    And COMTN_MBER_AUTHOR에서 매핑이 삭제되어야 한다

  Scenario: 자기 자신 권한 회수 시도
    Given 로그인한 관리자 "admin"
    When POST /api/v1/author/revokeAuthor.do {"mberId": "admin", "authorCode": "ROLE_SUPER_ADMIN"}
    Then 400 Bad Request 응답
    And error가 "CANNOT_REVOKE_SELF"이어야 한다

  Scenario: 중복 권한 부여 시도
    Given 회원 "testuser"가 이미 "ROLE_ADMIN" 권한 보유
    When POST /api/v1/author/grantAuthor.do {"mberId": "testuser", "authorCode": "ROLE_ADMIN"}
    Then 400 Bad Request 응답
    And error가 "ALREADY_GRANTED"이어야 한다
```

---

### AC-016: 로그인 페이지 UI

**Requirement Reference**: G-SFR-LO-001, G-INR-004

```gherkin
Feature: 로그인 페이지
  As a 사용자
  I want to 로그인 화면에서 인증
  So that 시스템 접근

  Scenario: 로그인 폼 표시
    Given 로그인 페이지에 접근
    Then 아이디 입력 필드가 표시되어야 한다
    And 비밀번호 입력 필드가 표시되어야 한다
    And 로그인 버튼이 표시되어야 한다
    And 아이디 찾기, 비밀번호 찾기 링크가 표시되어야 한다

  Scenario: 로그인 성공
    Given 로그인 폼에 올바른 정보 입력
    When 로그인 버튼 클릭
    Then 메인 페이지로 이동되어야 한다
    And 사용자 정보가 헤더에 표시되어야 한다

  Scenario: 로그인 실패
    Given 로그인 폼에 잘못된 비밀번호 입력
    When 로그인 버튼 클릭
    Then 오류 메시지가 표시되어야 한다
    And 비밀번호 필드가 초기화되어야 한다

  Scenario: 빈 입력 제출
    Given 아이디와 비밀번호가 비어있는 상태
    When 로그인 버튼 클릭
    Then 필수 입력 오류 메시지가 표시되어야 한다
```

---

### AC-020: 회원관리 UI

**Requirement Reference**: G-INR-005

```gherkin
Feature: 회원관리 UI
  As a 관리자
  I want to 회원 목록 조회 및 관리
  So that 회원 관리 업무 수행

  Scenario: 회원 목록 조회
    Given 관리자로 로그인한 상태
    When 회원관리 페이지 접근
    Then 회원 목록 테이블이 표시되어야 한다
    And 페이지네이션이 표시되어야 한다
    And 검색/필터 폼이 표시되어야 한다

  Scenario: 회원 검색
    Given 회원 목록 페이지
    When 검색어 "홍길동" 입력 후 검색
    Then 이름에 "홍길동"이 포함된 회원만 표시되어야 한다

  Scenario: 회원 상세 보기
    Given 회원 목록에서 특정 회원 선택
    When 상세 버튼 클릭
    Then 회원 상세 페이지로 이동되어야 한다
    And 회원 정보, 권한, 로그인 이력이 표시되어야 한다

  Scenario: 회원 승인
    Given 승인대기 상태의 회원 행
    When 승인 버튼 클릭
    Then 확인 다이얼로그가 표시되어야 한다
    And 확인 후 상태가 '정상'으로 변경되어야 한다
```

---

### AC-022: 백엔드 통합 테스트

**Requirement Reference**: G-COR-CONST-001

```gherkin
Feature: 인증 통합 테스트
  As a 시스템
  I want to 전체 인증 플로우 검증
  So that 시스템 정상 동작 확인

  Scenario: 전체 인증 플로우
    Given 테스트 회원 데이터
    When 로그인 → 토큰 발급 → API 호출 → 토큰 갱신 → 로그아웃
    Then 모든 단계가 정상 동작해야 한다

  Scenario: 권한 기반 접근 제어
    Given ROLE_USER 권한 회원
    When 관리자 전용 API 호출
    Then 403 Forbidden 응답

    Given ROLE_ADMIN 권한 회원
    When 관리자 전용 API 호출
    Then 200 OK 응답
```

---

### AC-023: E2E 테스트

**Requirement Reference**: -

```gherkin
Feature: E2E 테스트
  As a QA
  I want to 전체 사용자 시나리오 검증
  So that 실제 사용 환경 확인

  Scenario: 로그인 시나리오
    Given 브라우저에서 로그인 페이지 접근
    When 아이디, 비밀번호 입력 후 로그인
    Then 메인 페이지로 이동
    And 사용자 정보가 헤더에 표시

  Scenario: 회원 등록 시나리오
    Given 관리자로 로그인한 상태
    When 회원관리 → 새 회원 등록 → 정보 입력 → 저장
    Then 회원 목록에 새 회원이 표시
    And 상태가 '승인대기'로 표시

  Scenario: 권한 부여 시나리오
    Given 관리자로 로그인한 상태
    When 회원 상세 → 권한 탭 → 권한 부여
    Then 권한이 추가되어 표시
```

---

## 3. Definition of Done (완료 정의)

### 3.1 기능 완료 기준

- [ ] 모든 인수 테스트 시나리오 통과 (AC-001 ~ AC-023)
- [ ] 단위 테스트 커버리지 80% 이상
- [ ] 통합 테스트 통과
- [ ] E2E 테스트 주요 시나리오 통과

### 3.2 문서화 완료 기준

- [ ] Swagger API 문서 작성
- [ ] API 응답 코드 정의서
- [ ] 데이터베이스 스키마 문서
- [ ] CHANGELOG 업데이트

### 3.3 품질 완료 기준

- [ ] 린트 경고 0개 (Backend: Checkstyle, Frontend: ESLint)
- [ ] TypeScript strict 모드 통과
- [ ] 보안 검토 완료 (OWASP Top 10)
- [ ] 코드 리뷰 완료

### 3.4 배포 완료 기준

- [ ] 개발 환경 테스트 완료
- [ ] 스테이징 환경 테스트 완료
- [ ] 성능 기준 충족 (응답 시간 < 300ms p95)
- [ ] 롤백 계획 수립

---

## 4. Verification Methods (검증 방법)

### 4.1 자동화 테스트

```bash
# Backend 단위 테스트
mvn test

# Backend 통합 테스트
mvn verify -Pintegration

# Backend 커버리지 리포트
mvn jacoco:report

# Frontend 단위 테스트
npm test

# Frontend 커버리지 리포트
npm run coverage

# E2E 테스트 (Playwright)
npx playwright test
```

### 4.2 수동 검증

| 검증 항목 | 방법 | 담당 |
|----------|------|------|
| UI/UX 검증 | 브라우저 테스트 (Chrome, Safari, Edge) | QA |
| 성능 검증 | JMeter 부하 테스트 | Performance |
| 보안 검증 | OWASP ZAP 스캔 | Security |
| 접근성 검증 | Lighthouse, axe-core | Frontend |

---

## 5. Traceability Matrix (추적 매트릭스)

| AC ID | Requirement ID | Test File | Status |
|-------|----------------|-----------|--------|
| AC-001 | G-SER-001 | PasswordUtilTest.java | Pending |
| AC-002 | G-SER-002 | JwtTokenProviderTest.java | Pending |
| AC-003 | G-SER-003 | SecurityConfigTest.java | Pending |
| AC-004 | G-SFR-LO-002, G-SFR-LO-003, G-INR-001 | AuthServiceTest.java | Pending |
| AC-005 | G-SFR-LO-004 | AccountLockTest.java | Pending |
| AC-006 | G-SFR-LO-005 | LogoutTest.java | Pending |
| AC-007 | G-SFR-LO-009 | TokenRefreshTest.java | Pending |
| AC-008 | G-SFR-MM-001 | MemberMapperTest.java | Pending |
| AC-009 | G-SFR-MM-001~004, G-INR-002 | MemberServiceTest.java | Pending |
| AC-010 | G-SFR-MM-005 | MemberApprovalTest.java | Pending |
| AC-011 | G-SFR-MM-006 | PasswordResetTest.java | Pending |
| AC-012 | G-SFR-MM-007 | AccountUnlockTest.java | Pending |
| AC-013 | G-SFR-AU-001 | AuthorityMapperTest.java | Pending |
| AC-014 | G-SFR-AU-001~003, G-INR-003 | AuthorityServiceTest.java | Pending |
| AC-015 | G-SFR-AU-004 | AuthorityMappingTest.java | Pending |
| AC-016 | G-SFR-LO-001, G-INR-004 | LoginPage.spec.ts | Pending |
| AC-017 | G-SFR-LO-006 | FindIdPage.spec.ts | Pending |
| AC-018 | G-SFR-LO-007 | FindPwPage.spec.ts | Pending |
| AC-019 | G-SFR-LO-008 | PasswordChange.spec.ts | Pending |
| AC-020 | G-INR-005 | MemberManagement.spec.ts | Pending |
| AC-021 | - | AuthorityManagement.spec.ts | Pending |
| AC-022 | G-COR-CONST-001 | AuthIntegrationTest.java | Pending |
| AC-023 | - | e2e/auth.spec.ts | Pending |

---

## 6. TDD Acceptance Criteria (TDD 인수 조건)

### 6.1 TDD 사이클

본 스펙은 TDD(Test-Driven Development) 방법론을 따라 개발됩니다.

```
┌─────────────────────────────────────────────────────────┐
│                    1. RED                              │
│  실패하는 테스트 작성 (G-SFR-XXX → test_...)            │
└─────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                   2. GREEN                             │
│  테스트 통과하는 최소한의 코드 구현                     │
└─────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                   3. REFACTOR                          │
│  코드 리팩터링 (테스트 통과 유지)                           │
└─────────────────────────────────────────────────────────┘
```

### 6.2 TDD 테스트 작성 가이드

#### 테스트 파일 구조

```java
// src/test/java/com/godo/auth/AuthServiceTest.java
@Test
@DisplayName("G-SFR-LO-002: WHEN ID/PW 로그인 THE SYSTEM SHALL JWT 토큰 발급 (MUST)")
void testG_Sfr_Lo_002_WhenIdPwLogin_SystemShallIssueToken() {
    // Given: 정상 회원 "testuser" 비밀번호 "Password123!"
    MemberVO member = new MemberVO();
    member.setMberId("testuser");
    member.setPassword("$2a$10$..."); // 이미 암호화된 비밀번호

    when(memberMapper.selectMemberById("testuser")).thenReturn(member);
    when(passwordEncoder.matches(anyString(), anyString())).thenReturn(true);

    // When: 로그인 요청
    LoginRequest request = new LoginRequest();
    request.setMberId("testuser");
    request.setPassword("Password123!");
    TokenVO result = authService.authenticate(request);

    // Then: JWT 토큰 발급
    assertNotNull(result.getAccessToken());
    assertNotNull(result.getRefreshToken());
    assertEquals("Bearer", result.getTokenType());
    assertEquals(900, result.getExpiresIn());
}
```

#### TDD 체크리스트

**RED Phase (테스트 작성)**
- [ ] 요구사항 ID (G-SFR-XXX)를 테스트 파일명에 포함
- [ ] 인수 조건 (AC-XXX)를 테스트 설명에 명시
- [ ] GIVEN-WHEN-THEN 구조 사용
- [ ] 실패하는 것을 확인 (테스트 실행 → 실패)

**GREEN Phase (최소 구현)**
- [ ] 테스트를 통과하는 최소한 코드만 작성
- [ ] 과도한 구현 피하기
- [ ] 모든 테스트가 통과하는 것을 확인

**REFACTOR Phase (리팩터링)**
- [ ] 코드 중복 제거
- [ ] 의미 있는 이름 사용
- [ ] 함수/메서드 분리
- [ ] 테스트가 여전히 통과하는 것을 확인

### 6.3 TDD 품질 메트릭

| 항목 | 목표 | 현재 상태 |
|------|------|----------|
| 단위 테스트 커버리지 | 80%+ | 🔄 진행 중 |
| 통합 테스트 커버리지 | 60%+ | 🔄 진행 중 |
| TDD 사이클 준수 | 100% | 🔄 진행 중 |
| RED-GREEN-REFACTOR | 모든 테스트 | 🔄 진행 중 |

---

## 7. Non-Functional Acceptance (비기능 인수 조건)

### 7.1 성능 인수 조건

🟢 **[AC-PERF-001]** 전자정부 표준 성능 기준 충족
- [ ] 로그인 API 응답 시간: < 300ms (p95)
- [ ] 토큰 검증 시간: < 50ms
- [ ] 회원 목록 조회: < 200ms (p95)
- [ ] 페이지 로드 시간: < 2초
- [ ] 메모리 사용량: < 512MB
- [ ] 동시 접속: >= 1,000명

**검증 방법**:
```bash
# JMeter 부하 테스트
jmeter -n -t auth_load_test.jmx -l result.jtl -e -o report/

# JVM 프로파일링
jvisualvm 또는 jconsole
```

### 7.2 보안 인수 조건

🟢 **[AC-SEC-001]** 전자정부 보안 기준 충족
- [ ] 비밀번호 암호화: Salt + SHA-256 (BCrypt 권장)
- [ ] JWT 토큰 보안: HttpOnly, Secure Cookie
- [ ] 입력 검증: 모든 사용자 입력 (@Valid 어노테이션)
- [ ] SQL Injection 방지: MyBatis #{} 바인딩
- [ ] XSS 방지: EscapeHtml 필터
- [ ] CSRF 토큰 검증: 상태 변경 요청
- [ ] 로그인 실패 제한: 5회 잠금
- [ ] 감사 로그: 2년 보관
- [ ] 로그 필터링: 민감 정보 마스킹

**검증 방법**:
```bash
# OWASP Dependency Check
mvn org.owasp:dependency-check-maven:check

# 보안 스캔 (OWASP ZAP)
zap-cli quick-scan --self-contained http://localhost:8080
```

### 7.3 접근성 인수 조건

🔵 **[AC-A11Y-001]** WCAG 2.1 AA 준수
- [ ] 색상 대비율: 4.5:1 이상
- [ ] 키보드 네비게이션: 모든 기능
- [ ] 스크린 리더: ARIA 라벨
- [ ] 포커스 표시: 명확한 시각적 표시
- [ ] 폼 라벨: 모든 입력 필드

**검증 방법**:
```bash
# Lighthouse CI
npx lhci autorun --collect.url=http://localhost:3000

# axe-core 접근성 테스트
npm run test:a11y
```

### 7.4 호환성 인수 조건

🔵 **[AC-COMPAT-001]** 브라우저 호환성
- [ ] Chrome 최신 2버전
- [ ] Firefox 최신 2버전
- [ ] Safari 최신 2버전
- [ ] Edge 최신 2버전

🔵 **[AC-COMPAT-002]** 전자정부 프레임워크 호환성
- [ ] eGovFrame 5.0 (Spring Boot 3.x)
- [ ] Java 17 LTS
- [ ] MyBatis 3.x
- [ ] HikariCP 5.x

---

## 8. Edge Cases & Error Scenarios (엣지 케이스 및 에러 시나리오)

### 8.1 엣지 케이스

| 시나리오 | 테스트 방법 | 기대 결과 |
|----------|-------------|-----------|
| 빈 입력 | 아이디/비밀번호 빈 문자열 전달 | 적절한 에러 메시지 (REQUIRED_FIELD) |
| 최대 입력 | 아이디 50자, 비밀번호 100자 입력 | 정상 처리 또는 길이 제한 (TOO_LONG) |
| 특수 문자 | SQL Injection 시도 (`' OR '1'='1`) | 거부 및 로그 기록 (INVALID_INPUT) |
| XSS 시도 | `<script>alert('XSS')</script>` 입력 | Escape 처리 후 저장 |
| 동시 로그인 | 동일 아이디로 100개 동시 요청 | 큐잉 처리 또는 요청 제한 |
| 토큰 만료 직전 | 만료 1초 전 API 호출 | 토큰 갱신 프롬프트 또는 401 |
| 권한 없는 사용자 | ROLE_USER가 관리자 API 호출 | 403 Forbidden |
| 중복 승인 요청 | 이미 승인된 회원 승인 시도 | 400 Bad Request (ALREADY_APPROVED) |
| 자기 권한 회수 | 본인의 ROLE_SUPER_ADMIN 회수 시도 | 400 Bad Request (CANNOT_REVOKE_SELF) |

### 8.2 에러 시나리오

| 에러 타입 | HTTP 상태 | 에러 코드 | 에러 메시지 |
|-----------|-----------|-----------|-------------|
| 필수 입력 누락 | 400 | REQUIRED_FIELD | 필수 입력값이 누락되었습니다 |
| 잘못된 입력 | 400 | INVALID_INPUT | 입력값이 올바르지 않습니다 |
| ID 중복 | 400 | DUPLICATE_ID | 이미 존재하는 아이디입니다 |
| 인증 실패 | 401 | AUTH_FAILED | 아이디 또는 비밀번호가 올바르지 않습니다 |
| 계정 승인대기 | 401 | ACCOUNT_PENDING | 계정이 승인대기 상태입니다 |
| 토큰 만료 | 401 | TOKEN_EXPIRED | 토큰이 만료되었습니다 |
| Refresh Token 만료 | 401 | REFRESH_TOKEN_EXPIRED | 리프레시 토큰이 만료되었습니다 |
| 잘못된 토큰 | 401 | INVALID_TOKEN | 유효하지 않은 토큰입니다 |
| 권한 없음 | 403 | FORBIDDEN | 접근 권한이 없습니다 |
| 계정 잠금 | 423 | ACCOUNT_LOCKED | 계정이 잠금 상태입니다 |
| 리소스 없음 | 404 | NOT_FOUND | 리소스를 찾을 수 없습니다 |
| 지원하지 않는 메서드 | 405 | METHOD_NOT_ALLOWED | 지원하지 않는 요청 방식입니다 |
| 서버 에러 | 500 | INTERNAL_ERROR | 서버 에러가 발생했습니다 |

### 8.3 에러 응답 형식

```json
{
  "error": "ERROR_CODE",
  "message": "사용자에게 표시할 메시지",
  "details": {
    "field": "mberId",
    "rejectedValue": "existing_id"
  },
  "timestamp": "2026-01-27T10:00:00Z",
  "path": "/api/v1/mber/insertMber.do"
}
```

---

## 9. Regression Testing (회귀 테스트)

### 9.1 회귀 테스트 목록

기존 기능이 새로운 변경으로 인해 망가지지 않았는지 확인:

| 기능 | 테스트 케이스 | 우선순위 |
|------|-------------|----------|
| 로그인 | 정상 ID/PW → JWT 토큰 발급 | High |
| 로그아웃 | 로그아웃 → Refresh Token 삭제 | High |
| 토큰 갱신 | Refresh Token → 새 Access Token | High |
| 회원 등록 | 관리자 → 회원 생성 → 승인대기 상태 | High |
| 회원 승인 | 승인대기 → 정상 상태 변경 | High |
| 권한 부여 | 회원에 권한 추가 → 매핑 생성 | Medium |
| 권한 회수 | 회원 권한 삭제 → 매핑 삭제 | Medium |
| 계정 잠금 | 로그인 5회 실패 → 잠금 상태 | Medium |
| 계정 잠금 해제 | 관리자 → 잠금 해제 → 정상 상태 | Low |

### 9.2 스모크 테스트

```gherkin
Feature: Smoke Tests
  Scenario: 기본 인증 기능 확인
    Given 시스템이 정상적으로 시작되면
    When POST /api/v1/auth/login.do 호출하면
    Then 정상적인 응답을 받는다

  Scenario: 기본 회원 기능 확인
    Given 관리자로 로그인하고
    When GET /api/v1/mber/selectMberList.do 호출하면
    Then 회원 목록을 받는다

  Scenario: 기본 권한 기능 확인
    Given 관리자로 로그인하고
    When GET /api/v1/author/selectAuthorList.do 호출하면
    Then 권한 목록을 받는다
```

### 9.3 회귀 테스트 실행

```bash
# 스모크 테스트 (빠른 기본 기능 확인)
mvn test -Dtest=*SmokeTest*

# 전체 회귀 테스트
mvn test -Dtest=*RegressionTest*

# 회귀 테스트 커버리지
mvn jacoco:report -Dtest=*RegressionTest*
```

---

## 10. User Acceptance Testing (사용자 인수 테스트)

### 10.1 UAT 시나리오

실제 사용자 환경에서의 테스트 시나리오:

1. **시나리오 A: 일반 사용자 로그인**
   - **Given**: 브라우저에서 로그인 페이지 접근
   - **When**: 아이디와 비밀번호를 입력하고 로그인 버튼 클릭
   - **Then**: 메인 페이지로 이동하고 사용자 이름이 헤더에 표시

2. **시나리오 B: 관리자 회원 등록**
   - **Given**: 관리자로 로그인한 상태
   - **When**: 회원관리 페이지 → 새 회원 등록 → 정보 입력 → 저장
   - **Then**: 회원 목록에 새 회원이 표시되고 상태가 '승인대기'로 표시

3. **시나리오 C: 관리자 회원 승인**
   - **Given**: 승인대기 상태의 회원 존재
   - **When**: 회원 목록에서 승인 버튼 클릭 → 확인
   - **Then**: 회원 상태가 '정상'으로 변경

4. **시나리오 D: 권한 부여**
   - **Given**: 관리자로 로그인하고 회원 상세 페이지 접근
   - **When**: 권한 탭 → 권한 선택 → 부여 버튼 클릭
   - **Then**: 권한이 추가되어 목록에 표시

5. **시나리오 E: 비밀번호 찾기**
   - **Given**: 로그인 페이지에서 비밀번호 찾기 링크 클릭
   - **When**: 아이디와 이메일 입력 → 요청
   - **Then**: 임시 비밀번호가 이메일로 발송

6. **시나리오 F: 계정 잠금 해제**
   - **Given**: 5회 실패로 잠긴 계정 존재
   - **When**: 관리자가 계정 잠금 해제 버튼 클릭
   - **Then**: 계정 상태가 정상으로 변경되고 로그인 가능

### 10.2 UAT 체크리스트

사용자 관점에서의 확인 항목:

| 항목 | 확인 내용 | 통과 |
|------|-----------|------|
| UI/UX | 사용하기 쉬운가? | ☐ |
| 기능 | 요구사항대로 동작하는가? | ☐ |
| 성능 | 충분히 빠른가? | ☐ |
| 안정성 | 에러 없이 동작하는가? | ☐ |
| 보안 | 비밀번호가 안전하게 처리되는가? | ☐ |
| 접근성 | 키보드로 모든 기능 사용 가능한가? | ☐ |
| 모바일 | 모바일 브라우저에서 정상 동작하는가? | ☐ |

### 10.3 UAT 실행 계획

| 단계 | 기간 | 참여자 | 환경 |
|------|------|--------|------|
| Alpha 테스트 | 1주 | 내부 QA | 개발 환경 |
| Beta 테스트 | 1주 | 실제 사용자 5명 | 스테이징 환경 |
| UAT 본 테스트 | 3일 | 교직원 대표 | 스테이징 환경 |

---

## 11. Sign-off Criteria (승인 기준)

### 11.1 승인자 및 역할

| 역할 | 이름 | 승인 조건 | 상태 |
|------|------|-----------|------|
| Product Owner | TBD | 모든 P0 AC 통과 | ⏸️ |
| Tech Lead | TBD | 모든 품질 게이트 통과 | ⏸️ |
| Security Reviewer | TBD | 보안 AC 통과 | ⏸️ |
| QA Lead | TBD | 모든 테스트 통과 | ⏸️ |
| 교사 대표 | TBD | UAT 통과 | ⏸️ |

### 11.2 승인 프로세스

1. **개발 완료**: 개발자가 "완료" 상태로 변경
2. **자체 검토**: 개발자가 체크리스트 확인
3. **PR 생성**: Pull Request 생성 및 리뷰 요청
4. **코드 리뷰**: Tech Lead가 코드 리뷰
5. **QA 테스트**: QA가 인수 테스트 수행
6. **보안 검토**: Security Reviewer가 보안 검토
7. **UAT 수행**: 실제 사용자가 UAT 수행
8. **최종 승인**: Product Owner가 최종 승인

### 11.3 승인 체크리스트

**기능 완료**
- [ ] 모든 AC-001 ~ AC-023 시나리오 통과
- [ ] 단위 테스트 커버리지 >= 80%
- [ ] 통합 테스트 통과
- [ ] E2E 테스트 주요 시나리오 통과

**품질 완료**
- [ ] 린트 경고 0개
- [ ] TypeScript strict 모드 통과
- [ ] 보안 검토 통과 (OWASP Top 10)
- [ ] 성능 기준 충족 (로그인 < 300ms)

**문서화 완료**
- [ ] Swagger API 문서 작성
- [ ] 데이터베이스 스키마 문서
- [ ] API 응답 코드 정의서
- [ ] CHANGELOG 업데이트

**배포 준비**
- [ ] 개발 환경 테스트 완료
- [ ] 스테이징 환경 테스트 완료
- [ ] 롤백 계획 수립
- [ ] 배포 가이드 작성

---

## 12. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-27 | 초안 작성 | GIDO System |
| 1.1.0 | 2026-01-27 | TDD 섹션 추가 | GIDO System |
| 1.2.0 | 2026-01-27 | 비기능 인수 조건 추가 | GIDO System |
| 1.3.0 | 2026-01-27 | 엣지 케이스 및 에러 시나리오 추가 | GIDO System |
| 1.4.0 | 2026-01-27 | 회귀 테스트 및 UAT 추가 | GIDO System |
| 1.5.0 | 2026-01-27 | 승인 기준 추가 | GIDO System |

---

## 13. 검토 및 승인

| 항목 | 검토자 | 날짜 | 상태 |
|------|--------|------|------|
| 인수 조건 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 테스트 전략 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 보안 검토 | [이름] | [날짜] | ⏸️ 예정 |
| UAT 검토 | [이름] | [날짜] | ⏸️ 예정 |
| 최종 승인 | [이름] | [날짜] | ⏸️ 예정 |
