# 급식 관리 (DiDiet)

---
module_id: "ap-diet"
module_name: "급식 관리"
module_name_en: "Diet (Meal) Management"
source_controller: "DiDietController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
학교 급식 정보를 관리하고 캘린더 형태로 표시한다.

### 1.2 주요 기능
- 급식 CRUD (등록/조회/수정/삭제)
- 급식 유형 관리 (조식/중식/석식)
- 캘린더 뷰
- 일괄 삭제

### 1.3 급식 유형
- 조식 (breakfast)
- 중식 (lunch)
- 석식 (dinner)
- 간식 (snack)

---

## 2. 기능 요구사항 (G-SFR-DI-*)

### 2.1 급식 목록 조회

🟢 **[G-SFR-DI-001]** MVP _(confidence: 95%)_
WHEN 관리자가 급식 관리 페이지에 접근하면 (`selectDietManage`)
THE SYSTEM **MUST** 캘린더 형태로 급식 정보를 표시해야 한다

🟢 **[G-SFR-DI-002]** MVP _(confidence: 95%)_
WHEN 시스템별 급식 목록을 조회하면 (`selectDietSysList`)
THE SYSTEM **MUST** 해당 시스템의 급식만 표시해야 한다

🟢 **[G-SFR-DI-003]** MVP _(confidence: 90%)_
WHEN 급식 목록을 AJAX로 조회하면 (`selectDietList`)
THE SYSTEM **MUST** 급식 데이터를 JSON으로 반환해야 한다

🟢 **[G-SFR-DI-004]** MVP _(confidence: 95%)_
WHEN 급식 상세 정보를 조회하면 (`selectDietInfo`)
THE SYSTEM **MUST** 해당 급식의 전체 정보를 표시해야 한다

### 2.2 급식 등록

🟢 **[G-SFR-DI-010]** MVP _(confidence: 95%)_
WHEN 관리자가 급식 등록을 요청하면 (`insertDietInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 급식일 (필수)
- 급식 유형 (필수)
- 메뉴 내용 (필수)
- 칼로리 (선택)
- 알레르기 정보 (선택)

### 2.3 급식 수정/삭제

🟢 **[G-SFR-DI-020]** MVP _(confidence: 95%)_
WHEN 관리자가 급식 수정을 요청하면 (`updateDietInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-DI-021]** MVP _(confidence: 95%)_
WHEN 관리자가 급식 삭제를 요청하면 (`deleteDietInfo`)
THE SYSTEM **MUST** 해당 급식을 삭제해야 한다

🔵 **[G-SFR-DI-022]** Core _(confidence: 88%)_
WHEN 관리자가 급식 일괄 삭제를 요청하면 (`deleteDietAllInfo`)
THE SYSTEM **SHOULD** 선택된 급식을 일괄 삭제해야 한다

### 2.4 급식 유형 관리

🔵 **[G-SFR-DI-030]** Core _(confidence: 90%)_
WHEN 관리자가 급식 유형 등록을 요청하면 (`insertDietTyInfo`)
THE SYSTEM **SHOULD** 급식 유형을 추가해야 한다

🔵 **[G-SFR-DI-031]** Core _(confidence: 88%)_
WHEN 관리자가 급식 유형 수정을 요청하면 (`updateDietTyInfo`)
THE SYSTEM **SHOULD** 급식 유형 정보를 수정해야 한다

🔵 **[G-SFR-DI-032]** Core _(confidence: 85%)_
WHEN 관리자가 급식 유형 순서를 변경하면 (`updateDietTyOrdr`)
THE SYSTEM **SHOULD** 급식 유형 표시 순서를 변경해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-DI-*)

🟢 **[G-INR-DI-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/di/diet/selectDietSysList.do` | 시스템별 급식 |
| GET | `/apple/di/diet/selectDietManage.do` | 급식 관리 화면 |
| GET | `/apple/di/diet/dietInsertPage.do` | 등록 화면 |
| POST | `/apple/di/diet/insertDietInfo.do` | 급식 등록 |
| GET | `/apple/di/diet/selectDietInfo.do` | 급식 상세 |
| POST | `/apple/di/diet/updateDietInfo.do` | 급식 수정 |
| POST | `/apple/di/diet/deleteDietInfo.do` | 급식 삭제 |
| POST | `/apple/di/diet/deleteDietAllInfo.do` | 일괄 삭제 |
| GET | `/apple/di/diet/selectDietList.do` | 급식 목록 (AJAX) |
| GET | `/apple/di/diet/dietTyUpdatePage.do` | 유형 수정 화면 |
| POST | `/apple/di/diet/insertDietTyInfo.do` | 유형 등록 |
| POST | `/apple/di/diet/updateDietTyInfo.do` | 유형 수정 |
| POST | `/apple/di/diet/updateDietTyOrdr.do` | 유형 순서 변경 |

---

## 4. 데이터 요구사항 (G-DAR-DI-*)

### 4.1 급식 테이블

🟢 **[G-DAR-DI-001]** MVP
```yaml
Diet:
  diet_id: integer (PK, 급식ID)
  diet_dt: date (급식일)
  diet_ty: string (유형: breakfast/lunch/dinner/snack)
  menu_cn: text (메뉴 내용)
  calorie: integer (칼로리 kcal)
  allergy_info: string (알레르기 정보)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

### 4.2 급식 유형 테이블

🔵 **[G-DAR-DI-002]** Core
```yaml
DietType:
  diet_ty_code: string (PK, 유형코드)
  diet_ty_nm: string (유형명)
  diet_ty_ordr: integer (순서)
  use_yn: boolean (사용여부)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/di/web/DiDietController.java
Methods: 13
Confidence: 92% (AI refined from 64%)
```
