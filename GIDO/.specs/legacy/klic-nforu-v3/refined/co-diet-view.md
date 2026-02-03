# 급식 뷰 (DvDietView)

---
module_id: "co-diet-view"
module_name: "급식 뷰"
module_name_en: "Diet View"
source_controller: "DvDietViewController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
학교 급식 정보를 사용자에게 표시한다.

### 1.2 주요 기능
- 급식 캘린더 표시
- 급식 목록 조회
- 급식 상세 정보 표시

---

## 2. 기능 요구사항 (G-SFR-DV-*)

### 2.1 급식 캘린더

🟢 **[G-SFR-DV-001]** MVP _(confidence: 93%)_
WHEN 사용자가 급식 캘린더를 조회하면 (`selectDietCalendarView`)
THE SYSTEM **MUST** 월간 급식 캘린더를 표시해야 한다
- 월/주간 뷰 전환
- 급식 유형별 표시 (조식/중식/석식)
- 공휴일/휴일 표시

### 2.2 급식 목록

🟢 **[G-SFR-DV-010]** MVP _(confidence: 92%)_
WHEN 사용자가 급식 목록을 조회하면 (`selectDvList`)
THE SYSTEM **MUST** 급식 목록을 표시해야 한다
- 표시 항목: 날짜, 식단, 영양정보, 원산지
- 공휴일 정보 포함
- 날짜 범위 검색

### 2.3 급식 상세

🟢 **[G-SFR-DV-020]** MVP _(confidence: 92%)_
WHEN 사용자가 급식 상세를 조회하면 (`selectDietDetailView`)
THE SYSTEM **MUST** 급식 상세 정보를 표시해야 한다
- 메뉴 구성
- 칼로리 정보
- 알레르기 유발식품 표시
- 원산지 정보

---

## 3. 인터페이스 요구사항 (G-INR-DV-*)

🟢 **[G-INR-DV-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/dv/diet/selectDietCalendarView.do` | 급식 캘린더 |
| GET | `/{ctx}/dv/diet/selectDvList.do` | 급식 목록 |
| GET | `/{ctx}/dv/diet/selectDietDetailView.do` | 급식 상세 |

---

## 4. 데이터 요구사항 (G-DAR-DV-*)

🟢 **[G-DAR-DV-001]** MVP
```yaml
DietView:
  diet_id: integer (PK, 급식ID)
  diet_de: date (급식일자)
  diet_ty: string (급식유형: B/L/D)
  menu_nm: string (메뉴명)
  calorie: integer (칼로리)
  nutrtn_info: text (영양정보)
  orgplce_info: text (원산지정보)
  allergy_info: string (알레르기정보)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/co/dv/web/DvDietViewController.java
Methods: 3
Confidence: 91% (AI refined from 62%)
```
