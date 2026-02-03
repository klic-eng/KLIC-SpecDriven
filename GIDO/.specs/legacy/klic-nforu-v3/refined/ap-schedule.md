# 일정 관리 (ScSchedul)

---
module_id: "ap-schedule"
module_name: "일정 관리"
module_name_en: "Schedule Management"
source_controller: "ScSchedulController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템의 일정(이벤트, 행사)을 관리하고 캘린더로 표시한다.

### 1.2 주요 기능
- 일정 CRUD (등록/조회/수정/삭제)
- 캘린더 뷰 (월/주/일)
- 시스템별 일정 관리
- 메인 페이지 일정 표시

### 1.3 일정 유형
- 행사 (event)
- 기념일 (anniversary)
- 휴일 (holiday)
- 회의 (meeting)

---

## 2. 기능 요구사항 (G-SFR-SC-*)

### 2.1 일정 목록 조회

🟢 **[G-SFR-SC-001]** MVP _(confidence: 95%)_
WHEN 관리자가 일정 관리 페이지에 접근하면 (`selectSchdulManage`)
THE SYSTEM **MUST** 캘린더 형태로 일정을 표시해야 한다

🟢 **[G-SFR-SC-002]** MVP _(confidence: 95%)_
WHEN 시스템별 일정 목록을 조회하면 (`selectSchdulSysList`)
THE SYSTEM **MUST** 해당 시스템의 일정만 표시해야 한다

🟢 **[G-SFR-SC-003]** MVP _(confidence: 90%)_
WHEN 일정 목록을 AJAX로 조회하면 (`selectSchduList`)
THE SYSTEM **MUST** 일정 데이터를 JSON으로 반환해야 한다
- 캘린더 플러그인 연동용

🟢 **[G-SFR-SC-004]** MVP _(confidence: 95%)_
WHEN 일정 상세 정보를 조회하면 (`selectSchudulInfo`)
THE SYSTEM **MUST** 해당 일정의 전체 정보를 표시해야 한다

### 2.2 일정 등록

🟢 **[G-SFR-SC-010]** MVP _(confidence: 95%)_
WHEN 관리자가 일정 등록을 요청하면 (`insertSchdulInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 일정명 (필수)
- 시작일시 (필수)
- 종료일시 (필수)
- 일정 유형 (필수)
- 내용 (선택)
- 장소 (선택)
- 종일 여부 (선택)

### 2.3 일정 수정/삭제

🟢 **[G-SFR-SC-020]** MVP _(confidence: 95%)_
WHEN 관리자가 일정 수정을 요청하면 (`updateSchdulInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-SC-021]** MVP _(confidence: 95%)_
WHEN 관리자가 일정 삭제를 요청하면 (`deleteSchdulInfo`)
THE SYSTEM **MUST** 해당 일정을 삭제해야 한다

### 2.4 메인 페이지 일정

🔵 **[G-SFR-SC-030]** Core _(confidence: 88%)_
WHEN 프론트엔드 메인에서 일정을 조회하면 (`selectMainSchduList`)
THE SYSTEM **SHOULD** 오늘/이번주 일정을 반환해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-SC-*)

🟢 **[G-INR-SC-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/sc/schdul/selectSchdulSysList.do` | 시스템별 일정 |
| GET | `/apple/sc/schdul/selectSchdulManage.do` | 일정 관리 화면 |
| GET | `/apple/sc/schdul/schdulInsertPage.do` | 등록 화면 |
| GET | `/apple/sc/schdul/selectSchudulInfo.do` | 일정 상세 |
| POST | `/apple/sc/schdul/insertSchdulInfo.do` | 일정 등록 |
| POST | `/apple/sc/schdul/updateSchdulInfo.do` | 일정 수정 |
| POST | `/apple/sc/schdul/deleteSchdulInfo.do` | 일정 삭제 |
| GET | `/apple/sc/schdul/selectSchduList.do` | 일정 목록 (AJAX) |
| GET | `/{ctx}/sc/schdul/selectMainSchduList.do` | 메인 일정 |

---

## 4. 데이터 요구사항 (G-DAR-SC-*)

🟢 **[G-DAR-SC-001]** MVP
```yaml
Schedule:
  schdul_id: integer (PK, 일정ID)
  schdul_nm: string (일정명)
  schdul_cn: text (내용)
  schdul_ty: string (유형: event/anniversary/holiday/meeting)
  schdul_begin_dt: datetime (시작일시)
  schdul_end_dt: datetime (종료일시)
  schdul_place: string (장소)
  allday_yn: boolean (종일여부)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/sc/web/ScSchedulController.java
Methods: 9
Confidence: 93% (AI refined from 65%)
```
