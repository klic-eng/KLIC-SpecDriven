# 메뉴 관리 (MnMenu)

---
module_id: "ap-menu"
module_name: "메뉴 관리"
module_name_en: "Menu Management"
source_controller: "MnMenuController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템의 메뉴 구조를 관리하고, 메뉴별 접근 권한을 설정한다.

### 1.2 주요 기능
- 메뉴 CRUD (등록/조회/수정/삭제)
- 메뉴 정렬 순서 관리
- 메뉴별 권한 설정
- 홈페이지 메뉴 연동

### 1.3 메뉴 구조
```
ROOT
├── 1뎁스 메뉴 (GNB)
│   ├── 2뎁스 메뉴 (LNB)
│   │   └── 3뎁스 메뉴 (SNB)
```

---

## 2. 기능 요구사항 (G-SFR-MN-*)

### 2.1 메뉴 목록 조회

🟢 **[G-SFR-MN-001]** MVP _(confidence: 95%)_
WHEN 관리자가 메뉴 관리 페이지에 접근하면
THE SYSTEM **MUST** 트리 구조로 메뉴 목록을 표시해야 한다

🟢 **[G-SFR-MN-002]** MVP _(confidence: 95%)_
WHEN 특정 메뉴를 선택하면 (`menuView`)
THE SYSTEM **MUST** 해당 메뉴의 상세 정보를 표시해야 한다

### 2.2 메뉴 등록/수정

🟢 **[G-SFR-MN-010]** MVP _(confidence: 95%)_
WHEN 관리자가 메뉴 등록을 요청하면
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 메뉴명 (필수)
- 상위 메뉴 (선택, 없으면 최상위)
- 메뉴 URL (필수)
- 정렬 순서 (자동 또는 수동)
- 사용 여부

🟢 **[G-SFR-MN-011]** MVP _(confidence: 95%)_
WHEN 메뉴 정렬 순서 변경을 요청하면 (`updateMenuSortOrdr`)
THE SYSTEM **MUST** Drag & Drop으로 순서를 변경할 수 있어야 한다

🟢 **[G-SFR-MN-012]** MVP _(confidence: 90%)_
WHEN 메뉴 삭제를 요청하면 (`deleteMenuInfo`)
THE SYSTEM **MUST** 하위 메뉴가 없는 경우에만 삭제해야 한다

### 2.3 메뉴 권한 관리

🟢 **[G-SFR-MN-020]** MVP _(confidence: 95%)_
WHEN 사용자가 메뉴에 접근하면 (`menuAccess`)
THE SYSTEM **MUST** 해당 사용자의 권한으로 접근 가능한지 확인해야 한다

🔵 **[G-SFR-MN-021]** Core _(confidence: 90%)_
WHEN 관리자가 홈페이지 메뉴를 수정하면 (`updateHmpgMenu`)
THE SYSTEM **SHOULD** 프론트엔드 메뉴에 반영해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-MN-*)

🟢 **[G-INR-MN-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/mn/menu/selectMenuList.do` | 메뉴 목록 (트리) |
| GET | `/apple/mn/menu/menuView.do` | 메뉴 상세 |
| POST | `/apple/mn/menu/updateMenuSortOrdr.do` | 메뉴 순서 변경 |
| GET | `/apple/mn/menu/selectMenuPreInfo.do` | 메뉴 미리보기 |
| POST | `/apple/mn/menu/deleteMenuInfo.do` | 메뉴 삭제 |
| GET | `/apple/mn/menu/insertMenuPage.do` | 메뉴 등록 화면 |
| POST | `/apple/mn/menu/insertMenuInfo.do` | 메뉴 등록 처리 |
| GET | `/apple/mn/menu/updateMenuPage.do` | 메뉴 수정 화면 |
| POST | `/apple/mn/menu/updateMenuInfoAjax.do` | 메뉴 수정 처리 |
| GET | `/apple/mn/menu/selectMenuListAjax.do` | 메뉴 목록 (AJAX) |
| POST | `/apple/mn/menu/updateHmpgMenu.do` | 홈페이지 메뉴 수정 |
| GET | `/{ctx}/mn/menu/menuAccess.do` | 메뉴 접근 체크 |

---

## 4. 데이터 요구사항 (G-DAR-MN-*)

🟢 **[G-DAR-MN-001]** MVP
```yaml
Menu:
  menu_no: integer (PK, 메뉴번호)
  menu_nm: string (메뉴명)
  upper_menu_no: integer (FK, 상위메뉴)
  menu_url: string (URL)
  menu_ordr: integer (정렬순서)
  menu_depth: integer (뎁스 1/2/3)
  use_yn: boolean (사용여부)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/mn/web/MnMenuController.java
Methods: 13
Confidence: 93% (AI refined from 67%)
```
