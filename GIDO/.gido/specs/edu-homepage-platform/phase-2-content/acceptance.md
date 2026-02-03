# Phase 2: 콘텐츠 관리 시스템 - 인수 조건

---
spec_id: "edu-homepage-platform/phase-2-content"
phase: "acceptance"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 인수 조건 테이블
acceptance:
  # 메뉴 관리 관련
  - { id: AC-101, reqs: [G-SFR-MN-001, G-SFR-MN-002, G-SFR-MN-003, G-SFR-MN-004, G-INR-001], test: "MenuServiceTest.java", status: pending }
  - { id: AC-102, reqs: [G-SFR-MN-005], test: "MenuOrderTest.java", status: pending }
  - { id: AC-103, reqs: [G-SFR-MN-006], test: "MenuAuthorityTest.java", status: pending }
  - { id: AC-104, reqs: [G-SFR-MN-007], test: "MenuVisibilityTest.java", status: pending }
  # 게시판 관리 관련
  - { id: AC-105, reqs: [G-SFR-BB-001, G-SFR-BB-002, G-SFR-BB-003, G-SFR-BB-004, G-INR-002], test: "BoardServiceTest.java", status: pending }
  - { id: AC-106, reqs: [G-SFR-BB-005], test: "BoardTypeTest.java", status: pending }
  - { id: AC-107, reqs: [G-SFR-BB-006], test: "BoardAuthorityTest.java", status: pending }
  # 게시글 관리 관련
  - { id: AC-108, reqs: [G-SFR-NT-001, G-SFR-NT-002, G-SFR-NT-003, G-SFR-NT-004, G-SFR-NT-005, G-INR-003], test: "PostServiceTest.java", status: pending }
  - { id: AC-109, reqs: [G-SFR-NT-006], test: "EditorTest.java", status: pending }
  - { id: AC-110, reqs: [G-SFR-NT-007], test: "CommentServiceTest.java", status: pending }
  - { id: AC-111, reqs: [G-SFR-NT-008], test: "NoticePostTest.java", status: pending }
  # 파일 관리 관련
  - { id: AC-112, reqs: [G-SFR-FL-001, G-SFR-FL-002, G-INR-004], test: "FileServiceTest.java", status: pending }
  - { id: AC-113, reqs: [G-SFR-FL-003], test: "ImageThumbnailTest.java", status: pending }
  - { id: AC-114, reqs: [G-SFR-FL-004], test: "FileValidationTest.java", status: pending }
  # 보안 관련
  - { id: AC-115, reqs: [G-SER-001], test: "BoardAccessControlTest.java", status: pending }
  - { id: AC-116, reqs: [G-SER-002], test: "FileUploadSecurityTest.java", status: pending }
  - { id: AC-117, reqs: [G-SER-003], test: "XssProtectionTest.java", status: pending }
  - { id: AC-118, reqs: [G-SER-004], test: "CsrfProtectionTest.java", status: pending }
  # Frontend 관련
  - { id: AC-119, reqs: [G-INR-005], test: "MenuManagement.spec.ts", status: pending }
  - { id: AC-120, reqs: [G-INR-006], test: "BoardManagement.spec.ts", status: pending }
  - { id: AC-121, reqs: [G-INR-007], test: "BoardPost.spec.ts", status: pending }
  - { id: AC-122, reqs: [], test: "FileUpload.spec.ts", status: pending }
  # 통합 테스트
  - { id: AC-123, reqs: [G-COR-CONST-001], test: "ContentIntegrationTest.java", status: pending }
  - { id: AC-124, reqs: [], test: "e2e/content.spec.ts", status: pending }

# 품질 게이트
quality_gates:
  code:
    test_coverage: 80
    lint_warnings: 0
    type_coverage: 100
    doc_coverage: 80
  performance:
    response_time_p95: 500ms
    memory_limit: 512MB
    upload_size_limit: 100MB
  security:
    input_validation: true
    xss_protection: true
    csrf_protection: true
    file_type_validation: true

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
    - database_schema_docs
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
| 메뉴 조회 API 응답 시간 | < 200ms (p95) | JMeter 부하 테스트 |
| 게시판 목록 조회 | < 300ms (p95) | JMeter 부하 테스트 |
| 게시글 상세 조회 | < 300ms (p95) | JMeter 부하 테스트 |
| 파일 업로드 | < 5s (100MB) | 실제 파일 업로드 테스트 |
| 메모리 사용량 | < 512MB | 프로파일링 |

### 1.3 보안 기준

| 기준 | 검증 방법 |
|------|-----------|
| 게시판 접근 권한 | RBAC 테스트 케이스 |
| 파일 업로드 검증 | 확장자, MIME Type, 크기 검증 테스트 |
| XSS 방지 | HTML Sanitize 테스트 |
| CSRF 방지 | 토큰 검증 테스트 |

---

## 2. Acceptance Test Scenarios (인수 테스트 시나리오)

### AC-101: 메뉴 CRUD

**Requirement Reference**: G-SFR-MN-001~004, G-INR-001

```gherkin
Feature: 메뉴 CRUD
  As a 관리자
  I want to 메뉴를 등록/조회/수정/삭제
  So that 홈페이지 메뉴 구성

  Scenario: 메뉴 목록 조회 (트리 구조)
    Given 등록된 메뉴 데이터 존재
    When GET /api/v1/menu/selectMenuList.do 요청하면
    Then 200 OK 응답
    And 트리 구조의 메뉴 목록이 반환되어야 한다
    And 최대 3depth까지 표시되어야 한다

  Scenario: 메뉴 등록
    Given 관리자 권한으로 로그인
    When POST /api/v1/menu/insertMenu.do
      | menuNm | 학교소개 |
      | menuUrl | /intro |
      | upperMenuId | (null) |
      | menuOrdr | 1 |
      | useAt | Y |
      | menuTy | LINK |
    Then 201 Created 응답
    And DB에 메뉴가 생성되어야 한다
    And MENU_DPTH가 1이어야 한다

  Scenario: 하위 메뉴 등록
    Given 상위 메뉴 ID "MENU001" 존재
    When POST /api/v1/menu/insertMenu.do
      | menuNm | 인사말 |
      | upperMenuId | MENU001 |
    Then 201 Created 응답
    And MENU_DPTH가 2이어야 한다
    And UPPER_MENU_ID가 "MENU001"이어야 한다

  Scenario: 메뉴 수정
    Given 기존 메뉴 ID "MENU001"
    When PUT /api/v1/menu/updateMenu.do {"menuId": "MENU001", "menuNm": "학교안내"}
    Then 200 OK 응답
    And MENU_NM이 "학교안내"로 변경되어야 한다

  Scenario: 메뉴 삭제 (하위 메뉴 없음)
    Given 하위 메뉴가 없는 메뉴 ID "MENU003"
    When DELETE /api/v1/menu/deleteMenu.do?menuId=MENU003
    Then 200 OK 응답
    And DB에서 메뉴가 삭제되어야 한다

  Scenario: 메뉴 삭제 (하위 메뉴 있음)
    Given 하위 메뉴가 있는 메뉴 ID "MENU001"
    When DELETE /api/v1/menu/deleteMenu.do?menuId=MENU001
    Then 400 Bad Request 응답
    And error가 "HAS_CHILD_MENU"이어야 한다
```

---

### AC-102: 메뉴 순서 변경

**Requirement Reference**: G-SFR-MN-005

```gherkin
Feature: 메뉴 순서 변경
  As a 관리자
  I want to 드래그앤드롭으로 메뉴 순서 변경
  So that 메뉴 정렬 편의성

  Scenario: 같은 레벨 내 순서 변경
    Given 메뉴 목록
      | MENU001 | 학교소개 | 1 |
      | MENU002 | 학사안내 | 2 |
      | MENU003 | 게시판   | 3 |
    When PUT /api/v1/menu/updateMenuOrder.do
      | menuId | newOrdr |
      | MENU001 | 2        |
      | MENU002 | 1        |
    Then 200 OK 응답
    And MENU001의 MENU_ORDR가 2로 변경되어야 한다
    And MENU002의 MENU_ORDR가 1로 변경되어야 한다

  Scenario: 부모 메뉴 변경
    Given 메뉴 구조
      | MENU001 | 학교소개 (root)    |
      | MENU002 | 인사말 (MENU001 하위) |
      | MENU003 | 학사안내 (root)     |
    When PUT /api/v1/menu/updateMenuOrder.do
      | menuId | newUpperMenuId |
      | MENU002 | (null)          |
    Then 200 OK 응답
    And MENU002의 UPPER_MENU_ID가 null이어야 한다
    And MENU002의 MENU_DPTH가 1로 변경되어야 한다
```

---

### AC-103: 메뉴 권한 설정

**Requirement Reference**: G-SFR-MN-006

```gherkin
Feature: 메뉴별 권한 설정
  As a 관리자
  I want to 메뉴별 접근 권한 설정
  So that 보안 정책 적용

  Scenario: 전체공개 메뉴 설정
    Given 메뉴 ID "MENU001"
    When POST /api/v1/menu/setMenuAuthority.do
      | menuId | MENU001 |
      | accessType | ALL   |
    Then 200 OK 응답
    And 비로그인 사용자도 메뉴 접근 가능해야 한다

  Scenario: 로그인 사용자 전용 메뉴
    Given 메뉴 ID "MENU002"
    When POST /api/v1/menu/setMenuAuthority.do
      | menuId | MENU002 |
      | accessType | USER  |
    Then 200 OK 응답
    And 비로그인 사용자 접근 시 401 응답
    And 로그인 사용자 접근 시 200 응답

  Scenario: 관리자 전용 메뉴
    Given 메뉴 ID "MENU003"
    When POST /api/v1/menu/setMenuAuthority.do
      | menuId | MENU003 |
      | accessType | ADMIN |
    Then 200 OK 응답
    And 일반 사용자 접근 시 403 응답
    And 관리자 접근 시 200 응답
```

---

### AC-105: 게시판 CRUD

**Requirement Reference**: G-SFR-BB-001~004, G-INR-002

```gherkin
Feature: 게시판 CRUD
  As a 관리자
  I want to 게시판을 등록/조회/수정/삭제
  So that 게시판 관리

  Scenario: 게시판 목록 조회
    Given 등록된 게시판 데이터 존재
    When GET /api/v1/bbs/selectBbsList.do 요청하면
    Then 200 OK 응답
    And 게시판 목록이 반환되어야 한다
    And 게시글 수가 포함되어야 한다

  Scenario: 게시판 등록
    Given 관리자 권한으로 로그인
    When POST /api/v1/bbs/insertBbs.do
      | bbsId | NOTICE    |
      | bbsNm | 공지사항   |
      | bbsTyCode | GENERAL |
      | fileAtchAt | Y      |
      | replyAt | N        |
    Then 201 Created 응답
    And DB에 게시판이 생성되어야 한다

  Scenario: 게시판 ID 중복
    Given 이미 존재하는 게시판 ID "NOTICE"
    When POST /api/v1/bbs/insertBbs.do {"bbsId": "NOTICE", ...}
    Then 400 Bad Request 응답
    And error가 "DUPLICATE_BBS_ID"이어야 한다

  Scenario: 게시판 수정
    Given 기존 게시판 ID "NOTICE"
    When PUT /api/v1/bbs/updateBbs.do {"bbsId": "NOTICE", "bbsNm": "공지사항(수정)"}
    Then 200 OK 응답
    And BBS_NM이 "공지사항(수정)"으로 변경되어야 한다

  Scenario: 게시판 삭제 (게시글 없음)
    Given 게시글이 없는 게시판 ID "FREE"
    When DELETE /api/v1/bbs/deleteBbs.do?bbsId=FREE
    Then 200 OK 응답
    And DB에서 게시판이 삭제되어야 한다

  Scenario: 게시판 삭제 (게시글 있음)
    Given 게시글이 있는 게시판 ID "NOTICE"
    When DELETE /api/v1/bbs/deleteBbs.do?bbsId=NOTICE
    Then 400 Bad Request 응답
    And error가 "HAS_POSTS"이어야 한다
```

---

### AC-106: 게시판 유형 설정

**Requirement Reference**: G-SFR-BB-005

```gherkin
Feature: 게시판 유형 설정
  As a 관리자
  I want to 다양한 게시판 유형 생성
  So that 목적에 맞는 게시판 제공

  Scenario: 일반 게시판 생성
    When POST /api/v1/bbs/insertBbs.do
      | bbsId | FREE     |
      | bbsNm | 자유게시판 |
      | bbsTyCode | GENERAL |
    Then 201 Created 응답
    And 목록형 게시판으로 생성되어야 한다

  Scenario: 갤러리 게시판 생성
    When POST /api/v1/bbs/insertBbs.do
      | bbsId | GALLERY  |
      | bbsNm | 갤러리    |
      | bbsTyCode | GALLERY |
    Then 201 Created 응답
    And 썸네일 그리드형 게시판으로 생성되어야 한다

  Scenario: FAQ 게시판 생성
    When POST /api/v1/bbs/insertBbs.do
      | bbsId | FAQ      |
      | bbsNm | FAQ      |
      | bbsTyCode | FAQ     |
    Then 201 Created 응답
    And 질문/답변 아코디언형 게시판으로 생성되어야 한다

  Scenario: QnA 게시판 생성
    When POST /api/v1/bbs/insertBbs.do
      | bbsId | QNA      |
      | bbsNm | 문의하기  |
      | bbsTyCode | QNA     |
    Then 201 Created 응답
    And 비공개 1:1 문의 게시판으로 생성되어야 한다
```

---

### AC-108: 게시글 CRUD

**Requirement Reference**: G-SFR-NT-001~005, G-INR-003

```gherkin
Feature: 게시글 CRUD
  As a 사용자
  I want to 게시글을 작성/조회/수정/삭제
  So that 정보 공유

  Scenario: 게시글 목록 조회
    Given 게시판 ID "NOTICE"에 게시글 10개 존재
    When GET /api/v1/ntt/selectNttList.do?bbsId=NOTICE
    Then 200 OK 응답
    And 게시글 목록이 반환되어야 한다
    And 페이징 정보가 포함되어야 한다
    And 기본 20건/페이지로 표시되어야 한다

  Scenario: 게시글 검색
    Given 게시판 ID "NOTICE"에 게시글 다수 존재
    When GET /api/v1/ntt/selectNttList.do?bbsId=NOTICE&searchType=tt&keyword=시험
    Then 200 OK 응답
    And 제목에 "시험"이 포함된 게시글만 반환되어야 한다

  Scenario: 게시글 상세 조회
    Given 게시글 ID "NTT001" 존재
    And 조회수 5회
    When GET /api/v1/ntt/selectNtt.do?nttId=NTT001
    Then 200 OK 응답
    And 게시글 정보가 반환되어야 한다
    And 조회수가 6으로 증가해야 한다

  Scenario: 게시글 작성
    Given 게시판 ID "NOTICE"에 글쓰기 권한 있는 사용자
    When POST /api/v1/ntt/insertNtt.do
      | bbsId | NOTICE        |
      | nttSj | 시험 공지입니다 |
      | nttCn | <p>내용</p>   |
      | noticeAt | N          |
    Then 201 Created 응답
    And DB에 게시글이 생성되어야 한다
    And NTT_NO가 게시판별 순번으로 부여되어야 한다

  Scenario: 공지사항 상단 고정 게시글
    Given 관리자 권한
    When POST /api/v1/ntt/insertNtt.do
      | bbsId | NOTICE        |
      | nttSj | 중요 공지     |
      | noticeAt | Y          |
    Then 201 Created 응답
    And NOTICE_AT이 'Y'로 설정되어야 한다
    And 목록 조회 시 상단에 표시되어야 한다

  Scenario: 게시글 수정 (작성자)
    Given 게시글 ID "NTT001" 작성자 "user001"
    When PUT /api/v1/ntt/updateNtt.do {"nttId": "NTT001", "nttSj": "수정된 제목"}
      And 인증 토큰: "user001"
    Then 200 OK 응답
    And 제목이 "수정된 제목"으로 변경되어야 한다

  Scenario: 게시글 수정 (권한 없는 사용자)
    Given 게시글 ID "NTT001" 작성자 "user001"
    When PUT /api/v1/ntt/updateNtt.do {"nttId": "NTT001", ...}
      And 인증 토큰: "user002"
    Then 403 Forbidden 응답
    And error가 "FORBIDDEN"이어야 한다

  Scenario: 게시글 삭제 (논리 삭제)
    Given 게시글 ID "NTT001" 작성자 "user001"
    When DELETE /api/v1/ntt/deleteNtt.do?nttId=NTT001
      And 인증 토큰: "user001"
    Then 200 OK 응답
    And DEL_AT이 'Y'로 설정되어야 한다
    And 목록 조회 시 표시되지 않아야 한다
```

---

### AC-109: WYSIWYG 에디터

**Requirement Reference**: G-SFR-NT-006

```gherkin
Feature: WYSIWYG 에디터
  As a 사용자
  I want to Rich Text 에디터로 게시글 작성
  So that 콘텐츠 풍부한 게시글 작성

  Scenario: 에디터 기본 기능
    Given 게시글 작성 페이지 접속
    Then 에디터가 표시되어야 한다
    And 다음 기능이 제공되어야 한다:
      | 기능       | 설명          |
      | bold      | 굵은 글씨     |
      | italic    | 기울임        |
      | underline | 밑줄          |
      | link      | 링크 삽입     |
      | image     | 이미지 삽입    |
      | table     | 표 삽입       |

  Scenario: 이미지 드래그앤드롭 업로드
    Given 에디터에 이미지 파일 "test.png" 준비
    When 에디터에 이미지 드래그앤드롭
    Then 이미지가 업로드되어야 한다
    And 에디터에 <img> 태그가 삽입되어야 한다
    And ATCH_FILE_ID가 생성되어야 한다

  Scenario: HTML 콘텐츠 저장
    Given 에디터에 다음 HTML 작성
      """
      <h2>제목</h2>
      <p>내용입니다</p>
      <ul>
        <li>항목1</li>
        <li>항목2</li>
      </ul>
      """
    When 게시글 저장
    Then HTML이 그대로 저장되어야 한다
    And 상세 조회 시 HTML이 렌더링되어야 한다
```

---

### AC-110: 댓글 기능

**Requirement Reference**: G-SFR-NT-007

```gherkin
Feature: 댓글 기능
  As a 사용자
  I want to 게시글에 댓글 작성
  So that 소통

  Scenario: 댓글 작성
    Given 게시글 ID "NTT001" 존재
    And 댓글 허용 게시판
    When POST /api/v1/ntt/insertReply.do
      | nttId | NTT001      |
      | replyCn | 좋은 글이네요 |
    Then 201 Created 응답
    And 댓글이 생성되어야 한다
    And UPPER_REPLY_ID가 null이어야 한다

  Scenario: 답글 작성
    Given 댓글 ID "REPLY001" 존재
    When POST /api/v1/ntt/insertReply.do
      | nttId | NTT001         |
      | upperReplyId | REPLY001 |
      | replyCn | 동감합니다   |
    Then 201 Created 응답
    And UPPER_REPLY_ID가 "REPLY001"이어야 한다

  Scenario: 댓글 목록 조회
    Given 게시글 ID "NTT001"에 댓글 3개 존재
    When GET /api/v1/ntt/selectReplyList.do?nttId=NTT001
    Then 200 OK 응답
    And 댓글 목록이 반환되어야 한다
    And 답글이 부모 댓글 하위에 표시되어야 한다

  Scenario: 댓글 삭제
    Given 댓글 ID "REPLY001" 작성자 "user001"
    When DELETE /api/v1/ntt/deleteReply.do?replyId=REPLY001
      And 인증 토큰: "user001"
    Then 200 OK 응답
    And DEL_AT이 'Y'로 설정되어야 한다
    And "삭제된 댓글입니다"로 표시되어야 한다
```

---

### AC-112: 파일 업로드/다운로드

**Requirement Reference**: G-SFR-FL-001, G-SFR-FL-002, G-INR-004

```gherkin
Feature: 파일 업로드/다운로드
  As a 사용자
  I want to 게시글에 파일 첨부
  So that 파일 공유

  Scenario: 파일 업로드 (단일)
    Given 파일 "document.pdf" (1MB) 준비
    When POST /api/v1/file/uploadFile.do
      | file | document.pdf |
    Then 201 Created 응답
    And ATCH_FILE_ID가 반환되어야 한다
    And 파일이 저장소에 저장되어야 한다
    And COMTN_ATCH_FILE에 레코드 생성되어야 한다
    And COMTN_FILE_DETAIL에 파일 정보 저장되어야 한다

  Scenario: 파일 업로드 (다중)
    Given 파일 3개 준비
      | file1.pdf | 1MB  |
      | file2.jpg | 2MB  |
      | file3.png | 500KB|
    When POST /api/v1/file/uploadFile.do (멀티파트)
    Then 201 Created 응답
    And 하나의 ATCH_FILE_ID가 반환되어야 한다
    And 3개의 파일이 모두 저장되어야 한다
    And FILE_SN이 1, 2, 3으로 부여되어야 한다

  Scenario: 파일 업로드 (크기 초과)
    Given 파일 "large.zip" (150MB) 준비
    When POST /api/v1/file/uploadFile.do
      | file | large.zip |
    Then 400 Bad Request 응답
    And error가 "FILE_TOO_LARGE"이어야 한다

  Scenario: 파일 다운로드
    Given ATCH_FILE_ID "FILE202601270001"에 파일 2개 저장
    When GET /api/v1/file/downloadFile.do?atchFileId=FILE202601270001&fileSn=1
    Then 200 OK 응답
    And Content-Type이 파일 MIME Type이어야 한다
    And Content-Disposition에 원본 파일명이 포함되어야 한다
    And DOWN_CNT가 1 증가해야 한다

  Scenario: 파일 목록 조회
    Given ATCH_FILE_ID "FILE202601270001"에 파일 2개 저장
    When GET /api/v1/file/selectFileList.do?atchFileId=FILE202601270001
    Then 200 OK 응답
    And 파일 목록이 반환되어야 한다
      | orignlFileNm | fileSize | downCnt |
      | file1.pdf    | 1048576  | 0       |
      | file2.jpg    | 2097152  | 5       |

  Scenario: 파일 삭제
    Given ATCH_FILE_ID "FILE202601270001" 소유자 "user001"
    When DELETE /api/v1/file/deleteFile.do?atchFileId=FILE202601270001
      And 인증 토큰: "user001"
    Then 200 OK 응답
    And COMTN_ATCH_FILE에서 레코드 삭제되어야 한다
    And 저장소에서 파일이 삭제되어야 한다
```

---

### AC-113: 이미지 썸네일

**Requirement Reference**: G-SFR-FL-003

```gherkin
Feature: 이미지 썸네일 자동 생성
  As a 시스템
  I want to 업로드된 이미지에 썸네일 생성
  So that 미리보기 성능 향상

  Scenario: 이미지 업로드 시 썸네일 생성
    Given 이미지 파일 "photo.jpg" (1920x1080) 준비
    When POST /api/v1/file/uploadFile.do
    Then 원본 이미지가 저장되어야 한다
    And 200x200 썸네일이 생성되어야 한다
    And 400x400 썸네일이 생성되어야 한다
    And 썸네일 파일명 규칙: "{uuid}_thumb_200.jpg"

  Scenario: 썸네일 조회
    Given 이미지 ID "IMG001" 존재
    When GET /api/v1/file/selectThumb.do?fileId=IMG001&size=200
    Then 200 OK 응답
    And 200x200 썸네일 이미지가 반환되어야 한다
```

---

### AC-114: 파일 유형 검증

**Requirement Reference**: G-SFR-FL-004

```gherkin
Feature: 파일 유형 검증
  As a 시스템
  I want to 허용된 파일 유형만 업로드
  So that 보안 유지

  Scenario: 허용된 파일 업로드
    Given PDF 파일 "document.pdf" 준비
    When POST /api/v1/file/uploadFile.do
    Then 201 Created 응답
    And 파일이 업로드되어야 한다

  Scenario: 금지된 파일 확장자
    Given 실행 파일 "program.exe" 준비
    When POST /api/v1/file/uploadFile.do
      | file | program.exe |
    Then 400 Bad Request 응답
    And error가 "INVALID_FILE_TYPE"이어야 한다

  Scenario: MIME Type 불일치
    Given PNG 파일 확장자를 .exe로 변경
    When POST /api/v1/file/uploadFile.do
      | file | fake.exe |
    Then 400 Bad Request 응답
    And error가 "MIME_TYPE_MISMATCH"이어야 한다

  Scenario: 허용 확장자 목록
    Given 다음 확장자만 허용 설정
      | jpg | jpeg | png | gif | pdf | doc | docx |
      | xls | xlsx | ppt | pptx | hwp |
    When 검증 로직 실행
    Then 허용된 확장자만 업로드 가능해야 한다
```

---

### AC-115: 게시판 접근 권한

**Requirement Reference**: G-SER-001

```gherkin
Feature: 게시판 접근 권한
  As a 시스템
  I want to 게시판별 접근 권한 검증
  So that 무단 접근 방지

  Scenario: 전체공개 게시판
    Given 게시판 "NOTICE" 접근 권한: ALL
    When 비로그인 상태로 GET /api/v1/ntt/selectNttList.do?bbsId=NOTICE
    Then 200 OK 응답

  Scenario: 로그인 사용자 전용 게시판
    Given 게시판 "FREE" 접근 권한: USER
    When 비로그인 상태로 GET /api/v1/ntt/selectNttList.do?bbsId=FREE
    Then 401 Unauthorized 응답
    When 로그인 상태로 GET /api/v1/ntt/selectNttList.do?bbsId=FREE
    Then 200 OK 응답

  Scenario: 관리자 전용 게시판
    Given 게시판 "ADMIN" 접근 권한: ADMIN
    When 일반 사용자로 GET /api/v1/ntt/selectNttList.do?bbsId=ADMIN
    Then 403 Forbidden 응답
    When 관리자로 GET /api/v1/ntt/selectNttList.do?bbsId=ADMIN
    Then 200 OK 응답

  Scenario: 글쓰기 권한
    Given 게시판 "NOTICE" 글쓰기 권한: ADMIN
    When 일반 사용자로 POST /api/v1/ntt/insertNtt.do
      | bbsId | NOTICE |
    Then 403 Forbidden 응답
```

---

### AC-116: 파일 업로드 보안

**Requirement Reference**: G-SER-002

```gherkin
Feature: 파일 업로드 보안 검증
  As a 시스템
  I want to 업로드 파일 보안 검증
  So that 악성 파일 방지

  Scenario: 파일 크기 검증
    Given 최대 파일 크기 100MB 설정
    When 150MB 파일 업로드 시도
    Then 400 Bad Request 응답
    And error가 "FILE_TOO_LARGE"이어야 한다

  Scenario: 동시 업로드 제한
    Given 동시 업로드 최대 5개 설정
    When 6개 파일 동시 업로드 시도
    Then 400 Bad Request 응답
    And error가 "TOO_MANY_FILES"이어야 한다

  Scenario: 파일 확장자 검증
    Given 허용 확장자: jpg, png, pdf
    When .sh 파일 업로드 시도
    Then 400 Bad Request 응답
    And error가 "INVALID_EXTENSION"이어야 한다

  Scenario: MIME Type 검증
    Given PDF 파일
    When MIME Type이 "application/pdf"가 아닌 경우
    Then 400 Bad Request 응답
    And error가 "INVALID_MIME_TYPE"이어야 한다

  Scenario: 파일명 검증
    Given 파일명 "../../../../etc/passwd.pdf" 시도
    Then 파일명 정제가 수행되어야 한다
    And 경로 순회 공격이 방지되어야 한다
```

---

### AC-117: XSS 방지

**Requirement Reference**: G-SER-003

```gherkin
Feature: XSS 방지
  As a 시스템
  I want to XSS 공격 방지
  So that 사용자 보호

  Scenario: 스크립트 태그 필터링
    Given 게시글 작성 시
      | nttCn | <script>alert('XSS')</script> |
    When 게시글 저장
    Then 스크립트 태그가 제거되어야 한다
    Or 스크립트 태그가 이스케이프되어야 한다

  Scenario: 이벤트 핸들러 필터링
    Given 게시글 작성 시
      | nttCn | <img src=x onerror=alert('XSS')> |
    When 게시글 저장
    Then onerror 속성이 제거되어야 한다

  Scenario: Sanitize 후 허용 태그 유지
    Given 게시글 작성 시
      | nttCn | <p><strong>굵은글씨</strong></p> |
    When 게시글 저장
    Then <p>, <strong> 태그가 유지되어야 한다

  Scenario: 출력 시 이스케이프
    Given 게시글 제목 "<script>alert(1)</script>" 저장
    When 게시글 목록 조회
    Then &lt;script&gt;로 이스케이프되어 표시되어야 한다
```

---

### AC-119: 메뉴관리 UI

**Requirement Reference**: G-INR-005

```gherkin
Feature: 메뉴관리 UI
  As a 관리자
  I want to 메뉴 관리 화면에서 메뉴 CRUD
  So that 직관적인 메뉴 관리

  Scenario: 메뉴 트리 표시
    Given 관리자로 로그인한 상태
    When 메뉴관리 페이지 접근
    Then 트리 형태의 메뉴 구조가 표시되어야 한다
    And 각 메뉴에 편집/삭제 버튼 표시
    And 상위/하위 관계 시각적으로 표현

  Scenario: 메뉴 등록 폼
    Given 메뉴관리 페이지
    When "메뉴 추가" 버튼 클릭
    Then 다음 필드를 가진 폼이 표시되어야 한다:
      | 메뉴 이름 (필수)     |
      | 메뉴 URL             |
      | 상위 메뉴 (선택)      |
      | 정렬 순서             |
      | 사용 여부 (체크박스)  |
      | 메뉴 유형 (라디오)    |

  Scenario: 드래그앤드롭 순서 변경
    Given 메뉴 트리 표시 중
    When 메뉴를 드래그하여 다른 위치에 드롭
    Then 순서가 즉시 변경되어야 한다
    And "저장" 버튼 클릭 시 변경 사항 반영

  Scenario: 메뉴 삭제 확인
    Given 하위 메뉴가 있는 메뉴 선택
    When "삭제" 버튼 클릭
    Then "하위 메뉴가 있어 삭제할 수 없습니다" 경고 표시
    And 삭제가 진행되지 않아야 한다
```

---

### AC-120: 게시판관리 UI

**Requirement Reference**: G-INR-006

```gherkin
Feature: 게시판관리 UI
  As a 관리자
  I want to 게시판 관리 화면에서 게시판 CRUD
  So that 게시판 관리

  Scenario: 게시판 목록 표시
    Given 관리자로 로그인한 상태
    When 게시판관리 페이지 접근
    Then 게시판 목록 테이블이 표시되어야 한다
      | 게시판ID | 게시판명 | 유형 | 게시글 수 | 사용여부 |
    And "새 게시판" 버튼 표시

  Scenario: 게시판 등록 폼
    Given 게시판관리 페이지
    When "새 게시판" 버튼 클릭
    Then 다음 필드를 가진 폼이 표시되어야 한다:
      | 게시판 ID (필수, 영문)      |
      | 게시판명 (필수)             |
      | 게시판 유형 (셀렉트)        |
      | 첨부파일 허용 (체크박스)    |
      | 댓글 허용 (체크박스)        |

  Scenario: 게시판 유형별 설정
    Given 게시판 등록 폼
    When 유형을 "갤러리" 선택
    Then 갤러리 전용 설정이 표시되어야 한다
      | 썸네일 크기          |
      | 그리드 열 수         |
    When 유형을 "FAQ" 선택
    Then FAQ 전용 설정이 표시되어야 한다
      | 질문 표시 형식       |
```

---

### AC-121: 게시글 UI

**Requirement Reference**: G-INR-007

```gherkin
Feature: 게시글 UI
  As a 사용자
  I want to 게시판에서 게시글 조회/작성
  So that 정보 공유

  Scenario: 게시글 목록 페이지
    Given 게시판 "NOTICE" 접속
    Then 다음이 표시되어야 한다:
      | 게시글 목록 (번호, 제목, 작성자, 작성일, 조회수) |
      | 페이지네이션                                 |
      | 검색폼 (제목, 내용, 작성자)                    |
      | "글쓰기" 버튼 (권한 있을 시)                  |

  Scenario: 공지사항 상단 고정 표시
    Given 공지사항 게시판
    And NOTICE_AT='Y'인 게시글 존재
    When 게시글 목록 조회
    Then 공지사항이 목록 상단에 배지와 함께 표시되어야 한다
    And 배경색이 구분되어야 한다

  Scenario: 게시글 상세 페이지
    Given 게시글 ID "NTT001" 클릭
    Then 다음이 표시되어야 한다:
      | 제목                      |
      | 작성자, 작성일, 조회수     |
      | 본문 내용 (HTML 렌더링)    |
      | 첨부파일 목록 (있을 시)    |
      | "수정", "삭제" 버튼 (권한 있을 시) |
      | 이전글/다음글 네비게이션  |

  Scenario: 게시글 작성 페이지
    Given "글쓰기" 버튼 클릭
    Then 다음이 표시되어야 한다:
      | 제목 입력 필드 (필수)      |
      | WYSIWYG 에디터            |
      | 파일 업로드 영역           |
      | 공지사항 체크박스 (관리자) |
      | 비밀글 체크박스           |
      | "작성완료", "취소" 버튼   |

  Scenario: 파일 업로드 UI
    Given 게시글 작성 페이지
    When 파일 선택 버튼 클릭
    Then 파일 선택 다이얼로그 표시
    And 파일 선택 시 진행률 바 표시
    And 업로드 완료 후 파일 목록 표시
      | 파일명 | 크기 | 삭제 버튼 |
```

---

### AC-123: 백엔드 통합 테스트

**Requirement Reference**: G-COR-CONST-001

```gherkin
Feature: 콘텐츠 관리 통합 테스트
  As a 시스템
  I want to 전체 콘텐츠 관리 플로우 검증
  So that 시스템 정상 동작 확인

  Scenario: 메뉴 → 게시판 → 게시글 플로우
    Given 관리자 로그인
    When 메뉴 등록 → 게시판 등록 → 게시판을 메뉴에 연결
    And 사용자가 메뉴를 통해 게시판 접속
    And 게시글 작성 → 파일 첨부 → 저장
    Then 모든 단계가 정상 동작해야 한다
    And 프론트엔드에서 게시글이 표시되어야 한다

  Scenario: 파일 업로드 → 게시글 → 다운로드 플로우
    Given 사용자 로그인
    When 파일 업로드 → ATCH_FILE_ID 획득
    And 게시글 작성 시 파일 ID 연결
    And 다른 사용자가 게시글 상세 조회
    And 파일 다운로드 클릭
    Then 파일이 정상 다운로드되어야 한다
    And 다운로드 횟수가 증가해야 한다

  Scenario: 권한 기반 접근 제어
    Given 3명의 사용자 (비로그인, 일반, 관리자)
    When 관리자 전용 게시판에 접근 시도
    Then 비로그인: 401 응답
    And 일반 사용자: 403 응답
    And 관리자: 200 응답
```

---

### AC-124: E2E 테스트

**Requirement Reference**: -

```gherkin
Feature: E2E 테스트
  As a QA
  I want to 전체 사용자 시나리오 검증
  So that 실제 사용 환경 확인

  Scenario: 관리자 게시판 생성 시나리오
    Given 브라우저에서 관리자 로그인
    When 관리자 메뉴 → 게시판관리 접속
    And "새 게시판" 클릭
    And 정보 입력 (ID: FREE, 이름: 자유게시판, 유형: 일반)
    And 저장 버튼 클릭
    Then 게시판 목록에 "자유게시판" 표시
    And 성공 메시지 표시

  Scenario: 사용자 게시글 작성 시나리오
    Given 브라우저에서 사용자 로그인
    When 자유게시판 접속
    And "글쓰기" 클릭
    And 제목, 내용 입력
    And 파일 첨부 (이미지 1개)
    And "작성완료" 클릭
    Then 게시글 목록에 새 글 표시
    And 첨부파일 아이콘 표시

  Scenario: 공지사항 고정 시나리오
    Given 관리자로 공지사항 게시판 접속
    And "글쓰기" 클릭
    And 제목: "중요공지", 내용 입력
    And "공지사항" 체크박스 선택
    And "작성완료" 클릭
    When 일반 사용자로 공지사항 게시판 접속
    Then "중요공지"가 목록 최상단에 표시
    And "공지" 배지 표시
```

---

## 3. Definition of Done (완료 정의)

### 3.1 기능 완료 기준

- [ ] 모든 인수 테스트 시나리오 통과 (AC-101 ~ AC-124)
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
- [ ] 성능 기준 충족 (응답 시간 < 500ms p95)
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
| 파일 업로드 검증 | 다양한 파일 포맷 테스트 | QA |
| 접근성 검증 | Lighthouse, axe-core | Frontend |

---

## 5. Traceability Matrix (추적 매트릭스)

| AC ID | Requirement ID | Test File | Status |
|-------|----------------|-----------|--------|
| AC-101 | G-SFR-MN-001~004, G-INR-001 | MenuServiceTest.java | Pending |
| AC-102 | G-SFR-MN-005 | MenuOrderTest.java | Pending |
| AC-103 | G-SFR-MN-006 | MenuAuthorityTest.java | Pending |
| AC-104 | G-SFR-MN-007 | MenuVisibilityTest.java | Pending |
| AC-105 | G-SFR-BB-001~004, G-INR-002 | BoardServiceTest.java | Pending |
| AC-106 | G-SFR-BB-005 | BoardTypeTest.java | Pending |
| AC-107 | G-SFR-BB-006 | BoardAuthorityTest.java | Pending |
| AC-108 | G-SFR-NT-001~005, G-INR-003 | PostServiceTest.java | Pending |
| AC-109 | G-SFR-NT-006 | EditorTest.java | Pending |
| AC-110 | G-SFR-NT-007 | CommentServiceTest.java | Pending |
| AC-111 | G-SFR-NT-008 | NoticePostTest.java | Pending |
| AC-112 | G-SFR-FL-001, G-SFR-FL-002, G-INR-004 | FileServiceTest.java | Pending |
| AC-113 | G-SFR-FL-003 | ImageThumbnailTest.java | Pending |
| AC-114 | G-SFR-FL-004 | FileValidationTest.java | Pending |
| AC-115 | G-SER-001 | BoardAccessControlTest.java | Pending |
| AC-116 | G-SER-002 | FileUploadSecurityTest.java | Pending |
| AC-117 | G-SER-003 | XssProtectionTest.java | Pending |
| AC-118 | G-SER-004 | CsrfProtectionTest.java | Pending |
| AC-119 | G-INR-005 | MenuManagement.spec.ts | Pending |
| AC-120 | G-INR-006 | BoardManagement.spec.ts | Pending |
| AC-121 | G-INR-007 | BoardPost.spec.ts | Pending |
| AC-122 | - | FileUpload.spec.ts | Pending |
| AC-123 | G-COR-CONST-001 | ContentIntegrationTest.java | Pending |
| AC-124 | - | e2e/content.spec.ts | Pending |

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
// src/test/java/egovframework/edu/menu/MenuServiceTest.java
@Test
@DisplayName("G-SFR-MN-002: WHEN 메뉴 등록 THE SYSTEM SHALL 메뉴 생성 (MUST)")
void testG_Sfr_Mn_002_WhenInsertMenu_SystemShallCreateMenu() {
    // Given: 상위 메뉴 "MENU001" 존재
    // When: 메뉴 등록 요청
    // Then: 메뉴가 생성되고 MENU_DPTH가 2이어야 한다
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
- [ ] 메뉴 조회 API: < 200ms (p95)
- [ ] 게시글 목록 조회: < 300ms (p95)
- [ ] 게시글 상세 조회: < 300ms (p95)
- [ ] 파일 업로드 (10MB): < 3초
- [ ] 페이지 로드 시간: < 2초
- [ ] 메모리 사용량: < 512MB
- [ ] 동시 접속: >= 1,000명

**검증 방법**:
```bash
# JMeter 부하 테스트
jmeter -n -t content_load_test.jmx -l result.jtl -e -o report/

# JVM 프로파일링
jvisualvm 또는 jconsole
```

### 7.2 보안 인수 조건

🟢 **[AC-SEC-001]** 전자정부 보안 기준 충족
- [ ] XSS 방지: HTML Sanitizer 적용
- [ ] SQL Injection 방지: MyBatis #{} 바인딩
- [ ] CSRF 방지: Spring Security 토큰
- [ ] 파일 업로드 검증: 확장자, MIME Type, 크기
- [ ] 게시판별 접근 권한: RBAC
- [ ] 입력 검증: @Valid 어노테이션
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
- [ ] 이미지 대체 텍스트: alt 속성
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
- [ ] PostgreSQL 15+ / Tibero 7

---

## 8. Edge Cases & Error Scenarios (엣지 케이스 및 에러 시나리오)

### 8.1 엣지 케이스

| 시나리오 | 테스트 방법 | 기대 결과 |
|----------|-------------|-----------|
| 빈 입력 | 제목, 내용 빈 문자열 전달 | 적절한 에러 메시지 (REQUIRED_FIELD) |
| 최대 입력 | 제목 200자, 내용 64KB 입력 | 정상 처리 또는 길이 제한 (TOO_LONG) |
| 특수 문자 | SQL Injection 시도 (`' OR '1'='1`) | 거부 및 로그 기록 (INVALID_INPUT) |
| XSS 시도 | `<script>alert('XSS')</script>` 입력 | 스크립트 태그 제거 또는 이스케이프 |
| 동시 업로드 | 6개 파일 동시 업로드 | TOO_MANY_FILES 에러 (최대 5개) |
| 대용량 파일 | 150MB 파일 업로드 | FILE_TOO_LARGE 에러 (최대 100MB) |
| 하위 메뉴 있는 메뉴 삭제 | 메뉴 삭제 시도 | HAS_CHILD_MENU 에러 |
| 게시글 있는 게시판 삭제 | 게시판 삭제 시도 | HAS_POSTS 에러 |
| 권한 없는 사용자 게시글 수정 | 다른 사용자 게시글 수정 시도 | FORBIDDEN 에러 |
| 금지 파일 확장자 | .exe, .sh, .bat 파일 업로드 | INVALID_FILE_TYPE 에러 |
| MIME Type 불일치 | PNG를 .exe로 변경해서 업로드 | MIME_TYPE_MISMATCH 에러 |

### 8.2 에러 시나리오

| 에러 타입 | HTTP 상태 | 에러 코드 | 에러 메시지 |
|-----------|-----------|-----------|-------------|
| 필수 입력 누락 | 400 | REQUIRED_FIELD | 필수 입력값이 누락되었습니다 |
| 잘못된 입력 | 400 | INVALID_INPUT | 입력값이 올바르지 않습니다 |
| 메뉴 ID 중복 | 400 | DUPLICATE_MENU_ID | 이미 존재하는 메뉴 ID입니다 |
| 게시판 ID 중복 | 400 | DUPLICATE_BBS_ID | 이미 존재하는 게시판 ID입니다 |
| 하위 메뉴 존재 | 400 | HAS_CHILD_MENU | 하위 메뉴가 있어 삭제할 수 없습니다 |
| 게시글 존재 | 400 | HAS_POSTS | 게시글이 있어 삭제할 수 없습니다 |
| 파일 크기 초과 | 400 | FILE_TOO_LARGE | 파일 크기가 제한을 초과했습니다 |
| 파일 개수 초과 | 400 | TOO_MANY_FILES | 파일 개수가 제한을 초과했습니다 |
| 잘못된 파일 형식 | 400 | INVALID_FILE_TYPE | 허용되지 않는 파일 형식입니다 |
| MIME Type 불일치 | 400 | MIME_TYPE_MISMATCH | 파일 형식이 일치하지 않습니다 |
| 인증 실패 | 401 | UNAUTHORIZED | 인증이 필요합니다 |
| 권한 없음 | 403 | FORBIDDEN | 접근 권한이 없습니다 |
| 리소스 없음 | 404 | NOT_FOUND | 리소스를 찾을 수 없습니다 |
| 충돌 | 409 | CONFLICT | 리소스 충돌이 발생했습니다 |
| 서버 에러 | 500 | INTERNAL_ERROR | 서버 에러가 발생했습니다 |

### 8.3 에러 응답 형식

```json
{
  "error": "ERROR_CODE",
  "message": "사용자에게 표시할 메시지",
  "details": {
    "field": "menuNm",
    "rejectedValue": "existing_name"
  },
  "timestamp": "2026-01-27T10:00:00Z",
  "path": "/api/v1/menu/insertMenu.do"
}
```

---

## 9. Regression Testing (회귀 테스트)

### 9.1 회귀 테스트 목록

기존 기능이 새로운 변경으로 인해 망가지지 않았는지 확인:

| 기능 | 테스트 케이스 | 우선순위 |
|------|-------------|----------|
| 메뉴 CRUD | 정상 입력 → 정상 출력 | High |
| 메뉴 순서 변경 | 드래그앤드롭 → 순서 변경 | High |
| 게시판 CRUD | 정상 입력 → 정상 출력 | High |
| 게시글 목록 조회 | 페이징, 검색 | High |
| 게시글 작성 | 파일 첨부 → 저장 | High |
| 파일 업로드/다운로드 | 업로드 → 다운로드 | High |
| 댓글 CRUD | 댓글 작성 → 답글 | Medium |
| 권한 검증 | 무단 접속 → 401/403 | High |
| XSS 방지 | 스크립트 입력 → 필터링 | High |
| 메뉴 트리 캐시 | 메뉴 수정 → 캐시 삭제 | Medium |

### 9.2 스모크 테스트

```gherkin
Feature: Smoke Tests
  Scenario: 기본 콘텐츠 기능 확인
    Given 시스템이 정상적으로 시작되면
    When 메뉴, 게시판, 게시글 API를 호출하면
    Then 정상적인 응답을 받는다

  Scenario: 파일 업로드 기본 확인
    Given 파일 업로드 가능 상태
    When PDF 파일 업로드
    Then ATCH_FILE_ID 반환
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

1. **시나리오 A: 관리자 메뉴 등록**
   - **Given**: 관리자로 로그인한 상태
   - **When**: 메뉴관리 페이지 접속 → 새 메뉴 등록 → 정보 입력 → 저장
   - **Then**: 메뉴 트리에 새 메뉴가 표시되고 홈페이지에 반영

2. **시나리오 B: 관리자 게시판 생성**
   - **Given**: 관리자로 로그인한 상태
   - **When**: 게시판관리 페이지 → 새 게시판 → 유형 선택 → 설정 → 저장
   - **Then**: 게시판 목록에 추가되고 메뉴에 연결 가능

3. **시나리오 C: 사용자 게시글 작성**
   - **Given**: 사용자로 로그인한 상태
   - **When**: 게시판 접속 → 글쓰기 → 제목/내용 입력 → 파일 첨부 → 저장
   - **Then**: 게시글 목록에 새 글 표시

4. **시나리오 D: 파일 업로드/다운로드**
   - **Given**: 게시글 작성 페이지
   - **When**: 파일 선택 → 업로드 → 게시글 저장 → 상세 조회 → 다운로드
   - **Then**: 파일이 정상 업로드/다운로드

5. **시나리오 E: 댓글 작성**
   - **Given**: 게시글 상세 페이지
   - **When**: 댓글 입력 → 저장 → 답글 작성
   - **Then**: 댓글과 답글이 표시

6. **시나리오 F: 권한 기반 접근 제어**
   - **Given**: 관리자 전용 게시판
   - **When**: 일반 사용자 접속
   - **Then**: 403 Forbidden 또는 접근 거부 메시지

### 10.2 UAT 체크리스트

사용자 관점에서의 확인 항목:

| 항목 | 확인 내용 | 통과 |
|------|-----------|------|
| UI/UX | 사용하기 쉬운가? | ☐ |
| 메뉴 관리 | 드래그앤드롭이 직관적인가? | ☐ |
| 게시판 관리 | 유형별 설정이 명확한가? | ☐ |
| 에디터 | Rich Text 편집이 원활한가? | ☐ |
| 파일 업로드 | 진행률 표시, 오류 처리가 적절한가? | ☐ |
| 검색 | 검색 결과가 정확한가? | ☐ |
| 페이징 | 페이지 이동이 원활한가? | ☐ |
| 반응형 | 모바일에서도 정상 동작하는가? | ☐ |
| 성능 | 로딩 속도가 충분히 빠른가? | ☐ |
| 안정성 | 에러 없이 동작하는가? | ☐ |

### 10.3 UAT 실행 계획

| 단계 | 기간 | 참여자 | 환경 |
|------|------|--------|------|
| Alpha 테스트 | 1주 | 내부 QA | 개발 환경 |
| Beta 테스트 | 1주 | 교직원 5명 | 스테이징 환경 |
| UAT 본 테스트 | 3일 | 교사, 행정가 | 스테이징 환경 |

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
- [ ] 모든 AC-101 ~ AC-124 시나리오 통과
- [ ] 단위 테스트 커버리지 >= 80%
- [ ] 통합 테스트 통과
- [ ] E2E 테스트 주요 시나리오 통과

**품질 완료**
- [ ] 린트 경고 0개
- [ ] TypeScript strict 모드 통과
- [ ] 보안 검토 통과 (OWASP Top 10)
- [ ] 성능 기준 충족 (메뉴 < 200ms, 게시글 < 300ms)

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
