# 팝업 관리 (PmPopup)

---
module_id: "ap-popup"
module_name: "팝업 관리"
module_name_en: "Popup Management"
source_controller: "PmPopupController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템의 팝업 콘텐츠를 관리하고, 표시 기간/위치/대상을 설정한다.

### 1.2 주요 기능
- 팝업 CRUD (등록/조회/수정/삭제)
- 팝업 표시 순서 관리
- 팝업 호출 설정
- 코너(위치)별 팝업 관리
- 기관별 팝업 조회

### 1.3 팝업 유형
- 레이어 팝업 (layer)
- 윈도우 팝업 (window)
- 전면 팝업 (full)

---

## 2. 기능 요구사항 (G-SFR-PM-*)

### 2.1 팝업 목록 조회

🟢 **[G-SFR-PM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 팝업 목록 페이지에 접근하면 (`selectPopupList`)
THE SYSTEM **MUST** 등록된 팝업 목록을 표시해야 한다
- 표시 항목: 팝업명, 유형, 표시기간, 상태, 등록일

🟢 **[G-SFR-PM-002]** MVP _(confidence: 95%)_
WHEN 관리자가 시스템별 팝업 목록을 요청하면 (`selectPopupSysList`)
THE SYSTEM **MUST** 해당 시스템의 팝업만 표시해야 한다

🔵 **[G-SFR-PM-003]** Core _(confidence: 90%)_
WHEN 팝업 탭 정보를 조회하면 (`selectPopupTab`)
THE SYSTEM **SHOULD** 팝업 유형별 탭 정보를 반환해야 한다

### 2.2 팝업 등록

🟢 **[G-SFR-PM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 팝업 등록을 요청하면 (`insertPopupInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 팝업명 (필수)
- 팝업 유형 (필수: layer/window/full)
- 팝업 내용 (필수, HTML)
- 표시 시작일 (필수)
- 표시 종료일 (필수)
- 팝업 크기 (가로/세로)
- 팝업 위치 (X/Y)

🟢 **[G-SFR-PM-011]** MVP _(confidence: 90%)_
WHEN 팝업 등록 시 이미지/첨부파일이 있으면
THE SYSTEM **MUST** 파일을 업로드하고 경로를 저장해야 한다

### 2.3 팝업 수정/삭제

🟢 **[G-SFR-PM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 팝업 정보를 조회하면 (`selectPopupInfo`)
THE SYSTEM **MUST** 해당 팝업의 전체 정보를 표시해야 한다

🟢 **[G-SFR-PM-021]** MVP _(confidence: 95%)_
WHEN 관리자가 팝업 수정을 요청하면 (`updatePopupInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-PM-022]** MVP _(confidence: 95%)_
WHEN 관리자가 팝업 삭제를 요청하면 (`deletePopupInfo`)
THE SYSTEM **MUST** 해당 팝업을 삭제해야 한다

### 2.4 팝업 순서/호출 관리

🟢 **[G-SFR-PM-030]** MVP _(confidence: 90%)_
WHEN 관리자가 팝업 순서 변경을 요청하면 (`updatePopupOrdr`)
THE SYSTEM **MUST** 팝업 표시 순서를 변경해야 한다

🔵 **[G-SFR-PM-031]** Core _(confidence: 88%)_
WHEN 관리자가 팝업 호출 설정을 변경하면 (`updtPopCallInfo`)
THE SYSTEM **SHOULD** 팝업 호출 조건을 저장해야 한다
- 호출 페이지, 호출 조건 등

### 2.5 코너별 팝업 관리

🔵 **[G-SFR-PM-040]** Core _(confidence: 88%)_
WHEN 관리자가 코너별 팝업 목록을 조회하면 (`selectPopupCnrsList`)
THE SYSTEM **SHOULD** 위치(코너)별 팝업 목록을 반환해야 한다

🔵 **[G-SFR-PM-041]** Core _(confidence: 88%)_
WHEN 관리자가 코너에 팝업을 등록하면 (`insertCnrsPopupInfo`)
THE SYSTEM **SHOULD** 해당 코너에 팝업을 배치해야 한다

🔵 **[G-SFR-PM-042]** Core _(confidence: 85%)_
WHEN 기관별 팝업 목록을 조회하면 (`selectPopInsttList`)
THE SYSTEM **SHOULD** 기관에 할당된 팝업 목록을 반환해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-PM-*)

🟢 **[G-INR-PM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/pm/popup/selectPopupSysList.do` | 시스템별 팝업 목록 |
| GET | `/apple/pm/popup/selectPopupList.do` | 팝업 목록 |
| GET | `/apple/pm/popup/selectPopupTab.do` | 팝업 탭 정보 |
| GET | `/apple/pm/popup/insertPopupPage.do` | 팝업 등록 화면 |
| POST | `/apple/pm/popup/insertPopupInfo.do` | 팝업 등록 처리 |
| GET | `/apple/pm/popup/selectPopupInfo.do` | 팝업 상세 |
| GET | `/apple/pm/popup/updatePopupPage.do` | 팝업 수정 화면 |
| POST | `/apple/pm/popup/updatePopupInfo.do` | 팝업 수정 처리 |
| GET | `/apple/pm/popup/updatePopupOrdrPage.do` | 순서 변경 화면 |
| POST | `/apple/pm/popup/updatePopupOrdr.do` | 순서 변경 처리 |
| GET | `/apple/pm/popup/updtPopCallPage.do` | 호출 설정 화면 |
| POST | `/apple/pm/popup/updtPopCallInfo.do` | 호출 설정 저장 |
| POST | `/apple/pm/popup/deletePopupInfo.do` | 팝업 삭제 |
| GET | `/apple/pm/popup/selectPopupCnrsList.do` | 코너별 팝업 목록 |
| GET | `/apple/pm/popup/insertCnrsPopupPage.do` | 코너 팝업 등록 화면 |
| POST | `/apple/pm/popup/insertCnrsPopupInfo.do` | 코너 팝업 등록 |
| GET | `/apple/pm/popup/selectPopInsttList.do` | 기관별 팝업 목록 |

---

## 4. 데이터 요구사항 (G-DAR-PM-*)

🟢 **[G-DAR-PM-001]** MVP
```yaml
Popup:
  popup_id: integer (PK, 팝업ID)
  popup_nm: string (팝업명)
  popup_ty: string (유형: layer/window/full)
  popup_cn: text (팝업 내용 HTML)
  popup_width: integer (가로 크기)
  popup_height: integer (세로 크기)
  popup_x: integer (X 위치)
  popup_y: integer (Y 위치)
  ntce_begin_dt: datetime (표시 시작일)
  ntce_end_dt: datetime (표시 종료일)
  popup_ordr: integer (표시 순서)
  use_yn: boolean (사용여부)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/pm/web/PmPopupController.java
Methods: 17
Confidence: 92% (AI refined from 64%)
```
