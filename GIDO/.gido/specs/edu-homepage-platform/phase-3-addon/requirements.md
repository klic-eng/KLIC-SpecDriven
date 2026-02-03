# Phase 3: 부가 기능 시스템

---
spec_id: "edu-homepage-platform/phase-3-addon"
version: "1.0.0"
title: "부가 기능 시스템"
title_en: "Additional Features System"
status: draft
priority: high
tier: Core
created_at: "2026-01-27"
updated_at: "2026-01-27"
parent_spec: "edu-homepage-platform"
phase: 3
duration: "2주"

# 자동화용 요구사항 테이블
requirements:
  functional:
    # 팝업 관리
    - { id: G-SFR-PP-001, tier: Core, priority: SHOULD, status: pending, desc: "팝업 목록 조회" }
    - { id: G-SFR-PP-002, tier: Core, priority: SHOULD, status: pending, desc: "팝업 등록" }
    - { id: G-SFR-PP-003, tier: Core, priority: SHOULD, status: pending, desc: "팝업 수정" }
    - { id: G-SFR-PP-004, tier: Core, priority: SHOULD, status: pending, desc: "팝업 삭제" }
    - { id: G-SFR-PP-005, tier: Core, priority: SHOULD, status: pending, desc: "팝업 노출 기간 설정" }
    - { id: G-SFR-PP-006, tier: Core, priority: SHOULD, status: pending, desc: "팝업 위치 설정" }
    - { id: G-SFR-PP-007, tier: Core, priority: SHOULD, status: pending, desc: "팝업 크기 설정" }
    - { id: G-SFR-PP-008, tier: Core, priority: SHOULD, status: pending, desc: "오늘 하루 보지 않기" }
    # 배너 관리
    - { id: G-SFR-BN-001, tier: Core, priority: SHOULD, status: pending, desc: "배너 목록 조회" }
    - { id: G-SFR-BN-002, tier: Core, priority: SHOULD, status: pending, desc: "배너 등록" }
    - { id: G-SFR-BN-003, tier: Core, priority: SHOULD, status: pending, desc: "배너 수정" }
    - { id: G-SFR-BN-004, tier: Core, priority: SHOULD, status: pending, desc: "배너 삭제" }
    - { id: G-SFR-BN-005, tier: Core, priority: SHOULD, status: pending, desc: "배너 노출 순서" }
    - { id: G-SFR-BN-006, tier: Core, priority: SHOULD, status: pending, desc: "배너 링크 설정" }
    - { id: G-SFR-BN-007, tier: Core, priority: SHOULD, status: pending, desc: "배너 자동 슬라이드" }
    # 위젯 시스템
    - { id: G-SFR-WG-001, tier: Product, priority: MAY, status: pending, desc: "위젯 목록 조회" }
    - { id: G-SFR-WG-002, tier: Product, priority: MAY, status: pending, desc: "위젯 등록" }
    - { id: G-SFR-WG-003, tier: Product, priority: MAY, status: pending, desc: "위젯 수정" }
    - { id: G-SFR-WG-004, tier: Product, priority: MAY, status: pending, desc: "위젯 삭제" }
    - { id: G-SFR-WG-005, tier: Product, priority: MAY, status: pending, desc: "위젯 위치 설정" }
    - { id: G-SFR-WG-006, tier: Product, priority: MAY, status: pending, desc: "위젯 크기 설정" }
    - { id: G-SFR-WG-007, tier: Product, priority: MAY, status: pending, desc: "공지사항 위젯" }
    - { id: G-SFR-WG-008, tier: Product, priority: MAY, status: pending, desc: "일정 위젯" }
    - { id: G-SFR-WG-009, tier: Product, priority: MAY, status: pending, desc: "급식 위젯" }
    - { id: G-SFR-WG-010, tier: Product, priority: MAY, status: pending, desc: "갤러리 위젯" }
    # 통계 대시보드
    - { id: G-SFR-ST-001, tier: Product, priority: MAY, status: pending, desc: "방문자 통계" }
    - { id: G-SFR-ST-002, tier: Product, priority: MAY, status: pending, desc: "게시글 통계" }
    - { id: G-SFR-ST-003, tier: Product, priority: MAY, status: pending, desc: "회원 통계" }
    - { id: G-SFR-ST-004, tier: Product, priority: MAY, status: pending, desc: "일별 방문자 그래프" }
    - { id: G-SFR-ST-005, tier: Product, priority: MAY, status: pending, desc: "페이지별 랭킹" }
    - { id: G-SFR-ST-006, tier: Product, priority: MAY, status: pending, desc: "접속 기기 통계" }
  interface:
    - { id: G-INR-001, tier: Core, priority: SHOULD, status: pending, desc: "팝업관리 REST API" }
    - { id: G-INR-002, tier: Core, priority: SHOULD, status: pending, desc: "배너관리 REST API" }
    - { id: G-INR-003, tier: Product, priority: MAY, status: pending, desc: "위젯 REST API" }
    - { id: G-INR-004, tier: Product, priority: MAY, status: pending, desc: "통계 REST API" }
    - { id: G-INR-005, tier: Core, priority: SHOULD, status: pending, desc: "React 팝업/배너 UI" }
    - { id: G-INR-006, tier: Product, priority: MAY, status: pending, desc: "React 위젯 UI" }
    - { id: G-INR-007, tier: Product, priority: MAY, status: pending, desc: "React 대시보드 UI" }
  data:
    - { id: G-DAR-001, tier: Core, priority: SHOULD, status: pending, desc: "팝업 테이블" }
    - { id: G-DAR-002, tier: Core, priority: SHOULD, status: pending, desc: "배너 테이블" }
    - { id: G-DAR-003, tier: Product, priority: MAY, status: pending, desc: "위젯 테이블" }
    - { id: G-DAR-004, tier: Product, priority: MAY, status: pending, desc: "위젯 설정 테이블" }
    - { id: G-DAR-005, tier: Product, priority: MAY, status: pending, desc: "방문자 로그 테이블" }
    - { id: G-DAR-006, tier: Product, priority: MAY, status: pending, desc: "통계 요약 테이블" }
  security:
    - { id: G-SER-001, tier: Core, priority: SHOULD, status: pending, desc: "관리자만 팝업/배너/위젯 관리" }
    - { id: G-SER-002, tier: Product, priority: MAY, status: pending, desc: "통계 데이터 접근 제어" }
    - { id: G-SER-003, tier: Core, priority: SHOULD, status: pending, desc: "XSS 방지 (팝업/배너 내용)" }
  constitution:
    - { id: G-COR-CONST-001, tier: Core, priority: SHOULD, status: pending, desc: "TDD 준수" }
    - { id: G-COR-CONST-002, tier: Core, priority: SHOULD, status: pending, desc: "시크릿 하드코딩 금지" }

tags: [popup, banner, widget, statistics, phase-3]
estimation:
  complexity: "medium"
  scope: "medium"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/main/java/egovframework/edu/popup/"
  - "src/main/java/egovframework/edu/banner/"
  - "src/main/java/egovframework/edu/widget/"
  - "src/main/java/egovframework/edu/statistics/"
  - "frontend/src/pages/admin/popup/"
  - "frontend/src/pages/admin/banner/"
  - "frontend/src/pages/admin/widget/"
  - "frontend/src/pages/admin/dashboard/"
dependencies:
  - "edu-homepage-platform/phase-1-auth"
  - "edu-homepage-platform/phase-2-content"
legacy_refs:
  - ".specs/legacy/klic-nforu-v3/refined/ap-popup.md"
  - ".specs/legacy/klic-nforu-v3/refined/ap-banner.md"
  - ".specs/legacy/klic-nforu-v3/refined/ap-widget.md"
  - ".specs/legacy/klic-nforu-v3/refined/ap-statistics.md"
---

## 1. 개요

### 1.1 목적

교육기관 홈페이지의 부가 기능 시스템을 구축한다.
- 레거시 KLIC nForU v3.3의 ap-popup, ap-banner 모듈 마이그레이션
- 위젯 기반 메인 페이지 레이아웃
- 관리자를 위한 통계 대시보드

### 1.2 범위

| 모듈 | 레거시 | 신규 | 기능 |
|------|--------|------|------|
| 팝업 | ap-popup | popup-service | 팝업 CRUD, 기간/위치 설정 |
| 배너 | ap-banner | banner-service | 배너 CRUD, 슬라이드, 링크 |
| 위젯 | ap-widget | widget-service | 위젯 CRUD, 위치 설정 |
| 통계 | ap-statistics | statistics-service | 방문자/게시글/회원 통계 |

### 1.3 기술 스택

- **Backend**: eGovFramework 5.0.0 + Spring Boot 3.x
- **Frontend**: React 19 + Recharts (통계 차트)
- **Database**: PostgreSQL 15+ / Tibero 7
- **Scheduler**: Spring Scheduler (팝업/배너 자동 노출)

---

## 2. 기능 요구사항

### 2.1 팝업 관리 (G-SFR-PP-*)

#### 2.1.1 팝업 CRUD

🔵 **[G-SFR-PP-001]** Core
WHEN 관리자가 팝업 관리 페이지에 접근하면
THE SYSTEM **SHOULD** 등록된 팝업 목록을 표시해야 한다

| 필드 | 설명 | 검색 | 정렬 |
|------|------|------|------|
| POPUP_ID | 팝업 ID | - | - |
| POPUP_TTL | 팝업 제목 | ✅ | ✅ |
| STRT_DT | 시작일 | ✅ (범위) | ✅ |
| END_DT | 종료일 | ✅ (범위) | - |
| USE_AT | 사용여부 | ✅ (필터) | - |
| POPUP_ORDR | 순서 | - | ✅ |

🔵 **[G-SFR-PP-002]** Core
WHEN 관리자가 팝업 등록을 요청하면
THE SYSTEM **SHOULD** 다음 정보를 입력받아야 한다

| 필드 | 필수 | 검증 |
|------|------|------|
| POPUP_TTL | ✅ | 2-100자 |
| POPUP_CN | ✅ | HTML |
| POPUP_WIDTH | ✅ | 100-2000px |
| POPUP_HEIGHT | ✅ | 100-2000px |
| LEFT_PSTN | ✅ | 0-5000px |
| TOP_PSTN | ✅ | 0-5000px |
| STRT_DT | ✅ | YYYY-MM-DD HH:mm |
| END_DT | ✅ | YYYY-MM-DD HH:mm |
| POPUP_ORDR | ✅ | 정수 |
| USE_AT | ✅ | Y/N |

🔵 **[G-SFR-PP-003]** Core
WHEN 관리자가 팝업 수정을 요청하면
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-PP-004]** Core
WHEN 관리자가 팝업 삭제를 요청하면
THE SYSTEM **SHOULD** 팝업을 삭제해야 한다

#### 2.1.2 팝업 노출 제어

🔵 **[G-SFR-PP-005]** Core
THE SYSTEM **SHOULD** 팝업 노출 기간을 제어해야 한다
- 시작일시 ~ 종료일시 내에만 표시
- 종료일시 1분 전까지만 노출

🔵 **[G-SFR-PP-006]** Core
THE SYSTEM **SHOULD** 팝업 위치를 설정할 수 있어야 한다
- LEFT_PSTN, TOP_PSTN (px 단위)
- 화면 중앙 정렬 옵션

🔵 **[G-SFR-PP-007]** Core
THE SYSTEM **SHOULD** 팝업 크기를 설정할 수 있어야 한다
- POPUP_WIDTH, POPUP_HEIGHT
- 최소/최대 크기 제한

🔵 **[G-SFR-PP-008]** Core
THE SYSTEM **SHOULD** "오늘 하루 보지 않기" 기능을 제공해야 한다
- 쿠키 또는 로컬 스토리지 저장
- 사용자 ID별 저장 (로그인 시)

---

### 2.2 배너 관리 (G-SFR-BN-*)

#### 2.2.1 배너 CRUD

🔵 **[G-SFR-BN-001]** Core
WHEN 관리자가 배너 관리 페이지에 접근하면
THE SYSTEM **SHOULD** 등록된 배너 목록을 표시해야 한다

| 필드 | 설명 | 검색 | 정렬 |
|------|------|------|------|
| BANNER_ID | 배너 ID | - | - |
| BANNER_NM | 배너명 | ✅ | ✅ |
| BANNER_TY | 배너 위치 | ✅ (필터) | - |
| BANNER_ORDR | 순서 | - | ✅ |
| USE_AT | 사용여부 | ✅ (필터) | - |

🔵 **[G-SFR-BN-002]** Core
WHEN 관리자가 배너 등록을 요청하면
THE SYSTEM **SHOULD** 다음 정보를 입력받아야 한다

| 필드 | 필수 | 검증 |
|------|------|------|
| BANNER_NM | ✅ | 2-100자 |
| BANNER_TY | ✅ | MAIN/SUB/FOOTER |
| BANNER_IMG | ✅ | 이미지 파일 |
| LINK_URL | - | URL 형식 |
| LINK_TY | - | _self/_blank |
| STRT_DT | ✅ | YYYY-MM-DD HH:mm |
| END_DT | ✅ | YYYY-MM-DD HH:mm |
| BANNER_ORDR | ✅ | 정수 |
| USE_AT | ✅ | Y/N |

🔵 **[G-SFR-BN-003]** Core
WHEN 관리자가 배너 수정을 요청하면
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-BN-004]** Core
WHEN 관리자가 배너 삭제를 요청하면
THE SYSTEM **SHOULD** 배너를 삭제해야 한다
- 연결된 이미지 파일도 삭제

#### 2.2.2 배너 표시

🔵 **[G-SFR-BN-005]** Core
THE SYSTEM **SHOULD** 배너 순서대로 표시해야 한다
- BANNER_ORDR 기반 정렬

🔵 **[G-SFR-BN-006]** Core
THE SYSTEM **SHOULD** 배너 클릭 시 링크로 이동해야 한다
- LINK_URL로 이동
- LINK_TY에 따라 _self 또는 _blank

🔵 **[G-SFR-BN-007]** Core
THE SYSTEM **SHOULD** 배너 자동 슬라이드를 제공할 수 있어야 한다
- 3~10초 간격 설정
- 일시정지/재생 버튼

---

### 2.3 위젯 시스템 (G-SFR-WG-*)

#### 2.3.1 위젯 CRUD

🟡 **[G-SFR-WG-001]** Product
WHEN 관리자가 위젯 관리 페이지에 접근하면
THE SYSTEM **MAY** 위젯 목록을 표시해야 한다

| 필드 | 설명 |
|------|------|
| WIDGET_ID | 위젯 ID |
| WIDGET_NM | 위젯명 |
| WIDGET_TY_CODE | 위젯 유형 |
| WIDGET_SIZE | 위젯 크기 |
| USE_AT | 사용여부 |

🟡 **[G-SFR-WG-002]** Product
WHEN 관리자가 위젯 등록을 요청하면
THE SYSTEM **MAY** 다음 정보를 입력받아야 한다

| 필드 | 필수 | 검증 |
|------|------|------|
| WIDGET_NM | ✅ | 2-50자 |
| WIDGET_TY_CODE | ✅ | NOTICE/SCHEDULE/MEAL/GALLERY |
| WIDGET_SIZE | ✅ | SMALL/MEDIUM/LARGE |
| AREA_PSTN | ✅ | 위젯 영역 위치 |
| USE_AT | ✅ | Y/N |

🟡 **[G-SFR-WG-003]** Product
WHEN 관리자가 위젯 수정을 요청하면
THE SYSTEM **MAY** 수정된 정보를 저장해야 한다

🟡 **[G-SFR-WG-004]** Product
WHEN 관리자가 위젯 삭제를 요청하면
THE SYSTEM **MAY** 위젯을 삭제해야 한다

#### 2.3.2 위젯 설정

🟡 **[G-SFR-WG-005]** Product
THE SYSTEM **MAY** 위젯 위치를 설정할 수 있어야 한다
- AREA_PSTN: 영역 내 좌표
- 드래그앤드롭으로 위치 변경

🟡 **[G-SFR-WG-006]** Product
THE SYSTEM **MAY** 위젯 크기를 설정할 수 있어야 한다
- SMALL: 2x2 그리드
- MEDIUM: 4x2 그리드
- LARGE: 4x4 그리드

#### 2.3.3 위젯 유형

🟡 **[G-SFR-WG-007]** Product
THE SYSTEM **MAY** 공지사항 위젯을 제공할 수 있다
- 최신 N개 공지사항 표시
- 게시판 선택 가능

🟡 **[G-SFR-WG-008]** Product
THE SYSTEM **MAY** 일정 위젯을 제공할 수 있다
- 월간/주간 일정 표시
- 날짜 클릭 시 상세

🟡 **[G-SFR-WG-009]** Product
THE SYSTEM **MAY** 급식 위젯을 제공할 수 있다
- 오늘/이번 주 급식표
- 급식 정보 표시

🟡 **[G-SFR-WG-010]** Product
THE SYSTEM **MAY** 갤러리 위젯을 제공할 수 있다
- 최신 사진 N개 표시
- 슬라이드 형태

---

### 2.4 통계 대시보드 (G-SFR-ST-*)

#### 2.4.1 방문자 통계

🟡 **[G-SFR-ST-001]** Product
THE SYSTEM **MAY** 방문자 통계를 제공할 수 있다
- 일별 방문자 수
- 총 방문자 수
- 실시간 접속자 수

🟡 **[G-SFR-ST-004]** Product
THE SYSTEM **MAY** 일별 방문자 그래프를 표시할 수 있다
- 최근 30일 데이터
- 선/막대 그래프

#### 2.4.2 콘텐츠 통계

🟡 **[G-SFR-ST-002]** Product
THE SYSTEM **MAY** 게시글 통계를 제공할 수 있다
- 일별 게시글 등록 수
- 게시판별 게시글 수
- 인기 게시글 (조회수 TOP 10)

#### 2.4.3 회원 통계

🟡 **[G-SFR-ST-003]** Product
THE SYSTEM **MAY** 회원 통계를 제공할 수 있다
- 총 회원 수
- 일별 가입 회원 수
- 회원 상태별 분포

#### 2.4.4 페이지 랭킹

🟡 **[G-SFR-ST-005]** Product
THE SYSTEM **MAY** 페이지별 랭킹을 제공할 수 있다
- 방문자 TOP 10 페이지
- 평균 체류 시간

#### 2.4.5 접속 기기 통계

🟡 **[G-SFR-ST-006]** Product
THE SYSTEM **MAY** 접속 기기 통계를 제공할 수 있다
- PC/Mobile/태블릿 비율
- 브라우저별 분포

---

## 3. 인터페이스 요구사항

### 3.1 팝업관리 API (G-INR-001)

🔵 **[G-INR-001]** Core

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/popup/selectPopupList.do` | 팝업 목록 | ADMIN |
| GET | `/api/v1/popup/selectPopup.do` | 팝업 상세 | ADMIN |
| POST | `/api/v1/popup/insertPopup.do` | 팝업 등록 | ADMIN |
| PUT | `/api/v1/popup/updatePopup.do` | 팝업 수정 | ADMIN |
| DELETE | `/api/v1/popup/deletePopup.do` | 팝업 삭제 | ADMIN |
| GET | `/api/v1/popup/selectActivePopup.do` | 노출 중 팝업 | - |

### 3.2 배너관리 API (G-INR-002)

🔵 **[G-INR-002]** Core

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/banner/selectBannerList.do` | 배너 목록 | ADMIN |
| GET | `/api/v1/banner/selectBanner.do` | 배너 상세 | ADMIN |
| POST | `/api/v1/banner/insertBanner.do` | 배너 등록 | ADMIN |
| PUT | `/api/v1/banner/updateBanner.do` | 배너 수정 | ADMIN |
| DELETE | `/api/v1/banner/deleteBanner.do` | 배너 삭제 | ADMIN |
| GET | `/api/v1/banner/selectActiveBanner.do` | 노출 중 배너 | - |

### 3.3 위젯 API (G-INR-003)

🟡 **[G-INR-003]** Product

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/widget/selectWidgetList.do` | 위젯 목록 | ADMIN |
| GET | `/api/v1/widget/selectWidget.do` | 위젯 상세 | ADMIN |
| POST | `/api/v1/widget/insertWidget.do` | 위젯 등록 | ADMIN |
| PUT | `/api/v1/widget/updateWidget.do` | 위젯 수정 | ADMIN |
| DELETE | `/api/v1/widget/deleteWidget.do` | 위젯 삭제 | ADMIN |
| GET | `/api/v1/widget/selectActiveWidget.do` | 노출 중 위젯 | - |
| GET | `/api/v1/widget/{widgetTy}/data.do` | 위젯 데이터 | - |

### 3.4 통계 API (G-INR-004)

🟡 **[G-INR-004]** Product

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/statistics/selectVisitorStats.do` | 방문자 통계 | ADMIN |
| GET | `/api/v1/statistics/selectPostStats.do` | 게시글 통계 | ADMIN |
| GET | `/api/v1/statistics/selectMemberStats.do` | 회원 통계 | ADMIN |
| GET | `/api/v1/statistics/selectDailyVisitor.do` | 일별 방문자 | ADMIN |
| GET | `/api/v1/statistics/selectPageRanking.do` | 페이지 랭킹 | ADMIN |
| GET | `/api/v1/statistics/selectDeviceStats.do` | 기기 통계 | ADMIN |

### 3.5 React UI (G-INR-005, G-INR-006, G-INR-007)

🔵 **[G-INR-005]** Core - 팝업/배너 관리 UI

```
frontend/src/
├── pages/
│   └── admin/
│       ├── popup/
│       │   ├── PopupListPage.tsx
│       │   └── PopupFormPage.tsx
│       └── banner/
│           ├── BannerListPage.tsx
│           └── BannerFormPage.tsx
└── components/
    └── common/
        ├── Popup.tsx              # 팝업 표시
        ├── BannerSlider.tsx       # 배너 슬라이더
        └── DoNotShowAgain.tsx     # 오늘 하루 보지 않기
```

🟡 **[G-INR-006]** Product - 위젯 UI

```
frontend/src/
├── pages/
│   └── admin/
│       └── widget/
│           ├── WidgetListPage.tsx
│           ├── WidgetFormPage.tsx
│           └── WidgetLayoutEditor.tsx  # 드래그앤드롭 레이아웃
└── components/
    └── widgets/
        ├── NoticeWidget.tsx
        ├── ScheduleWidget.tsx
        ├── MealWidget.tsx
        └── GalleryWidget.tsx
```

🟡 **[G-INR-007]** Product - 대시보드 UI

```
frontend/src/
├── pages/
│   └── admin/
│       └── dashboard/
│           └── DashboardPage.tsx
└── components/
    └── charts/
        ├── VisitorChart.tsx       # 방문자 그래프
        ├── PostChart.tsx          # 게시글 그래프
        ├── MemberChart.tsx        # 회원 그래프
        ├── PageRankingChart.tsx   # 페이지 랭킹
        └── DevicePieChart.tsx     # 기기 분포
```

---

## 4. 데이터 요구사항

### 4.1 팝업 테이블 (G-DAR-001)

🔵 **[G-DAR-001]** Core

```sql
CREATE TABLE COMTN_POPUP (
    POPUP_ID        VARCHAR(20)     PRIMARY KEY,
    POPUP_TTL       VARCHAR(100)    NOT NULL,
    POPUP_CN        TEXT            NOT NULL,
    POPUP_WIDTH     INT             NOT NULL DEFAULT 400,
    POPUP_HEIGHT    INT             NOT NULL DEFAULT 300,
    LEFT_PSTN       INT             NOT NULL DEFAULT 100,
    TOP_PSTN        INT             NOT NULL DEFAULT 100,
    STRT_DT         TIMESTAMP       NOT NULL,
    END_DT          TIMESTAMP       NOT NULL,
    POPUP_ORDR      INT             NOT NULL DEFAULT 0,
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP
);

CREATE INDEX IDX_POPUP_PERIOD ON COMTN_POPUP(STRT_DT, END_DT, USE_AT);
CREATE INDEX IDX_POPUP_ORDR ON COMTN_POPUP(USE_AT, POPUP_ORDR);
```

### 4.2 배너 테이블 (G-DAR-002)

🔵 **[G-DAR-002]** Core

```sql
CREATE TABLE COMTN_BANNER (
    BANNER_ID       VARCHAR(20)     PRIMARY KEY,
    BANNER_NM       VARCHAR(100)    NOT NULL,
    BANNER_TY       VARCHAR(10)     NOT NULL,  -- MAIN/SUB/FOOTER
    BANNER_IMG      VARCHAR(255)    NOT NULL,  -- 파일 경로
    LINK_URL        VARCHAR(500),
    LINK_TY         VARCHAR(10)     DEFAULT '_self',  -- _self/_blank
    STRT_DT         TIMESTAMP       NOT NULL,
    END_DT          TIMESTAMP       NOT NULL,
    BANNER_ORDR     INT             NOT NULL DEFAULT 0,
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP
);

CREATE INDEX IDX_BANNER_TYPE ON COMTN_BANNER(BANNER_TY, USE_AT, BANNER_ORDR);
CREATE INDEX IDX_BANNER_PERIOD ON COMTN_BANNER(STRT_DT, END_DT, USE_AT);
```

### 4.3 위젯 테이블 (G-DAR-003)

🟡 **[G-DAR-003]** Product

```sql
CREATE TABLE COMTN_WIDGET (
    WIDGET_ID       VARCHAR(20)     PRIMARY KEY,
    WIDGET_NM       VARCHAR(50)     NOT NULL,
    WIDGET_TY_CODE  VARCHAR(10)     NOT NULL,  -- NOTICE/SCHEDULE/MEAL/GALLERY
    WIDGET_SIZE     VARCHAR(10)     NOT NULL,  -- SMALL/MEDIUM/LARGE
    AREA_PSTN       VARCHAR(20)     NOT NULL,  -- 영역 위치 코드
    WIDGET_CN       TEXT,                       -- 위젯 설정 (JSON)
    USE_AT          CHAR(1)         NOT NULL DEFAULT 'Y',
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP
);

CREATE INDEX IDX_WIDGET_AREA ON COMTN_WIDGET(AREA_PSTN, USE_AT);
```

### 4.4 위젯 설정 테이블 (G-DAR-004)

🟡 **[G-DAR-004]** Product

```sql
CREATE TABLE COMTN_WIDGET_CONFIG (
    WIDGET_ID       VARCHAR(20)     NOT NULL,
    CONFIG_KEY      VARCHAR(50)     NOT NULL,
    CONFIG_VALUE    VARCHAR(500),
    PRIMARY KEY (WIDGET_ID, CONFIG_KEY),
    CONSTRAINT FK_WIDGET_CONFIG FOREIGN KEY (WIDGET_ID) REFERENCES COMTN_WIDGET(WIDGET_ID) ON DELETE CASCADE
);
```

### 4.5 방문자 로그 테이블 (G-DAR-005)

🟡 **[G-DAR-005]** Product

```sql
CREATE TABLE COMTN_VISIT_LOG (
    LOG_ID          BIGSERIAL       PRIMARY KEY,
    VISIT_DT        DATE            NOT NULL,
    VISIT_TM        TIME            NOT NULL,
    SESSION_KEY     VARCHAR(100),
    MBER_ID         VARCHAR(20),
    URL             VARCHAR(500),
    REFERRER_URL    VARCHAR(500),
    USER_AGENT      VARCHAR(500),
    DEVICE_TY       VARCHAR(10),     -- PC/MOBILE/TABLET
    BROWSER_NM      VARCHAR(50),
    IP_ADDR         VARCHAR(50)
);

CREATE INDEX IDX_VISIT_DATE ON COMTN_VISIT_LOG(VISIT_DT);
CREATE INDEX IDX_VISIT_SESSION ON COMTN_VISIT_LOG(SESSION_KEY);
```

### 4.6 통계 요약 테이블 (G-DAR-006)

🟡 **[G-DAR-006]** Product

```sql
CREATE TABLE COMTN_STATS_SUMMARY (
    STATS_DT        DATE            PRIMARY KEY,
    TOTAL_VISIT     INT             NOT NULL DEFAULT 0,
    UNIQUE_VISIT    INT             NOT NULL DEFAULT 0,
    PAGE_VIEW       INT             NOT NULL DEFAULT 0,
    NEW_MEMBER      INT             NOT NULL DEFAULT 0,
    NEW_POST        INT             NOT NULL DEFAULT 0
);
```

---

## 5. 보안 요구사항

### 5.1 관리자 권한 (G-SER-001)

🔵 **[G-SER-001]** Core
THE SYSTEM **SHOULD** 팝업/배너/위젯 관리는 관리자만 접근 가능해야 한다

```java
@PreAuthorize("hasRole('ADMIN')")
@PostMapping("/api/v1/popup/insertPopup.do")
public ResponseEntity<?> insertPopup(@RequestBody PopupDTO popup) { ... }
```

### 5.2 통계 접근 제어 (G-SER-002)

🟡 **[G-SER-002]** Product
THE SYSTEM **MAY** 통계 데이터 접근을 제어해야 한다
- 관리자: 전체 통계
- 일반 사용자: 차단

### 5.3 XSS 방지 (G-SER-003)

🔵 **[G-SER-003]** Core
THE SYSTEM **SHOULD** 팝업/배너 내용의 XSS 공격을 방지해야 한다
- HTML Sanitize

---

## 6. 헌법 준수 요구사항

🔵 **[G-COR-CONST-001]** Core
THE SYSTEM **SHOULD** TDD 원칙을 준수해야 한다
- 모든 Service 메서드에 대해 테스트 코드 선작성
- 테스트 커버리지 80% 이상

🔵 **[G-COR-CONST-002]** Core
THE SYSTEM **SHOULD** 시크릿을 하드코딩하지 않아야 한다
- 쿠키 암호화 키: 환경변수

---

## 7. 테스트 계획

### 7.1 단위 테스트

```
test/
├── java/egovframework/edu/
│   ├── popup/
│   │   └── PopupServiceTest.java
│   ├── banner/
│   │   └── BannerServiceTest.java
│   ├── widget/
│   │   └── WidgetServiceTest.java
│   └── statistics/
│       └── StatisticsServiceTest.java
```

### 7.2 통합 테스트

- 팝업 기간 내 노출 확인
- 배너 슬라이드 동작 확인
- 위젯 데이터 연동 확인
- 통계 데이터 집계 확인

### 7.3 E2E 테스트

- Playwright 또는 Cypress
- 팝업 관리 시나리오
- 배너 등록/표시 시나리오

---

## 8. 레거시 참조

| 신규 | 레거시 파일 | 신뢰도 |
|------|-------------|--------|
| popup-service | ap-popup.md | 92% |
| banner-service | ap-banner.md | 92% |
| widget-service | ap-widget.md | 91% |
| statistics-service | ap-statistics.md | 93% |

상세 스펙: `.specs/legacy/klic-nforu-v3/refined/`
