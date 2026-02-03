# 위젯 관리 (WmWidg)

---
module_id: "ap-widget"
module_name: "위젯 관리"
module_name_en: "Widget Management"
source_controller: "WmWidgController.java, WmWidgHistController.java, WmWidgImgController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
홈페이지 위젯(동적 컴포넌트)을 관리하고, 위젯 데이터/히스토리/아이콘을 관리한다.

### 1.2 주요 기능
- 위젯 데이터 CRUD (JSON API)
- 위젯 히스토리 관리
- 위젯 아이콘/이미지 관리
- 위젯 HTML 렌더링

### 1.3 위젯 유형
- 공지사항 위젯
- 일정 위젯
- 배너 위젯
- 통계 위젯
- 커스텀 위젯

---

## 2. 기능 요구사항 (G-SFR-WM-*)

### 2.1 위젯 데이터 관리

🟢 **[G-SFR-WM-001]** MVP _(confidence: 95%)_
WHEN 위젯 데이터 조회를 요청하면 (`/widg/get/json.do`)
THE SYSTEM **MUST** 위젯 데이터를 JSON 형식으로 반환해야 한다

🟢 **[G-SFR-WM-002]** MVP _(confidence: 95%)_
WHEN 위젯 데이터 저장을 요청하면 (`/widg/put/json.do`)
THE SYSTEM **MUST** 위젯 데이터를 저장해야 한다

🟢 **[G-SFR-WM-003]** MVP _(confidence: 90%)_
WHEN 위젯 데이터 생성을 요청하면 (`/widg/post/json.do`)
THE SYSTEM **MUST** 새 위젯 데이터를 생성해야 한다

🟢 **[G-SFR-WM-004]** MVP _(confidence: 90%)_
WHEN 위젯 HTML 렌더링을 요청하면 (`/widg/get/html.do`)
THE SYSTEM **MUST** 위젯을 HTML로 렌더링하여 반환해야 한다

🔵 **[G-SFR-WM-005]** Core _(confidence: 88%)_
WHEN 프론트엔드 위젯 API를 호출하면 (`/{ctx}/widgApi/get/json.do`)
THE SYSTEM **SHOULD** 공개용 위젯 데이터를 반환해야 한다

🔵 **[G-SFR-WM-006]** Core _(confidence: 85%)_
WHEN 위젯 데이터 삭제를 요청하면 (`deleteWidgData`)
THE SYSTEM **SHOULD** 위젯 데이터를 삭제해야 한다

### 2.2 위젯 이미지 관리

🔵 **[G-SFR-WM-010]** Core _(confidence: 88%)_
WHEN 위젯 이미지 업로드를 요청하면 (`/widg/put/img.do`)
THE SYSTEM **SHOULD** 이미지를 업로드하고 경로를 반환해야 한다

🔵 **[G-SFR-WM-011]** Core _(confidence: 85%)_
WHEN 위젯 이미지 삭제를 요청하면 (`/widg/popClose/imgDel.do`)
THE SYSTEM **SHOULD** 이미지를 삭제해야 한다

### 2.3 위젯 히스토리 관리

🟢 **[G-SFR-WM-020]** MVP _(confidence: 90%)_
WHEN 위젯 히스토리 목록을 조회하면 (`selectWidgHistList`)
THE SYSTEM **MUST** 위젯 변경 이력을 표시해야 한다

🔵 **[G-SFR-WM-021]** Core _(confidence: 88%)_
WHEN 위젯 히스토리를 생성하면 (`insertWidgHist`)
THE SYSTEM **SHOULD** 변경 이력을 저장해야 한다

🔵 **[G-SFR-WM-022]** Core _(confidence: 85%)_
WHEN 위젯 히스토리를 복원하면 (`updateWidgHist`)
THE SYSTEM **SHOULD** 이전 버전으로 복원해야 한다

🔵 **[G-SFR-WM-023]** Core _(confidence: 85%)_
WHEN 모든 위젯을 삭제하면 (`deleteAllWidg`)
THE SYSTEM **SHOULD** 모든 위젯 데이터를 초기화해야 한다

### 2.4 위젯 아이콘 관리

🔵 **[G-SFR-WM-030]** Core _(confidence: 88%)_
WHEN 위젯 아이콘 파일 목록을 조회하면 (`selectWidgImgFileList`)
THE SYSTEM **SHOULD** 사용 가능한 아이콘 목록을 반환해야 한다

🔵 **[G-SFR-WM-031]** Core _(confidence: 85%)_
WHEN 위젯 아이콘을 등록/수정/삭제하면 (`{type}WidgIconInfo`)
THE SYSTEM **SHOULD** 아이콘 정보를 처리해야 한다

### 2.5 위젯 데이터 조회

🔵 **[G-SFR-WM-040]** Core _(confidence: 88%)_
WHEN 위젯 데이터 목록을 조회하면 (`selectWidgDataList`)
THE SYSTEM **SHOULD** 페이지에 배치된 위젯 목록을 반환해야 한다

🔵 **[G-SFR-WM-041]** Core _(confidence: 85%)_
WHEN 일정 위젯 데이터를 조회하면 (`selectSchdulList`)
THE SYSTEM **SHOULD** 일정 데이터를 위젯 형식으로 반환해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-WM-*)

### 3.1 위젯 데이터 API (RESTful)

🟢 **[G-INR-WM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/widg/get/json.do` | 위젯 데이터 조회 |
| PUT | `/apple/widg/put/json.do` | 위젯 데이터 저장 |
| POST | `/apple/widg/post/json.do` | 위젯 데이터 생성 |
| GET | `/apple/widg/get/html.do` | 위젯 HTML |
| GET | `/{ctx}/widgApi/get/json.do` | 공개 위젯 API |
| DELETE | `/apple/wm/widg/deleteWidgData.do` | 위젯 삭제 |

### 3.2 위젯 이미지/히스토리 API

🔵 **[G-INR-WM-002]** Core
| Method | URL | 설명 |
|--------|-----|------|
| POST | `/apple/widg/put/img.do` | 이미지 업로드 |
| POST | `/apple/widg/popClose/imgDel.do` | 이미지 삭제 |
| GET | `/apple/wm/widgHist/selectWidgHistList.do` | 히스토리 목록 |
| POST | `/apple/wm/widgHist/insertWidgHist.do` | 히스토리 저장 |
| POST | `/apple/wm/widgHist/updateWidgHist.do` | 히스토리 복원 |
| POST | `/apple/wm/widgHist/deleteAllWidg.do` | 전체 삭제 |

### 3.3 위젯 아이콘 API

🔵 **[G-INR-WM-003]** Core
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/wm/widgImg/selectWidgImgFileList.do` | 아이콘 파일 목록 |
| GET | `/apple/wm/widgImg/widgIcon{type}Page.do` | 아이콘 화면 |
| POST | `/apple/wm/widgImg/{type}WidgIconInfo.do` | 아이콘 CRUD |

---

## 4. 데이터 요구사항 (G-DAR-WM-*)

🟢 **[G-DAR-WM-001]** MVP
```yaml
Widget:
  widg_id: string (PK, 위젯ID)
  widg_ty: string (위젯 유형)
  widg_data: json (위젯 데이터)
  page_id: string (배치 페이지)
  position: json (위치 정보)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/wm/web/*.java
Controllers: 3 (WmWidg, WmWidgHist, WmWidgImg)
Methods: 17
Confidence: 91% (AI refined from 62%)
```
