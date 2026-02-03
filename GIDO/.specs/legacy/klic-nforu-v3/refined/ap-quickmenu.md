# 퀵메뉴 관리 (QuQuick)

---
module_id: "ap-quickmenu"
module_name: "퀵메뉴 관리"
module_name_en: "Quick Menu Management"
source_controller: "QuQuickController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
사이트 우측/하단에 표시되는 퀵메뉴(플로팅 메뉴)를 관리한다.

### 1.2 주요 기능
- 퀵메뉴 항목 CRUD
- 퀵메뉴 순서 관리
- 대체 퀵메뉴 관리

---

## 2. 기능 요구사항 (G-SFR-QU-*)

### 2.1 퀵메뉴 목록 조회

🟢 **[G-SFR-QU-001]** MVP _(confidence: 95%)_
WHEN 관리자가 퀵메뉴 목록 페이지에 접근하면 (`selectQuickList`)
THE SYSTEM **MUST** 등록된 퀵메뉴 항목을 표시해야 한다
- 표시 항목: 메뉴명, 아이콘, URL, 순서, 사용여부

🟢 **[G-SFR-QU-002]** MVP _(confidence: 90%)_
WHEN 서브메뉴 퀵메뉴 목록을 조회하면 (`selectQuickSmList`)
THE SYSTEM **MUST** 서브메뉴별 퀵메뉴를 표시해야 한다

### 2.2 퀵메뉴 등록/수정

🟢 **[G-SFR-QU-010]** MVP _(confidence: 95%)_
WHEN 관리자가 퀵메뉴 등록을 요청하면 (`insertQuickInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 메뉴명 (필수)
- 아이콘 이미지 (선택)
- 링크 URL (필수)
- 새 창 여부 (선택)
- 순서 (자동/수동)
- 사용여부 (기본: 사용)

🟢 **[G-SFR-QU-011]** MVP _(confidence: 95%)_
WHEN 관리자가 퀵메뉴 수정을 요청하면 (`updateQuickInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-QU-012]** MVP _(confidence: 95%)_
WHEN 관리자가 퀵메뉴 삭제를 요청하면 (`deleteQuickInfo`)
THE SYSTEM **MUST** 해당 퀵메뉴를 삭제해야 한다

### 2.3 퀵메뉴 순서 관리

🟢 **[G-SFR-QU-020]** MVP _(confidence: 90%)_
WHEN 관리자가 퀵메뉴 순서 변경을 요청하면 (`updateQuickOrdr`)
THE SYSTEM **MUST** 퀵메뉴 표시 순서를 변경해야 한다

🔵 **[G-SFR-QU-021]** Core _(confidence: 88%)_
WHEN 퀵메뉴 검색 카운트를 조회하면 (`selectQuickSrchCount`)
THE SYSTEM **SHOULD** 검색 조건에 맞는 퀵메뉴 수를 반환해야 한다

### 2.4 대체 퀵메뉴 관리

🔵 **[G-SFR-QU-030]** Core _(confidence: 85%)_
WHEN 대체 퀵메뉴 목록을 조회하면 (`selectReplaceQuickList`)
THE SYSTEM **SHOULD** 대체 가능한 퀵메뉴 목록을 반환해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-QU-*)

🟢 **[G-INR-QU-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/qu/quick/selectQuickList.do` | 퀵메뉴 목록 |
| GET | `/apple/qu/quick/selectQuickSmList.do` | 서브메뉴 목록 |
| POST | `/apple/qu/quick/insertQuickInfo.do` | 퀵메뉴 등록 |
| POST | `/apple/qu/quick/updateQuickInfo.do` | 퀵메뉴 수정 |
| GET | `/apple/qu/quick/selectQuickSrchCount.do` | 검색 카운트 |
| POST | `/apple/qu/quick/updateQuickOrdr.do` | 순서 변경 |
| GET | `/apple/qu/quick/selectReplaceQuickList.do` | 대체 목록 |
| POST | `/apple/qu/quick/deleteQuickInfo.do` | 퀵메뉴 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-QU-*)

🟢 **[G-DAR-QU-001]** MVP
```yaml
QuickMenu:
  quick_id: integer (PK, 퀵메뉴ID)
  quick_nm: string (메뉴명)
  icon_img: string (아이콘 이미지)
  link_url: string (링크 URL)
  new_win_yn: boolean (새 창 여부)
  quick_ordr: integer (순서)
  use_yn: boolean (사용여부)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/qu/web/QuQuickController.java
Methods: 8
Confidence: 93% (AI refined from 65%)
```
