# 통계 관리 (Statistics)

---
module_id: "ap-statistics"
module_name: "통계 관리"
module_name_en: "Statistics Management"
source_controller: "StMberAccesController.java, StMenuController.java, StMngrAccesController.java, StVisitController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템 접속 통계, 메뉴 이용 통계, 방문자 통계 등을 수집하고 분석한다.

### 1.2 주요 기능
- 회원 접속 통계 (MberAcces)
- 관리자 접속 통계 (MngrAcces)
- 메뉴 이용 통계 (Menu)
- 방문자 통계 (Visit)
- 통계 엑셀 다운로드
- 차트 데이터 제공

### 1.3 통계 유형
- 일별/월별/연도별 통계
- 시간대별 통계
- 메뉴별 이용 통계
- 회원등급별 통계

---

## 2. 기능 요구사항 (G-SFR-ST-*)

### 2.1 회원 접속 통계

🟢 **[G-SFR-ST-001]** MVP _(confidence: 95%)_
WHEN 관리자가 회원 접속 통계를 조회하면 (`selectMberAccesList`)
THE SYSTEM **MUST** 기간별 회원 접속 통계를 표시해야 한다
- 표시 항목: 일자, 접속수, 신규회원, 재방문

🟢 **[G-SFR-ST-002]** MVP _(confidence: 90%)_
WHEN 회원 접속 상세 통계를 조회하면 (`selectMberAccesStat`)
THE SYSTEM **MUST** 상세 통계 정보를 반환해야 한다

🔵 **[G-SFR-ST-003]** Core _(confidence: 88%)_
WHEN 회원 접속 차트 데이터를 요청하면 (`selectMberChartInfo`)
THE SYSTEM **SHOULD** 차트 렌더링용 데이터를 JSON으로 반환해야 한다

🔵 **[G-SFR-ST-004]** Core _(confidence: 85%)_
WHEN 방문 카운트를 조회하면 (`selectVisitCount`, `selectVisitYearCount`)
THE SYSTEM **SHOULD** 일/연도별 방문 수를 반환해야 한다

🔵 **[G-SFR-ST-005]** Core _(confidence: 85%)_
WHEN 회원 접속 통계 엑셀 다운로드를 요청하면
THE SYSTEM **SHOULD** 통계 데이터를 엑셀로 다운로드해야 한다
- `mberAccesExcelDown`: 일반 엑셀
- `mberAccesStatExcelDownload`: 통계 엑셀
- `mberAccesStatMonthExcelDownload`: 월별 엑셀

### 2.2 관리자 접속 통계

🟢 **[G-SFR-ST-010]** MVP _(confidence: 95%)_
WHEN 관리자가 관리자 접속 통계를 조회하면 (`selectMngrAccesList`)
THE SYSTEM **MUST** 관리자 접속 로그를 표시해야 한다
- 표시 항목: 관리자ID, 접속일시, IP, 메뉴

🟢 **[G-SFR-ST-011]** MVP _(confidence: 90%)_
WHEN 관리자 접속 로그를 기록하면 (`insertMngrAccesInfo`)
THE SYSTEM **MUST** 접속 정보를 저장해야 한다

🔵 **[G-SFR-ST-012]** Core _(confidence: 88%)_
WHEN 관리자 접속 카운트를 조회하면 (`selectMngrAccesCount`)
THE SYSTEM **SHOULD** 관리자별 접속 수를 반환해야 한다

🔵 **[G-SFR-ST-013]** Core _(confidence: 85%)_
WHEN 권한별 관리자 정보를 조회하면 (`selectAuthorMngrInfo`)
THE SYSTEM **SHOULD** 권한별 관리자 접속 통계를 반환해야 한다

### 2.3 메뉴 이용 통계

🟢 **[G-SFR-ST-020]** MVP _(confidence: 95%)_
WHEN 관리자가 메뉴 이용 통계를 조회하면 (`menuView`)
THE SYSTEM **MUST** 메뉴별 이용 통계를 표시해야 한다
- 표시 항목: 메뉴명, 조회수, 이용비율

🔵 **[G-SFR-ST-021]** Core _(confidence: 88%)_
WHEN 연도별 메뉴 정렬 통계를 조회하면 (`selectMenuYearSortCount`)
THE SYSTEM **SHOULD** 연도별 메뉴 이용 순위를 반환해야 한다

🔵 **[G-SFR-ST-022]** Core _(confidence: 85%)_
WHEN 메뉴 상세 통계를 조회하면 (`selectMenuDetailCount`)
THE SYSTEM **SHOULD** 특정 메뉴의 상세 이용 통계를 반환해야 한다

🔵 **[G-SFR-ST-023]** Core _(confidence: 85%)_
WHEN 메뉴 통계 엑셀 다운로드를 요청하면 (`menuExcelDownload`)
THE SYSTEM **SHOULD** 메뉴 통계를 엑셀로 다운로드해야 한다

### 2.4 방문자 통계

🟢 **[G-SFR-ST-030]** MVP _(confidence: 95%)_
WHEN 관리자가 방문자 통계를 조회하면 (`visitView`)
THE SYSTEM **MUST** 방문자 통계를 표시해야 한다
- 표시 항목: 일자, 방문수, 페이지뷰, 순방문자

🔵 **[G-SFR-ST-031]** Core _(confidence: 88%)_
WHEN 방문자 AJAX 조회를 요청하면 (`visitAjaxView`)
THE SYSTEM **SHOULD** 실시간 방문자 데이터를 반환해야 한다

🔵 **[G-SFR-ST-032]** Core _(confidence: 85%)_
WHEN 방문자 통계 엑셀 다운로드를 요청하면
THE SYSTEM **SHOULD** 방문자 통계를 엑셀로 다운로드해야 한다
- `visitYearExcelDownload`: 연도별 엑셀
- `visitExcelDownload`: 일반 엑셀

🔵 **[G-SFR-ST-033]** Core _(confidence: 85%)_
WHEN 프론트엔드에서 오늘 방문자 수를 요청하면 (`selectVisitTodayToal`)
THE SYSTEM **SHOULD** 금일 방문자 수를 반환해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-ST-*)

### 3.1 회원 접속 통계 API

🟢 **[G-INR-ST-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/st/mberacces/selectMberAccesList.do` | 회원 접속 목록 |
| GET | `/apple/st/mberacces/selectMberAccesSmList.do` | 서브메뉴 목록 |
| GET | `/apple/st/mberacces/selectMberAccesStat.do` | 접속 통계 |
| GET | `/apple/st/mberacces/selectMberChartInfo.do` | 차트 데이터 |
| GET | `/apple/st/mberacces/selectVisitCount.do` | 방문 카운트 |
| GET | `/apple/st/mberacces/selectVisitYearCount.do` | 연도별 카운트 |
| GET | `/apple/st/mberacces/mberAccesExcelDown.do` | 엑셀 다운로드 |

### 3.2 관리자 접속 통계 API

🟢 **[G-INR-ST-002]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/st/mngracces/selectMngrAccesList.do` | 관리자 접속 목록 |
| POST | `/apple/st/mngracces/insertMngrAccesInfo.do` | 접속 로그 기록 |
| GET | `/apple/st/mngracces/selectMngrAccesCount.do` | 접속 카운트 |
| GET | `/apple/st/mngracces/selectAuthorMngrInfo.do` | 권한별 정보 |
| GET | `/apple/st/mngracces/mngrAccesExcelDown.do` | 엑셀 다운로드 |

### 3.3 메뉴 통계 API

🟢 **[G-INR-ST-003]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/st/menu/menuView.do` | 메뉴 통계 |
| GET | `/apple/st/menu/selectMenuSmList.do` | 서브메뉴 목록 |
| GET | `/apple/st/menu/selectMenuYearSortCount.do` | 연도별 정렬 |
| GET | `/apple/st/menu/selectMenuDetailCount.do` | 상세 카운트 |
| GET | `/apple/st/menu/menuExcelDownload.do` | 엑셀 다운로드 |

### 3.4 방문자 통계 API

🟢 **[G-INR-ST-004]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/st/visit/visitView.do` | 방문자 통계 |
| GET | `/apple/st/visit/visitAjaxView.do` | AJAX 조회 |
| GET | `/apple/st/visit/selectVisitCount.do` | 방문 카운트 |
| GET | `/apple/st/visit/selectVisitYearCount.do` | 연도별 카운트 |
| GET | `/apple/st/visit/visitExcelDownload.do` | 엑셀 다운로드 |
| GET | `/{ctx}/st/visit/selectVisitTodayToal.do` | 오늘 방문자 |

---

## 4. 데이터 요구사항 (G-DAR-ST-*)

### 4.1 회원 접속 로그 테이블

🟢 **[G-DAR-ST-001]** MVP
```yaml
MemberAccessLog:
  acces_id: integer (PK, 접속ID)
  mber_id: string (FK → Member)
  acces_dt: datetime (접속일시)
  acces_ip: string (접속IP)
  acces_url: string (접속URL)
  user_agent: string (브라우저)
```

### 4.2 방문자 통계 테이블

🟢 **[G-DAR-ST-002]** MVP
```yaml
VisitorStatistics:
  stat_dt: date (PK, 통계일자)
  sys_id: string (시스템ID)
  visit_cnt: integer (방문수)
  page_view: integer (페이지뷰)
  unique_visit: integer (순방문자)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/st/web/*.java
Controllers: 4 (MberAcces, MngrAcces, Menu, Visit)
Methods: 36
Confidence: 93% (AI refined from 65%)
```
