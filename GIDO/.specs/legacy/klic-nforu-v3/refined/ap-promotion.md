# 프로모션/홍보 관리 (PhPrmot)

---
module_id: "ap-promotion"
module_name: "프로모션/홍보 관리"
module_name_en: "Promotion Management"
source_controller: "PhPrmotController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
홈페이지 프로모션/홍보 콘텐츠를 관리하고 복구 기능을 제공한다.

### 1.2 주요 기능
- 프로모션 목록 조회
- 프로모션 정보 수정
- 일괄 수정
- 삭제된 프로모션 복구

---

## 2. 기능 요구사항 (G-SFR-PH-*)

### 2.1 프로모션 목록 조회

🟢 **[G-SFR-PH-001]** MVP _(confidence: 95%)_
WHEN 관리자가 프로모션 관리 페이지에 접근하면 (`selectHmpgPrmotList`)
THE SYSTEM **MUST** 홈페이지별 프로모션 목록을 표시해야 한다

🟢 **[G-SFR-PH-002]** MVP _(confidence: 95%)_
WHEN 프로모션 목록을 조회하면 (`selectPrmotList`)
THE SYSTEM **MUST** 등록된 프로모션을 표시해야 한다
- 표시 항목: 프로모션명, 기간, 상태, 대상

🟢 **[G-SFR-PH-003]** MVP _(confidence: 90%)_
WHEN 프로모션 헤더 정보를 조회하면 (`selectPhHeaderInfo`)
THE SYSTEM **MUST** 프로모션 요약 정보를 반환해야 한다

### 2.2 프로모션 수정

🟢 **[G-SFR-PH-010]** MVP _(confidence: 95%)_
WHEN 관리자가 프로모션 수정을 요청하면 (`updatePrmotInfo`)
THE SYSTEM **MUST** 다음 정보를 수정할 수 있어야 한다:
- 프로모션명
- 프로모션 기간 (시작일/종료일)
- 대상 (전체/특정그룹)
- 내용
- 사용여부

🟢 **[G-SFR-PH-011]** MVP _(confidence: 90%)_
WHEN 관리자가 프로모션 일괄 수정을 요청하면 (`updateAllPrmotInfo`)
THE SYSTEM **MUST** 선택된 프로모션을 일괄 수정해야 한다

### 2.3 프로모션 복구

🔵 **[G-SFR-PH-020]** Core _(confidence: 88%)_
WHEN 관리자가 삭제된 프로모션 복구를 요청하면 (`updatePrmotRecovryInfo`)
THE SYSTEM **SHOULD** 삭제된 프로모션을 복구해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-PH-*)

🟢 **[G-INR-PH-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/ph/prmot/selectHmpgPrmotList.do` | 홈페이지별 목록 |
| GET | `/apple/ph/prmot/selectPrmotList.do` | 프로모션 목록 |
| GET | `/apple/ph/prmot/selectPhHeaderInfo.do` | 헤더 정보 |
| POST | `/apple/ph/prmot/updatePrmotInfo.do` | 프로모션 수정 |
| POST | `/apple/ph/prmot/updateAllPrmotInfo.do` | 일괄 수정 |
| POST | `/apple/ph/prmot/updatePrmotRecovryInfo.do` | 프로모션 복구 |

---

## 4. 데이터 요구사항 (G-DAR-PH-*)

🟢 **[G-DAR-PH-001]** MVP
```yaml
Promotion:
  prmot_id: integer (PK, 프로모션ID)
  prmot_nm: string (프로모션명)
  prmot_cn: text (프로모션 내용)
  begin_dt: date (시작일)
  end_dt: date (종료일)
  trget_ty: string (대상유형: all/group)
  trget_id: string (대상ID)
  use_yn: boolean (사용여부)
  del_yn: boolean (삭제여부)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/ph/web/PhPrmotController.java
Methods: 6
Confidence: 91% (AI refined from 62%)
```
