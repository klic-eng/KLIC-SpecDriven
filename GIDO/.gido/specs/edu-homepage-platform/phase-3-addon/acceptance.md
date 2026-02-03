# Phase 3: 부가 기능 시스템 - 인수 조건

---
spec_id: "edu-homepage-platform/phase-3-addon"
phase: "acceptance"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 인수 조건 테이블
acceptance:
  # 팝업 관리 관련
  - { id: AC-301, reqs: [G-SFR-PP-001, G-SFR-PP-002, G-SFR-PP-003, G-SFR-PP-004, G-INR-001], test: "PopupServiceTest.java", status: pending }
  - { id: AC-302, reqs: [G-SFR-PP-005, G-SFR-PP-006, G-SFR-PP-007], test: "PopupDisplayTest.java", status: pending }
  - { id: AC-303, reqs: [G-SFR-PP-008], test: "PopupHideTest.java", status: pending }
  # 배너 관리 관련
  - { id: AC-304, reqs: [G-SFR-BN-001, G-SFR-BN-002, G-SFR-BN-003, G-SFR-BN-004, G-INR-002], test: "BannerServiceTest.java", status: pending }
  - { id: AC-305, reqs: [G-SFR-BN-005, G-SFR-BN-006, G-SFR-BN-007], test: "BannerSliderTest.java", status: pending }
  # 위젯 관리 관련
  - { id: AC-306, reqs: [G-SFR-WG-001, G-SFR-WG-002, G-SFR-WG-003, G-SFR-WG-004, G-INR-003], test: "WidgetServiceTest.java", status: pending }
  - { id: AC-307, reqs: [G-SFR-WG-005, G-SFR-WG-006, G-SFR-WG-007, G-SFR-WG-008, G-SFR-WG-009, G-SFR-WG-010], test: "WidgetRenderTest.java", status: pending }
  # 통계 관련
  - { id: AC-308, reqs: [G-SFR-ST-001, G-SFR-ST-002, G-SFR-ST-003, G-SFR-ST-004, G-SFR-ST-005, G-SFR-ST-006, G-INR-004], test: "StatisticsServiceTest.java", status: pending }
  # 보안 관련
  - { id: AC-309, reqs: [G-SER-001], test: "PopupAccessControlTest.java", status: pending }
  - { id: AC-310, reqs: [G-SER-003], test: "PopupXssProtectionTest.java", status: pending }
  # Frontend 관련
  - { id: AC-311, reqs: [G-INR-005], test: "PopupManagement.spec.ts", status: pending }
  - { id: AC-312, reqs: [G-INR-005], test: "BannerManagement.spec.ts", status: pending }
  - { id: AC-313, reqs: [G-INR-006], test: "WidgetManagement.spec.ts", status: pending }
  - { id: AC-314, reqs: [G-INR-007], test: "Dashboard.spec.ts", status: pending }
  # 통합 테스트
  - { id: AC-315, reqs: [G-COR-CONST-001], test: "AddonIntegrationTest.java", status: pending }
  - { id: AC-316, reqs: [], test: "e2e/addon.spec.ts", status: pending }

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
    banner_transition: smooth
  security:
    input_validation: true
    xss_protection: true
    admin_only_management: true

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
| 팝업 API 응답 시간 | < 300ms (p95) | JMeter 부하 테스트 |
| 배너 API 응답 시간 | < 300ms (p95) | JMeter 부하 테스트 |
| 배너 슬라이드 전환 | 부드러운 애니메이션 | 실제 브라우저 테스트 |
| 통계 API 응답 시간 | < 1s (p95) | JMeter 부하 테스트 |
| 메모리 사용량 | < 512MB | 프로파일링 |

### 1.3 보안 기준

| 기준 | 검증 방법 |
|------|-----------|
| 관리자만 팝업/배너/위젯 관리 | RBAC 테스트 케이스 |
| 팝업/배너 내용 XSS 방지 | HTML Sanitize 테스트 |
| 파일 업로드 검증 | 확장자, MIME Type 테스트 |

---

## 2. Acceptance Test Scenarios (인수 테스트 시나리오)

### AC-301: 팝업 CRUD

**Requirement Reference**: G-SFR-PP-001~004, G-INR-001

```gherkin
Feature: 팝업 CRUD
  As a 관리자
  I want to 팝업을 등록/조회/수정/삭제
  So that 팝업 관리

  Scenario: 팝업 목록 조회
    Given 관리자 권한으로 로그인
    When GET /api/v1/popup/selectPopupList.do 요청하면
    Then 200 OK 응답
    And 팝업 목록이 반환되어야 한다
    And 다음 필드가 포함되어야 한다:
      | POPUP_ID | POPUP_TTL | STRT_DT | END_DT | USE_AT |

  Scenario: 팝업 등록
    Given 관리자 권한으로 로그인
    When POST /api/v1/popup/insertPopup.do
      | popupTtl | 중요 공지사항 |
      | popupCn | <p>내용입니다</p> |
      | popupWidth | 500 |
      | popupHeight | 400 |
      | leftPstn | 100 |
      | topPstn | 100 |
      | strtDt | 2026-01-27T00:00:00 |
      | endDt | 2026-12-31T23:59:59 |
      | popupOrdr | 1 |
      | useAt | Y |
    Then 201 Created 응답
    And DB에 팝업이 생성되어야 한다
    And POPUP_ID가 자동 생성되어야 한다

  Scenario: 팝업 수정
    Given 기존 팝업 ID "POPUP20260127001"
    When PUT /api/v1/popup/updatePopup.do
      | popupId | POPUP20260127001 |
      | popupTtl | 수정된 제목 |
    Then 200 OK 응답
    And POPUP_TTL이 "수정된 제목"으로 변경되어야 한다

  Scenario: 팝업 삭제
    Given 기존 팝업 ID "POPUP20260127001"
    When DELETE /api/v1/popup/deletePopup.do?popupId=POPUP20260127001
    Then 200 OK 응답
    And DB에서 팝업이 삭제되어야 한다
```

---

### AC-302: 팝업 노출 제어

**Requirement Reference**: G-SFR-PP-005, G-SFR-PP-006, G-SFR-PP-007

```gherkin
Feature: 팝업 노출 제어
  As a 시스템
  I want to 팝업 노출 기간/위치/크기를 제어
  So that 팝업 표시 관리

  Scenario: 기간 내 팝업 노출
    Given 팝업 설정
      | strtDt | 2026-01-27T00:00:00 |
      | endDt | 2026-12-31T23:59:59 |
      | useAt | Y |
    And 현재 시간이 2026-06-01인 경우
    When GET /api/v1/popup/selectActivePopup.do 요청하면
    Then 해당 팝업이 목록에 포함되어야 한다

  Scenario: 기간 시작 전 팝업 미노출
    Given 팝업 설정
      | strtDt | 2026-02-01T00:00:00 |
      | endDt | 2026-12-31T23:59:59 |
      | useAt | Y |
    And 현재 시간이 2026-01-27인 경우
    When GET /api/v1/popup/selectActivePopup.do 요청하면
    Then 해당 팝업이 목록에서 제외되어야 한다

  Scenario: 기간 종료 후 팝업 미노출
    Given 팝업 설정
      | strtDt | 2026-01-01T00:00:00 |
      | endDt | 2026-01-26T23:59:59 |
      | useAt | Y |
    And 현재 시간이 2026-01-27인 경우
    When GET /api/v1/popup/selectActivePopup.do 요청하면
    Then 해당 팝업이 목록에서 제외되어야 한다

  Scenario: 사용 중지 팝업 미노출
    Given 팝업 설정
      | strtDt | 2026-01-01T00:00:00 |
      | endDt | 2026-12-31T23:59:59 |
      | useAt | N |
    When GET /api/v1/popup/selectActivePopup.do 요청하면
    Then 해당 팝업이 목록에서 제외되어야 한다

  Scenario: 팝업 위치 설정
    Given 팝업 설정
      | leftPstn | 200 |
      | topPstn | 150 |
      | popupWidth | 500 |
      | popupHeight | 400 |
    When 프론트엔드에서 팝업 렌더링
    Then 팝업이 지정된 위치에 표시되어야 한다
    And left: 200px, top: 150px 위치에 표시되어야 한다
    And 크기가 500x400이어야 한다

  Scenario: 화면 중앙 정렬
    Given 팝업 설정에서 중앙 정렬 선택
    When 프론트엔드에서 팝업 렌더링
    Then 팝업이 화면 중앙에 표시되어야 한다
```

---

### AC-303: 오늘 하루 보지 않기

**Requirement Reference**: G-SFR-PP-008

```gherkin
Feature: 오늘 하루 보지 않기
  As a 사용자
  I want to "오늘 하루 보지 않기" 체크
  So that 팝업 반복 노출 방지

  Scenario: 비로그인 사용자 숨김 (쿠키)
    Given 팝업 ID "POPUP001" 표시 중
    And 사용자가 비로그인 상태
    When "오늘 하루 보지 않기" 체크박스 체크
    Then 쿠키에 POPUP001 저장되어야 한다
    And 만료 시간이 자정까지 설정되어야 한다
    And 페이지 새로고침 시 해당 팝업 표시되지 않아야 한다

  Scenario: 로그인 사용자 숨김 (서버 저장)
    Given 팝업 ID "POPUP001" 표시 중
    And 사용자가 로그인 상태 (mberId: "user001")
    When "오늘 하루 보지 않기" 체크박스 체크
    Then POST /api/v1/popup/hidePopup.do
      | popupId | POPUP001 |
    Then 200 OK 응답
    And 사용자별 숨김 정보가 저장되어야 한다
    And 페이지 새로고침 시 해당 팝업 표시되지 않아야 한다

  Scenario: 다음 날 팝업 재노출
    Given 전날 팝업을 "오늘 하루 보지 않기"로 숨김
    And 다음 날 자정이 지난 상태
    When 메인 페이지 접속
    Then 전날 숨긴 팝업이 다시 표시되어야 한다

  Scenario: 다른 팝업은 정상 표시
    Given 2개의 팝업 "POPUP001", "POPUP002" 표시 중
    And "POPUP001"을 "오늘 하루 보지 않기"로 숨김
    When 페이지 새로고침
    Then "POPUP001"은 표시되지 않아야 한다
    And "POPUP002"는 정상 표시되어야 한다
```

---

### AC-304: 배너 CRUD

**Requirement Reference**: G-SFR-BN-001~004, G-INR-002

```gherkin
Feature: 배너 CRUD
  As a 관리자
  I want to 배너를 등록/조회/수정/삭제
  So that 배너 관리

  Scenario: 배너 목록 조회
    Given 관리자 권한으로 로그인
    When GET /api/v1/banner/selectBannerList.do 요청하면
    Then 200 OK 응답
    And 배너 목록이 반환되어야 한다

  Scenario: 배너 등록 (이미지 포함)
    Given 관리자 권한으로 로그인
    And 배너 이미지 파일 "banner.jpg" 준비
    When POST /api/v1/banner/insertBanner.do (Multipart)
      | bannerNm | 메인 배너 |
      | bannerTy | MAIN |
      | bannerImg | banner.jpg |
      | linkUrl | /notice |
      | linkTy | _self |
      | strtDt | 2026-01-27T00:00:00 |
      | endDt | 2026-12-31T23:59:59 |
      | bannerOrdr | 1 |
      | useAt | Y |
    Then 201 Created 응답
    And DB에 배너가 생성되어야 한다
    And 이미지 파일이 저장되어야 한다
    And BANNER_IMG에 파일 경로가 저장되어야 한다

  Scenario: 배너 수정
    Given 기존 배너 ID "BANNER001"
    And 새 배너 이미지 "new-banner.jpg" 준비
    When PUT /api/v1/banner/updateBanner.do (Multipart)
      | bannerId | BANNER001 |
      | bannerNm | 수정된 배너명 |
      | bannerImg | new-banner.jpg |
    Then 200 OK 응답
    And BANNER_NM이 "수정된 배너명"으로 변경되어야 한다
    And 기존 이미지가 삭제되어야 한다
    And 새 이미지가 저장되어야 한다

  Scenario: 배너 삭제
    Given 기존 배너 ID "BANNER001"
    When DELETE /api/v1/banner/deleteBanner.do?bannerId=BANNER001
    Then 200 OK 응답
    And DB에서 배너가 삭제되어야 한다
    And 연결된 이미지 파일이 삭제되어야 한다
```

---

### AC-305: 배너 슬라이드

**Requirement Reference**: G-SFR-BN-005, G-SFR-BN-006, G-SFR-BN-007

```gherkin
Feature: 배너 슬라이드
  As a 사용자
  I want to 배너 슬라이드를 보고 상호작용
  So that 여러 배너 조회

  Scenario: 배너 순서대로 표시
    Given 3개의 배너 등록
      | BANNER001 | 순서 1 |
      | BANNER002 | 순서 2 |
      | BANNER003 | 순서 3 |
    When GET /api/v1/banner/selectActiveBanner.do?bannerTy=MAIN
    Then 200 OK 응답
    And 배너가 순서대로 반환되어야 한다
    And 프론트엔드에서 순서대로 표시되어야 한다

  Scenario: 배너 클릭 시 링크 이동
    Given 배너 설정
      | linkUrl | /notice |
      | linkTy | _self |
    When 사용자가 배너 클릭
    Then /notice 페이지로 이동해야 한다
    And 같은 탭에서 열려야 한다

  Scenario: 배너 클릭 시 새 창 이동
    Given 배너 설정
      | linkUrl | https://external-site.com |
      | linkTy | _blank |
    When 사용자가 배너 클릭
    Then https://external-site.com가 새 탭에서 열려야 한다

  Scenario: 자동 슬라이드
    Given 3개의 배너 표시 중
    And 자동 슬라이드 간격 5초 설정
    When 사용자가 페이지 로드
    Then 5초마다 다음 배너로 자동 전환되어야 한다

  Scenario: 마우스 오버 시 일시정지
    Given 자동 슬라이드 중인 배너
    When 사용자가 배너 영역에 마우스 오버
    Then 자동 슬라이드가 일시정지되어야 한다
    When 사용자가 마우스 아웃
    Then 자동 슬라이드가 재개되어야 한다

  Scenario: 수동 전환
    Given 배너 슬라이더 표시 중
    When "다음" 버튼 클릭
    Then 다음 배너로 전환되어야 한다
    When "이전" 버튼 클릭
    Then 이전 배너로 전환되어야 한다
```

---

### AC-306: 위젯 CRUD

**Requirement Reference**: G-SFR-WG-001~004, G-INR-003

```gherkin
Feature: 위젯 CRUD
  As a 관리자
  I want to 위젯을 등록/조회/수정/삭제
  So that 위젯 관리

  Scenario: 위젯 목록 조회
    Given 관리자 권한으로 로그인
    When GET /api/v1/widget/selectWidgetList.do 요청하면
    Then 200 OK 응답
    And 위젯 목록이 반환되어야 한다

  Scenario: 위젯 등록
    Given 관리자 권한으로 로그인
    When POST /api/v1/widget/insertWidget.do
      | widgetNm | 공지사항 위젯 |
      | widgetTyCode | NOTICE |
      | widgetSize | MEDIUM |
      | areaPstn | MAIN_TOP |
      | useAt | Y |
    Then 201 Created 응답
    And DB에 위젯이 생성되어야 한다

  Scenario: 위젯 수정
    Given 기존 위젯 ID "WIDGET001"
    When PUT /api/v1/widget/updateWidget.do
      | widgetId | WIDGET001 |
      | widgetNm | 수정된 위젯명 |
    Then 200 OK 응답
    And WIDGET_NM이 "수정된 위젯명"으로 변경되어야 한다

  Scenario: 위젯 삭제
    Given 기존 위젯 ID "WIDGET001"
    When DELETE /api/v1/widget/deleteWidget.do?widgetId=WIDGET001
    Then 200 OK 응답
    And DB에서 위젯이 삭제되어야 한다
```

---

### AC-307: 위젯 렌더링

**Requirement Reference**: G-SFR-WG-005~010

```gherkin
Feature: 위젯 렌더링
  As a 사용자
  I want to 메인 페이지에서 위젯 내용 확인
  So that 핵심 정보 빠른 조회

  Scenario: 위젯 위치 설정
    Given 위젯 설정
      | widgetTyCode | NOTICE |
      | areaPstn | MAIN_TOP_LEFT |
    When 메인 페이지 접속
    Then 위젯이 지정된 위치에 렌더링되어야 한다
    And 영역 왼쪽 상단에 표시되어야 한다

  Scenario: 위젯 크기 설정
    Given 위젯 설정
      | widgetTyCode | NOTICE |
      | widgetSize | MEDIUM | 4x2 그리드 |
    When 메인 페이지 접속
    Then 위젯이 4x2 그리드 크기로 표시되어야 한다

  Scenario: 공지사항 위젯
    Given 공지사항 위젯 설정
      | bbsId | NOTICE |
      | limit | 5 |
    When GET /api/v1/widget/NOTICE/data.do?widgetId=WIDGET001
    Then 200 OK 응답
    And 최신 5개 공지사항이 반환되어야 한다
      | 제목1 | 2026-01-27 |
      | 제목2 | 2026-01-26 |
      | 제목3 | 2026-01-25 |
      | 제목4 | 2026-01-24 |
      | 제목5 | 2026-01-23 |
    And 위젯에 목록 형태로 표시되어야 한다

  Scenario: 일정 위젯
    Given 일정 위젯 설정
    When GET /api/v1/widget/SCHEDULE/data.do?widgetId=WIDGET002
    Then 200 OK 응답
    And 이번 달 일정이 반환되어야 한다
    And 위젯에 월간 캘린더 형태로 표시되어야 한다

  Scenario: 급식 위젯
    Given 급식 위젯 설정
    When GET /api/v1/widget/MEAL/data.do?widgetId=WIDGET003
    Then 200 OK 응답
    And 오늘 급식 정보가 반환되어야 한다
      | 조식 | 밥, 국, 반찬1, 반찬2, 김치 |
      | 중식 | 밥, 국, 반찬1, 반찬2, 김치 |
      | 석식 | 밥, 국, 반찬1, 반찬2, 김치 |
    And 위젯에 카드 형태로 표시되어야 한다

  Scenario: 갤러리 위젯
    Given 갤러리 위젯 설정
      | limit | 6 |
    When GET /api/v1/widget/GALLERY/data.do?widgetId=WIDGET004
    Then 200 OK 응답
    And 최신 6개 사진이 반환되어야 한다
    And 위젯에 그리드 형태로 표시되어야 한다
    And 사진 클릭 시 라이트박스 표시되어야 한다
```

---

### AC-308: 통계 대시보드

**Requirement Reference**: G-SFR-ST-001~006, G-INR-004

```gherkin
Feature: 통계 대시보드
  As a 관리자
  I want to 방문자/게시글/회원 통계를 확인
  So that 사이트 현황 파악

  Scenario: 방문자 통계 조회
    Given 관리자 권한으로 로그인
    When GET /api/v1/statistics/selectVisitorStats.do
      | startDt | 2026-01-01 |
      | endDt | 2026-01-27 |
    Then 200 OK 응답
    And 다음 정보가 반환되어야 한다:
      | totalVisit | 15000 |
      | uniqueVisit | 8000 |
      | pageView | 45000 |
    And 기간별 일별 방문자 데이터가 포함되어야 한다

  Scenario: 일별 방문자 그래프
    Given GET /api/v1/statistics/selectDailyVisitor.do
      | startDt | 2026-01-01 |
      | endDt | 2026-01-27 |
    Then 200 OK 응답
    And 차트 데이터가 반환되어야 한다
      | date | value |
      | 2026-01-01 | 500 |
      | 2026-01-02 | 550 |
      | ...
      | 2026-01-27 | 600 |
    And 프론트엔드에서 선 그래프로 표시되어야 한다

  Scenario: 게시글 통계 조회
    Given 관리자 권한으로 로그인
    When GET /api/v1/statistics/selectPostStats.do
      | startDt | 2026-01-01 |
      | endDt | 2026-01-27 |
    Then 200 OK 응답
    And 기간 내 게시글 등록 수가 반환되어야 한다
    And 게시판별 게시글 수가 포함되어야 한다

  Scenario: 회원 통계 조회
    Given 관리자 권한으로 로그인
    When GET /api/v1/statistics/selectMemberStats.do
      | startDt | 2026-01-01 |
      | endDt | 2026-01-27 |
    Then 200 OK 응답
    And 기간 내 신규 회원 수가 반환되어야 한다
    And 일별 가입 회원 추이가 포함되어야 한다

  Scenario: 페이지 랭킹
    Given 관리자 권한으로 로그인
    When GET /api/v1/statistics/selectPageRanking.do
      | startDt | 2026-01-01 |
      | endDt | 2026-01-27 |
      | limit | 10 |
    Then 200 OK 응답
    And 방문자 TOP 10 페이지가 반환되어야 한다
      | 순위 | URL | 방문자 수 |
      | 1 | /main | 5000 |
      | 2 | /notice | 3000 |
      | ... | ... | ... |

  Scenario: 접속 기기 통계
    Given 관리자 권한으로 로그인
    When GET /api/v1/statistics/selectDeviceStats.do
      | startDt | 2026-01-01 |
      | endDt | 2026-01-27 |
    Then 200 OK 응답
    And 기기별 비율이 반환되어야 한다
      | pc | 60% |
      | mobile | 35% |
      | tablet | 5% |
    And 프론트엔드에서 파이 차트로 표시되어야 한다
```

---

### AC-309: 관리자 권한 검증

**Requirement Reference**: G-SER-001

```gherkin
Feature: 관리자 권한 검증
  As a 시스템
  I want to 팝업/배너/위젯 관리는 관리자만 가능
  So that 무단 변경 방지

  Scenario: 비로그인 사용자 접근
    Given 비로그인 상태
    When GET /api/v1/popup/selectPopupList.do
    Then 401 Unauthorized 응답

  Scenario: 일반 사용자 접근
    Given ROLE_USER 권한으로 로그인
    When GET /api/v1/popup/selectPopupList.do
    Then 403 Forbidden 응답

  Scenario: 관리자 접근
    Given ROLE_ADMIN 권한으로 로그인
    When GET /api/v1/popup/selectPopupList.do
    Then 200 OK 응답
```

---

### AC-310: 팝업 XSS 방지

**Requirement Reference**: G-SER-003

```gherkin
Feature: 팝업 XSS 방지
  As a 시스템
  I want to 팝업 내용의 XSS 공격 방지
  So that 사용자 보호

  Scenario: 스크립트 태그 필터링
    Given 관리자가 팝업 등록 시
      | popupCn | <script>alert('XSS')</script> |
    When POST /api/v1/popup/insertPopup.do
    Then 스크립트 태그가 제거되어야 한다
    Or 스크립트 태그가 이스케이프되어야 한다

  Scenario: 이벤트 핸들러 필터링
    Given 관리자가 팝업 등록 시
      | popupCn | <img src=x onerror=alert('XSS')> |
    When POST /api/v1/popup/insertPopup.do
    Then onerror 속성이 제거되어야 한다

  Scenario: 안전한 HTML 유지
    Given 관리자가 팝업 등록 시
      | popupCn | <p><strong>중요공지</strong></p> |
    When POST /api/v1/popup/insertPopup.do
    Then <p>, <strong> 태그가 유지되어야 한다
```

---

### AC-311: 팝업 관리 UI

**Requirement Reference**: G-INR-005

```gherkin
Feature: 팝업 관리 UI
  As a 관리자
  I want to 팝업 관리 화면에서 팝업 CRUD
  So that 직관적인 팝업 관리

  Scenario: 팝업 목록 표시
    Given 관리자로 로그인한 상태
    When 팝업관리 페이지 접근
    Then 팝업 목록 테이블이 표시되어야 한다
      | ID | 제목 | 노출 기간 | 크기 | 순서 | 사용여부 | 관리 |
    And "새 팝업" 버튼 표시

  Scenario: 팝업 등록 폼
    Given 팝업관리 페이지
    When "새 팝업" 버튼 클릭
    Then 다음 필드를 가진 폼이 표시되어야 한다:
      | 팝업 제목 (필수)        |
      | 팝업 내용 (WYSIWYG)    |
      | 너비 (px, 필수)        |
      | 높이 (px, 필수)        |
      | 왼쪽 위치 (px, 필수)    |
      | 위쪽 위치 (px, 필수)    |
      | 시작일시 (필수)        |
      | 종료일시 (필수)        |
      | 표시 순서 (필수)       |
      | 사용 여부 (체크박스)    |

  Scenario: 팝업 미리보기
    Given 팝업 등록 폼
    And 모든 필드 입력 완료
    When "미리보기" 버튼 클릭
    Then 실제 팝업 모양으로 미리보기 표시되어야 한다
    And 지정한 위치와 크기로 표시되어야 한다
```

---

### AC-315: 백엔드 통합 테스트

**Requirement Reference**: G-COR-CONST-001

```gherkin
Feature: 부가 기능 통합 테스트
  As a 시스템
  I want to 전체 부가 기능 플로우 검증
  So that 시스템 정상 동작 확인

  Scenario: 팝업 등록 → 노출 → 숨김 플로우
    Given 관리자 로그인
    When 팝업 등록 (기간: 오늘~내일)
    And 사용자로 로그아웃
    And 메인 페이지 접속
    Then 팝업이 표시되어야 한다
    When "오늘 하루 보지 않기" 체크
    Then 페이지 새로고침 시 팝업 미표시

  Scenario: 배너 등록 → 슬라이드 플로우
    Given 관리자 로그인
    When 배너 3개 등록 (같은 위치, 순서 다름)
    And 메인 페이지 접속
    Then 배너 슬라이더 표시되어야 한다
    And 5초마다 자동 전환되어야 한다

  Scenario: 위젯 등록 → 데이터 연동 플로우
    Given 관리자 로그인
    When 공지사항 위젯 등록 (게시판: NOTICE, 개수: 5)
    And 메인 페이지 접속
    Then 위젯이 표시되어야 한다
    And 최신 5개 공지사항이 표시되어야 한다
```

---

### AC-316: E2E 테스트

**Requirement Reference**: -

```gherkin
Feature: E2E 테스트
  As a QA
  I want to 전체 사용자 시나리오 검증
  So that 실제 사용 환경 확인

  Scenario: 관리자 팝업 관리 시나리오
    Given 브라우저에서 관리자 로그인
    When 관리자 메뉴 → 팝업관리 접속
    And "새 팝업" 클릭
    And 정보 입력 (제목, 내용, 크기, 기간)
    And 저장 버튼 클릭
    Then 팝업 목록에 새 팝업 표시
    And 성공 메시지 표시

  Scenario: 사용자 팝업 표시 시나리오
    Given 노출 기간 내 팝업 등록됨
    When 메인 페이지 접속
    Then 팝업이 지정된 위치에 표시
    And 팝업 제목과 내용 표시
    And "오늘 하루 보지 않기" 체크박스 표시
    When "오늘 하루 보지 않기" 체크
    And 페이지 새로고침
    Then 팝업 표시되지 않음

  Scenario: 배너 슬라이드 시나리오
    Given 3개 배너 등록됨
    When 메인 페이지 접속
    Then 첫 번째 배너 표시
    And 5초 후 두 번째 배너로 자동 전환
    When "다음" 버튼 클릭
    Then 세 번째 배너로 전환
    When 배너 클릭
    Then 링크 페이지로 이동

  Scenario: 대시보드 조회 시나리오
    Given 관리자 로그인
    When 대시보드 페이지 접속
    Then 요약 카드 4개 표시
      | 총 방문자 | 순 방문자 | 게시글 수 | 신규 회원 |
    And 차트 영역에 4개 차트 표시
      | 일별 방문자 | 접속 기기 | 일별 게시글 | 일별 회원 |
```

---

## 3. Definition of Done (완료 정의)

### 3.1 기능 완료 기준

- [ ] 모든 인수 테스트 시나리오 통과 (AC-301 ~ AC-316)
- [ ] 단위 테스트 커버리지 80% 이상
- [ ] 통합 테스트 통과
- [ ] E2E 테스트 주요 시나리오 통과

### 3.2 문서화 완료 기준

- [ ] Swagger API 문서 작성
- [ ] API 응답 코드 정의서
- [ ] 데이터베이스 스키마 문서
- [ ] CHANGELOG 업데이트

### 3.3 품질 완료 기준

- [ ] 린트 경고 0개
- [ ] TypeScript strict 모드 통과
- [ ] 보안 검토 완료
- [ ] 코드 리뷰 완료

---

## 4. Verification Methods (검증 방법)

### 4.1 자동화 테스트

```bash
# Backend 단위 테스트
mvn test

# Backend 통합 테스트
mvn verify -Pintegration

# Frontend 단위 테스트
npm test

# E2E 테스트 (Playwright)
npx playwright test
```

### 4.2 수동 검증

| 검증 항목 | 방법 | 담당 |
|----------|------|------|
| 팝업 노출 테스트 | 다양 날짜/시간 설정 후 확인 | QA |
| 배너 슬라이드 테스트 | 여러 브라우저에서 확인 | QA |
| 위젯 렌더링 테스트 | 다양 위젯 표시 확인 | QA |
| 통계 데이터 검증 | 실제 로그와 비교 | QA |

---

## 5. Traceability Matrix (추적 매트릭스)

| AC ID | Requirement ID | Test File | Status |
|-------|----------------|-----------|--------|
| AC-301 | G-SFR-PP-001~004, G-INR-001 | PopupServiceTest.java | Pending |
| AC-302 | G-SFR-PP-005~007 | PopupDisplayTest.java | Pending |
| AC-303 | G-SFR-PP-008 | PopupHideTest.java | Pending |
| AC-304 | G-SFR-BN-001~004, G-INR-002 | BannerServiceTest.java | Pending |
| AC-305 | G-SFR-BN-005~007 | BannerSliderTest.java | Pending |
| AC-306 | G-SFR-WG-001~004, G-INR-003 | WidgetServiceTest.java | Pending |
| AC-307 | G-SFR-WG-005~010 | WidgetRenderTest.java | Pending |
| AC-308 | G-SFR-ST-001~006, G-INR-004 | StatisticsServiceTest.java | Pending |
| AC-309 | G-SER-001 | PopupAccessControlTest.java | Pending |
| AC-310 | G-SER-003 | PopupXssProtectionTest.java | Pending |
| AC-311 | G-INR-005 | PopupManagement.spec.ts | Pending |
| AC-312 | G-INR-005 | BannerManagement.spec.ts | Pending |
| AC-313 | G-INR-006 | WidgetManagement.spec.ts | Pending |
| AC-314 | G-INR-007 | Dashboard.spec.ts | Pending |
| AC-315 | G-COR-CONST-001 | AddonIntegrationTest.java | Pending |
| AC-316 | - | e2e/addon.spec.ts | Pending |
