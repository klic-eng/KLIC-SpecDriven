# Phase 4: 관리/운영 시스템 - 인수 조건

---
spec_id: "edu-homepage-platform/phase-4-admin"
phase: "acceptance"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 인수 조건 테이블
acceptance:
  # 시스템 관리
  - { id: AC-401, reqs: [G-SFR-SM-001], test: "SystemServiceTest.java", status: pending }
  - { id: AC-402, reqs: [G-SFR-SM-002, G-SFR-SM-003], test: "SystemServiceTest.java", status: pending }
  - { id: AC-403, reqs: [G-SFR-SM-010, G-SFR-SM-011, G-SFR-SM-012], test: "SystemServiceTest.java", status: pending }
  - { id: AC-404, reqs: [G-SFR-SM-020, G-SFR-SM-021], test: "SystemServiceTest.java", status: pending }
  - { id: AC-405, reqs: [G-SFR-SM-030, G-SFR-SM-031, G-SFR-SM-032], test: "DomainServiceTest.java", status: pending }
  - { id: AC-406, reqs: [G-SFR-SM-040], test: "TemplateServiceTest.java", status: pending }
  # 백업/복원 관리
  - { id: AC-410, reqs: [G-SFR-BU-001, G-SFR-BU-002], test: "BackupServiceTest.java", status: pending }
  - { id: AC-411, reqs: [G-SFR-BU-010, G-SFR-BU-011, G-SFR-BU-012], test: "BackupServiceTest.java", status: pending }
  - { id: AC-412, reqs: [G-SFR-BU-020, G-SFR-BU-021, G-SFR-BU-022], test: "RestoreServiceTest.java", status: pending }
  - { id: AC-413, reqs: [G-SFR-BU-030, G-SFR-BU-031, G-SFR-BU-032, G-SFR-BU-033], test: "ScheduleServiceTest.java", status: pending }
  - { id: AC-414, reqs: [G-SFR-BU-040, G-SFR-BU-041], test: "ScheduleTableServiceTest.java", status: pending }
  # 관리자 메인
  - { id: AC-420, reqs: [G-SFR-AM-001, G-SFR-AM-002, G-SFR-AM-003, G-SFR-AM-004], test: "AdminLoginTest.java", status: pending }
  - { id: AC-421, reqs: [G-SFR-AM-010], test: "AdminManagementTest.java", status: pending }
  - { id: AC-422, reqs: [G-SFR-AM-020, G-SFR-AM-021, G-SFR-AM-022, G-SFR-AM-023, G-SFR-AM-024, G-SFR-AM-025], test: "AdminNoticeServiceTest.java", status: pending }
  # 대시보드
  - { id: AC-430, reqs: [G-SFR-AD-001, G-SFR-AD-002, G-SFR-AD-003, G-SFR-AD-004], test: "DashboardServiceTest.java", status: pending }
  # 인터페이스
  - { id: AC-440, reqs: [G-INR-001, G-INR-006], test: "SystemManagement.spec.ts", status: pending }
  - { id: AC-441, reqs: [G-INR-002], test: "BackupManagement.spec.ts", status: pending }
  - { id: AC-442, reqs: [G-INR-003, G-INR-004], test: "AdminMain.spec.ts", status: pending }
  - { id: AC-443, reqs: [G-INR-005], test: "Dashboard.spec.ts", status: pending }
  # 통합 테스트
  - { id: AC-450, reqs: [G-COR-CONST-001], test: "AdminIntegrationTest.java", status: pending }
  - { id: AC-451, reqs: [], test: "e2e/admin.spec.ts", status: pending }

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
    admin_authorization: true
    backup_encryption: true

# 완료 정의
definition_of_done:
  functional:
    - all_acceptance_tests_pass
    - unit_test_coverage_80
    - integration_tests_pass
    - e2e_tests_pass
    - backup_restore_verified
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
| 시스템 조회 API 응답 시간 | < 200ms (p95) | JMeter 부하 테스트 |
| 백업 실행 (1GB) | < 5분 | 실제 백업 테스트 |
| 복원 실행 (1GB) | < 10분 | 실제 복원 테스트 |
| 대시보드 로딩 | < 1s | 브라우저 테스트 |

### 1.3 보안 기준

| 기준 | 검증 방법 |
|------|-----------|
| 관리자 권한 검증 | RBAC 테스트 케이스 |
| 백업 파일 암호화 | AES-256 확인 |
| 복원 권한 검증 | 관리자만 복원 가능 |
| 시스템별 데이터 격리 | Cross-system 접근 테스트 |

---

## 2. Acceptance Test Scenarios (인수 테스트 시나리오)

### AC-401: 시스템 목록 조회

**Requirement Reference**: G-SFR-SM-001

```gherkin
Feature: 시스템 목록 조회
  As a 관리자
  I want to 시스템 목록을 조회
  So that 멀티 사이트 현황 파악

  Scenario: 시스템 목록 조회
    Given 관리자로 로그인한 상태
    When GET /api/v1/system/selectSystemList.do 요청하면
    Then 200 OK 응답
    And 시스템 목록이 반환되어야 한다
    And 각 시스템의 도메인 수가 포함되어야 한다

  Scenario: 시스템명 검색
    Given 검색 조건 (searchType: "sysNm", keyword: "테스트")
    When GET /api/v1/system/selectSystemList.do?searchType=sysNm&keyword=테스트
    Then 시스템명에 "테스트"가 포함된 시스템만 반환

  Scenario: 사용여부 필터
    Given 검색 조건 (searchType: "useAt", keyword: "Y")
    When GET /api/v1/system/selectSystemList.do?searchType=useAt&keyword=Y
    Then 사용중인 시스템만 반환
```

---

### AC-402: 시스템 상세 조회

**Requirement Reference**: G-SFR-SM-002, G-SFR-SM-003

```gherkin
Feature: 시스템 상세 조회
  As a 관리자
  I want to 시스템 상세 정보를 조회
  So that 시스템 구성 파악

  Scenario: 시스템 상세 조회
    Given 관리자로 로그인한 상태
    And 시스템 ID "TEST01"이 존재
    When GET /api/v1/system/selectSystemDetail.do?sysId=TEST01
    Then 200 OK 응답
    And 시스템 기본 정보가 반환되어야 한다
    And 도메인 목록이 포함되어야 한다

  Scenario: 존재하지 않는 시스템
    Given 존재하지 않는 시스템 ID "INVALID"
    When GET /api/v1/system/selectSystemDetail.do?sysId=INVALID
    Then 404 Not Found 응답
    And error가 "SYSTEM_NOT_FOUND"이어야 한다

  Scenario: 현재 시스템 정보 조회
    Given 도메인 "test.example.com"으로 접근
    When GET /api/v1/system/selectSystemInfo.do
    Then 해당 도메인의 시스템 정보가 반환되어야 한다
```

---

### AC-403: 시스템 등록

**Requirement Reference**: G-SFR-SM-010, G-SFR-SM-011, G-SFR-SM-012

```gherkin
Feature: 시스템 등록
  As a 총관리자
  I want to 새 시스템을 등록
  So that 멀티 사이트 추가

  Scenario: 시스템 등록 성공
    Given 총관리자로 로그인한 상태
    When POST /api/v1/system/insertSystem.do
      | sysId | TEST01 |
      | sysNm | 테스트 시스템 |
      | tmplatId | DEFAULT |
      | useAt | Y |
    Then 201 Created 응답
    And DB에 시스템이 생성되어야 한다
    And 초기 메뉴가 생성되어야 한다
    And 초기 권한이 생성되어야 한다

  Scenario: 시스템 ID 중복
    Given 이미 존재하는 시스템 ID "TEST01"
    When POST /api/v1/system/insertSystem.do {"sysId": "TEST01", ...}
    Then 400 Bad Request 응답
    And error가 "DUPLICATE_SYSTEM_ID"이어야 한다

  Scenario: 필수 값 누락
    Given sysNm이 누락된 요청
    When POST /api/v1/system/insertSystem.do
    Then 400 Bad Request 응답
    And validation error가 반환되어야 한다
```

---

### AC-404: 시스템 수정/삭제

**Requirement Reference**: G-SFR-SM-020, G-SFR-SM-021

```gherkin
Feature: 시스템 수정/삭제
  As a 총관리자
  I want to 시스템 정보를 수정/삭제
  So that 시스템 관리

  Scenario: 시스템 수정
    Given 총관리자로 로그인한 상태
    And 기존 시스템 "TEST01"
    When PUT /api/v1/system/updateSystem.do
      | sysId | TEST01 |
      | sysNm | 수정된 시스템명 |
    Then 200 OK 응답
    And SYS_NM이 변경되어야 한다

  Scenario: 시스템 ID 수정 시도
    Given 시스템 수정 요청에 sysId 변경 포함
    When PUT /api/v1/system/updateSystem.do
    Then sysId는 무시되고 다른 필드만 수정

  Scenario: 데이터가 있는 시스템 삭제 시도
    Given 회원 데이터가 존재하는 시스템 "USED"
    When DELETE /api/v1/system/deleteSystem.do?sysId=USED
    Then 400 Bad Request 응답
    And error가 "HAS_DATA"이어야 한다

  Scenario: 시스템 삭제 성공
    Given 데이터가 없는 시스템 "EMPTY"
    When DELETE /api/v1/system/deleteSystem.do?sysId=EMPTY
    Then 200 OK 응답
    And DB에서 시스템이 삭제되어야 한다
    And 연관된 도메인도 삭제되어야 한다
```

---

### AC-405: 도메인 관리

**Requirement Reference**: G-SFR-SM-030, G-SFR-SM-031, G-SFR-SM-032

```gherkin
Feature: 도메인 관리
  As a 관리자
  I want to 시스템에 도메인을 추가/관리
  So that 멀티 도메인 지원

  Scenario: 도메인 등록
    Given 시스템 "TEST01"이 존재
    When POST /api/v1/domain/insertDomain.do
      | sysId | TEST01 |
      | domainNm | 테스트 도메인 |
      | domainUrl | test.example.com |
      | isMain | Y |
    Then 201 Created 응답
    And 도메인이 시스템에 추가되어야 한다

  Scenario: 대표 도메인 중복
    Given isMain="Y"인 도메인이 존재
    When POST /api/v1/domain/insertDomain.do {"sysId": "TEST01", "isMain": "Y", ...}
    Then 400 Bad Request 응답
    And error가 "DUPLICATE_MAIN_DOMAIN"이어야 한다

  Scenario: 도메인 수정
    Given 기존 도메인 ID 1
    When PUT /api/v1/domain/updateDomain.do
      | domainId | 1 |
      | domainNm | 수정된 도메인명 |
    Then 200 OK 응답

  Scenario: 도메인 삭제
    Given 도메인 ID 1
    When DELETE /api/v1/domain/deleteDomain.do?domainId=1
    Then 200 OK 응답
    And 도메인이 삭제되어야 한다
```

---

### AC-410: 백업 목록 조회

**Requirement Reference**: G-SFR-BU-001, G-SFR-BU-002

```gherkin
Feature: 백업 목록 조회
  As a 관리자
  I want to 백업 파일 목록을 조회
  So that 백업 현황 파악

  Scenario: 백업 목록 조회
    Given 관리자로 로그인한 상태
    And 백업 파일이 존재
    When GET /api/v1/backup/selectBackupList.do
    Then 200 OK 응답
    And 백업 목록이 반환되어야 한다
    And 각 백업의 파일 크기, 백업일시가 포함되어야 한다

  Scenario: 백업 상세 조회
    Given 백업 ID 1이 존재
    When GET /api/v1/backup/selectBackup.do?backupId=1
    Then 200 OK 응답
    And 백업 상세 정보가 반환되어야 한다
    And 포함된 테이블 목록이 표시되어야 한다

  Scenario: 백업명 검색
    Given 검색 조건 (keyword: "일일")
    When GET /api/v1/backup/selectBackupList.do?keyword=일일
    Then 백업명에 "일일"이 포함된 백업만 반환
```

---

### AC-411: 백업 실행

**Requirement Reference**: G-SFR-BU-010, G-SFR-BU-011, G-SFR-BU-012

```gherkin
Feature: 백업 실행
  As a 관리자
  I want to 데이터베이스 백업을 실행
  So that 데이터 보호

  Scenario: 전체 백업 실행
    Given 관리자로 로그인한 상태
    When POST /api/v1/backup/totalBackup.do
      | backupNm | 전체 백업 |
    Then 200 OK 응답
    And backupId가 생성되어야 한다
    And 백업 파일이 저장되어야 한다
    And 체크섬이 계산되어야 한다

  Scenario: 테이블별 백업 실행
    Given 관리자로 로그인한 상태
    When POST /api/v1/backup/tableBackup.do
      | backupNm | 특정 테이블 백업 |
      | tableNames | COMTN_MBER, COMTN_AUTHOR |
    Then 200 OK 응답
    And 선택된 테이블만 백업되어야 한다

  Scenario: 백업 파일 다운로드
    Given 백업 ID 1이 존재
    When GET /api/v1/backup/downloadBackup.do?backupId=1
    Then 200 OK 응답
    And Content-Type이 application/octet-stream이어야 한다
    And 파일이 다운로드되어야 한다

  Scenario: 백업 중 실패
    Given 데이터베이스 연결 실패 상황
    When POST /api/v1/backup/totalBackup.do
    Then 500 Internal Server Error 응답
    And error 메시지가 반환되어야 한다
```

---

### AC-412: 복원 실행

**Requirement Reference**: G-SFR-BU-020, G-SFR-BU-021, G-SFR-BU-022

```gherkin
Feature: 복원 실행
  As a 관리자
  I want to 백업 파일에서 데이터를 복원
  So that 데이터 복구

  Scenario: 전체 복원 실행
    Given 관리자로 로그인한 상태
    And 유효한 백업 파일
    When POST /api/v1/backup/totalRestore.do
      | backupId | 1 |
      | backupFile | @backup.sql |
    Then 200 OK 응답
    And 복원이 완료되어야 한다
    And 복원 이력이 기록되어야 한다

  Scenario: 테이블별 복원 실행
    Given 관리자로 로그인한 상태
    And 테이블 백업 파일
    When POST /api/v1/backup/tableRestore.do
      | backupId | 2 |
      | tableNames | COMTN_MBER |
    Then 200 OK 응답
    And 선택된 테이블만 복원되어야 한다
    And 기존 데이터는 백업 테이블로 이동

  Scenario: 체크섬 불일치 파일
    Given 손상된 백업 파일
    When POST /api/v1/backup/totalRestore.do
    Then 400 Bad Request 응답
    And error가 "CHECKSUM_MISMATCH"이어야 한다

  Scenario: 복원 권한 없음
    Given 일반 관리자 (총관리자 아님)
    When POST /api/v1/backup/totalRestore.do
    Then 403 Forbidden 응답
```

---

### AC-413: 백업 스케줄 관리

**Requirement Reference**: G-SFR-BU-030, G-SFR-BU-031, G-SFR-BU-032, G-SFR-BU-033

```gherkin
Feature: 백업 스케줄 관리
  As a 관리자
  I want to 정기 백업 스케줄을 설정
  So that 자동 백업

  Scenario: 스케줄 등록
    Given 관리자로 로그인한 상태
    When POST /api/v1/schedule/insertSchedule.do
      | scheduleNm | 매일 자동 백업 |
      | cronExpr | 0 0 2 * * * |
      | backupTy | total |
    Then 201 Created 응답
    And 스케줄이 등록되어야 한다

  Scenario: 스케줄명 중복
    Given 이미 존재하는 스케줄명 "매일 백업"
    When POST /api/v1/schedule/insertSchedule.do {"scheduleNm": "매일 백업", ...}
    Then 400 Bad Request 응답
    And error가 "DUPLICATE_SCHEDULE_NAME"이어야 한다

  Scenario: 스케줄 수정
    Given 기존 스케줄 ID 1
    When PUT /api/v1/schedule/updateSchedule.do
      | scheduleId | 1 |
      | cronExpr | 0 0 3 * * * |
    Then 200 OK 응답

  Scenario: 스케줄 삭제
    Given 스케줄 ID 1
    When DELETE /api/v1/schedule/deleteSchedule.do?scheduleId=1
    Then 200 OK 응답
    And 스케줄이 삭제되어야 한다

  Scenario: 스케줄 목록 조회
    Given 등록된 스케줄이 존재
    When GET /api/v1/schedule/selectScheduleList.do
    Then 200 OK 응답
    And 활성화된 스케줄 목록이 반환되어야 한다
```

---

### AC-414: 스케줄 테이블 관리

**Requirement Reference**: G-SFR-BU-040, G-SFR-BU-041

```gherkin
Feature: 스케줄 테이블 관리
  As a 관리자
  I want to 백업 대상 테이블을 관리
  So that 선택적 백업

  Scenario: 스케줄 테이블 목록 조회
    Given 스케줄 ID 1이 존재
    When GET /api/v1/schedule/selectScheduleTables.do?scheduleId=1
    Then 200 OK 응답
    And 백업 대상 테이블 목록이 반환되어야 한다

  Scenario: 스케줄 테이블 추가
    Given 스케줄 ID 1
    When POST /api/v1/schedule/insertScheduleTable.do
      | scheduleId | 1 |
      | tableNm | COMTN_MBER |
    Then 201 Created 응답

  Scenario: 스케줄 테이블 삭제
    Given 스케줄 테이블 ID 1
    When DELETE /api/v1/schedule/deleteScheduleTable.do?scheduleTableId=1
    Then 200 OK 응답
```

---

### AC-420: 관리자 인증

**Requirement Reference**: G-SFR-AM-001, G-SFR-AM-002, G-SFR-AM-003, G-SFR-AM-004

```gherkin
Feature: 관리자 인증
  As a 관리자
  I want to 시스템별로 로그인
  So that 멀티 시스템 관리

  Scenario: 관리자 로그인 화면 접근
    Given 로그인하지 않은 상태
    When GET /admin/login
    Then 200 OK 응답
    And 로그인 폼이 표시되어야 한다
    And 시스템 선택이 가능해야 한다

  Scenario: 시스템별 로그인
    Given 관리자 계정 "admin"
    And 시스템 "TEST01" 선택
    When POST /admin/login.do
      | mberId | admin |
      | password | admin123! |
      | sysId | TEST01 |
    Then 200 OK 응답
    And 해당 시스템의 관리자 권한이 부여되어야 한다

  Scenario: 권한 없는 시스템 로그인 시도
    Given 관리자 계정 "admin"
    And 권한이 없는 시스템 "OTHER"
    When POST /admin/login.do {"sysId": "OTHER", ...}
    Then 403 Forbidden 응답
    And error가 "NO_SYSTEM_PERMISSION"이어야 한다

  Scenario: 관리자 로그아웃
    Given 로그인된 상태
    When POST /admin/logout.do
    Then 200 OK 응답
    And 세션이 만료되어야 한다
```

---

### AC-421: 관리 목록 조회

**Requirement Reference**: G-SFR-AM-010

```gherkin
Feature: 관리 목록 조회
  As a 총관리자
  I want to 시스템 관리자 목록을 조회
  So that 관리자 권한 관리

  Scenario: 관리자 목록 조회
    Given 총관리자로 로그인한 상태
    When GET /api/v1/admin/selectAdminList.do
    Then 200 OK 응답
    And 관리자 목록이 반환되어야 한다
    And 각 관리자의 시스템, 권한이 표시되어야 한다

  Scenario: 시스템별 관리자 필터
    Given 시스템 ID "TEST01"
    When GET /api/v1/admin/selectAdminList.do?sysId=TEST01
    Then 해당 시스템의 관리자만 반환
```

---

### AC-422: 공지사항 관리

**Requirement Reference**: G-SFR-AM-020, G-SFR-AM-021, G-SFR-AM-022, G-SFR-AM-023, G-SFR-AM-024, G-SFR-AM-025

```gherkin
Feature: 공지사항 관리
  As a 관리자
  I want to 관리자용 공지사항을 관리
  So that 관리자 간 소통

  Scenario: 공지사항 목록 조회
    Given 관리자로 로그인한 상태
    When GET /api/v1/admin/notice/selectNoticeList.do
    Then 200 OK 응답
    And 공지사항 목록이 반환되어야 한다
    And 기간 내 공지만 표시되어야 한다

  Scenario: 공지사항 상세 조회
    Given 공지사항 ID 1이 존재
    When GET /api/v1/admin/notice/selectNotice.do?noticeId=1
    Then 200 OK 응답
    And 공지사항 상세가 반환되어야 한다

  Scenario: 공지사항 등록
    Given 관리자로 로그인한 상태
    When POST /api/v1/admin/notice/insertNotice.do
      | noticeNm | 정기 점검 안내 |
      | noticeCn | 내용 |
      | strtDt | 2026-01-27T00:00 |
      | endDt | 2026-12-31T23:59 |
    Then 201 Created 응답

  Scenario: 공지사항 수정
    Given 기존 공지사항 ID 1
    When PUT /api/v1/admin/notice/updateNotice.do
      | noticeId | 1 |
      | noticeNm | 수정된 제목 |
    Then 200 OK 응답

  Scenario: 공지사항 삭제
    Given 공지사항 ID 1
    When DELETE /api/v1/admin/notice/deleteNotice.do?noticeId=1
    Then 200 OK 응답

  Scenario: 기간 설정
    Given 공지사항 등록 시
    When strtDt와 endDt를 설정
    Then 해당 기간 내에만 공지가 표시되어야 한다
```

---

### AC-430: 대시보드 요약

**Requirement Reference**: G-SFR-AD-001, G-SFR-AD-002, G-SFR-AD-003, G-SFR-AD-004

```gherkin
Feature: 대시보드 요약
  As a 관리자
  I want to 한눈에 현황을 파악
  So that 효율적 관리

  Scenario: 대시보드 요약 정보 조회
    Given 관리자로 로그인한 상태
    When GET /api/v1/dashboard/selectSummary.do
    Then 200 OK 응답
    And 다음 정보가 포함되어야 한다:
      | 승인 대기 회원 수 |
      | 최근 게시글 수 |
      | 총 방문자 수 |
      | 오늘 방문자 수 |

  Scenario: 승인 대기 회원 수
    Given 승인대기 상태의 회원이 5명 존재
    When GET /api/v1/dashboard/selectPendingCount.do
    Then 5가 반환되어야 한다

  Scenario: 최근 게시글 수
    Given 최근 7일간 게시글이 10개 생성
    When GET /api/v1/dashboard/selectRecentPostCount.do
    Then 10이 반환되어야 한다

  Scenario: 방문자 통계
    Given 최근 7일간 방문자 기록
    When GET /api/v1/dashboard/selectVisitorStats.do?days=7
    Then 일별 방문자 수가 반환되어야 한다
    And 차트 데이터 형식이어야 한다
```

---

### AC-440: 시스템 관리 UI

**Requirement Reference**: G-INR-001, G-INR-006

```gherkin
Feature: 시스템 관리 UI
  As a 관리자
  I want to 웹에서 시스템을 관리
  So that 쉬운 관리

  Scenario: 시스템 목록 페이지 접근
    Given 관리자로 로그인한 상태
    When /admin/system 페이지 접근
    Then 시스템 목록 테이블이 표시되어야 한다
    And 검색/필터 폼이 표시되어야 한다

  Scenario: 시스템 등록 페이지
    Given 관리자로 로그인한 상태
    When /admin/system/insert 페이지 접근
    Then 시스템 등록 폼이 표시되어야 한다
    And 필수 필드가 표시되어야 한다

  Scenario: 시스템 등록 성공
    Given 시스템 등록 폼에 모든 필수 정보 입력
    When 저장 버튼 클릭
    Then 성공 메시지가 표시되어야 한다
    And 목록 페이지로 이동해야 한다

  Scenario: 도메인 관리
    Given 시스템 상세 페이지
    When 도메인 탭 클릭
    Then 도메인 목록이 표시되어야 한다
    And 도메인 추가 버튼이 표시되어야 한다
```

---

### AC-441: 백업 관리 UI

**Requirement Reference**: G-INR-002

```gherkin
Feature: 백업 관리 UI
  As a 관리자
  I want to 웹에서 백업/복원을 실행
  So that 쉬운 백업 관리

  Scenario: 백업 목록 페이지
    Given 관리자로 로그인한 상태
    When /admin/backup 페이지 접근
    Then 백업 목록 테이블이 표시되어야 한다
    And "백업 실행" 버튼이 표시되어야 한다

  Scenario: 전체 백업 실행
    Given 백업 관리 페이지
    When "전체 백업" 버튼 클릭
    Then 백업명 입력 모달이 표시되어야 한다
    And 백업명 입력 후 실행 요청
    And 진행률 표시가 시작되어야 한다

  Scenario: 백업 다운로드
    Given 백업 목록에서 다운로드 버튼 클릭
    When 다운로드 요청
    Then 백업 파일이 다운로드되어야 한다

  Scenario: 복원 실행
    Given 백업 목록에서 복원 버튼 클릭
    When 백업 파일 선택 후 복원 요청
    Then 확인 다이얼로그가 표시되어야 한다
    And 복원 완료 후 메시지 표시
```

---

### AC-442: 관리자 메인 UI

**Requirement Reference**: G-INR-003, G-INR-004

```gherkin
Feature: 관리자 메인 UI
  As a 관리자
  I want to 관리자 메인 화면에서 현황을 확인
  So that 빠른 의사결정

  Scenario: 대시보드 표시
    Given 관리자로 로그인한 상태
    When /admin/main 페이지 접근
    Then 요약 카드가 표시되어야 한다:
      | 승인 대기 회원 |
      | 최근 게시글 |
      | 총 방문자 |
      | 오늘 방문자 |

  Scenario: 공지사항 목록
    Given 관리자 메인 페이지
    Then 공지사항 영역이 표시되어야 한다
    And 최신 공지사항이 목록으로 표시되어야 한다

  Scenario: 승인 대기 회원 목록
    Given 관리자 메인 페이지
    Then 승인 대기 회원 목록이 표시되어야 한다
    And 즉시 승인/반려 버튼이 표시되어야 한다

  Scenario: 통계 차트
    Given 관리자 메인 페이지
    Then 방문자 통계 차트가 표시되어야 한다
    And 일별 추세가 그래프로 표시되어야 한다
```

---

### AC-450: 백엔드 통합 테스트

**Requirement Reference**: G-COR-CONST-001

```gherkin
Feature: 백엔드 통합 테스트
  As a 시스템
  I want to 전체 관리/운영 플로우 검증
  So that 시스템 정상 동작 확인

  Scenario: 시스템 등록 → 백업 → 복원 플로우
    Given 새 시스템 등록
    When 전체 백업 실행
    And 복원 실행
    Then 모든 단계가 정상 동작해야 한다

  Scenario: 권한 기반 접근 제어
    Given 일반 관리자 권한
    When 총관리자 전용 API 호출 (복원)
    Then 403 Forbidden 응답
```

---

### AC-451: E2E 테스트

**Requirement Reference**: -

```gherkin
Feature: E2E 테스트
  As a QA
  I want to 전체 관리자 시나리오 검증
  So that 실제 사용 환경 확인

  Scenario: 시스템 등록 시나리오
    Given 관리자로 로그인
    When 시스템 관리 → 시스템 등록 → 정보 입력 → 저장
    Then 시스템 목록에 새 시스템이 표시
    And 초기 데이터가 생성됨

  Scenario: 백업 실행 시나리오
    Given 관리자로 로그인
    When 백업 관리 → 전체 백업 → 백업명 입력 → 실행
    Then 백업 완료 메시지 표시
    And 백업 목록에 추가됨

  Scenario: 관리자 대시보드 시나리오
    Given 관리자로 로그인
    When 관리자 메인 페이지 접근
    Then 요약 정보, 공지사항, 통계 표시
    And 승인 대기 회원 목록 표시
```

---

## 3. Definition of Done (완료 정의)

### 3.1 기능 완료 기준

- [ ] 모든 인수 테스트 시나리오 통과 (AC-401 ~ AC-451)
- [ ] 단위 테스트 커버리지 80% 이상
- [ ] 통합 테스트 통과
- [ ] E2E 테스트 주요 시나리오 통과
- [ ] 백업/복원 기능 실제 검증 완료

### 3.2 문서화 완료 기준

- [ ] Swagger API 문서 작성
- [ ] API 응답 코드 정의서
- [ ] 데이터베이스 스키마 문서
- [ ] 백업/복원 매뉴얼
- [ ] CHANGELOG 업데이트

### 3.3 품질 완료 기준

- [ ] 린트 경고 0개 (Backend: Checkstyle, Frontend: ESLint)
- [ ] TypeScript strict 모드 통과
- [ ] 보안 검토 완료 (OWASP Top 10)
- [ ] 코드 리뷰 완료

### 3.4 배포 완료 기준

- [ ] 개발 환경 테스트 완료
- [ ] 스테이징 환경 테스트 완료
- [ ] 성능 기준 충족 (백업 1GB < 5분)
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
| 백업/복원 검증 | 실제 백업 파일로 복원 테스트 | DevOps |
| 스케줄러 검증 | 스케줄 설정 후 자동 실행 확인 | DevOps |
| 멀티 시스템 검증 | 여러 도메인으로 접속 테스트 | QA |

---

## 5. Traceability Matrix (추적 매트릭스)

| AC ID | Requirement ID | Test File | Status |
|-------|----------------|-----------|--------|
| AC-401 | G-SFR-SM-001 | SystemServiceTest.java | Pending |
| AC-402 | G-SFR-SM-002, G-SFR-SM-003 | SystemServiceTest.java | Pending |
| AC-403 | G-SFR-SM-010, G-SFR-SM-011, G-SFR-SM-012 | SystemServiceTest.java | Pending |
| AC-404 | G-SFR-SM-020, G-SFR-SM-021 | SystemServiceTest.java | Pending |
| AC-405 | G-SFR-SM-030, G-SFR-SM-031, G-SFR-SM-032 | DomainServiceTest.java | Pending |
| AC-406 | G-SFR-SM-040 | TemplateServiceTest.java | Pending |
| AC-410 | G-SFR-BU-001, G-SFR-BU-002 | BackupServiceTest.java | Pending |
| AC-411 | G-SFR-BU-010, G-SFR-BU-011, G-SFR-BU-012 | BackupServiceTest.java | Pending |
| AC-412 | G-SFR-BU-020, G-SFR-BU-021, G-SFR-BU-022 | RestoreServiceTest.java | Pending |
| AC-413 | G-SFR-BU-030, G-SFR-BU-031, G-SFR-BU-032, G-SFR-BU-033 | ScheduleServiceTest.java | Pending |
| AC-414 | G-SFR-BU-040, G-SFR-BU-041 | ScheduleTableServiceTest.java | Pending |
| AC-420 | G-SFR-AM-001, G-SFR-AM-002, G-SFR-AM-003, G-SFR-AM-004 | AdminLoginTest.java | Pending |
| AC-421 | G-SFR-AM-010 | AdminManagementTest.java | Pending |
| AC-422 | G-SFR-AM-020~025 | AdminNoticeServiceTest.java | Pending |
| AC-430 | G-SFR-AD-001~004 | DashboardServiceTest.java | Pending |
| AC-440 | G-INR-001, G-INR-006 | SystemManagement.spec.ts | Pending |
| AC-441 | G-INR-002 | BackupManagement.spec.ts | Pending |
| AC-442 | G-INR-003, G-INR-004 | AdminMain.spec.ts | Pending |
| AC-443 | G-INR-005 | Dashboard.spec.ts | Pending |
| AC-450 | G-COR-CONST-001 | AdminIntegrationTest.java | Pending |
| AC-451 | - | e2e/admin.spec.ts | Pending |
