# 저작권신고 관리 (Copyright Report)

---
module_id: "ap-copyright"
module_name: "저작권신고 관리"
module_name_en: "Copyright Report Management"
source_controller: "InCpyrhtController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
저작권 침해 신고 접수인 정보를 관리한다.

### 1.2 주요 기능
- 저작권신고 접수인 CRUD
- 시스템별 저작권신고 조회

---

## 2. 기능 요구사항 (G-SFR-CPR-*)

### 2.1 저작권신고 조회

🟢 **[G-SFR-CPR-001]** MVP _(confidence: 92%)_
WHEN 관리자가 저작권신고 목록을 조회하면 (`selectCpyrhtList`)
THE SYSTEM **MUST** 저작권신고 접수인 목록을 표시해야 한다
- 표시 항목: 담당자명, 전화번호, 이메일, 팩스

🔵 **[G-SFR-CPR-002]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 저작권신고를 조회하면 (`selectCpyrhtSysList`)
THE SYSTEM **SHOULD** 전체 시스템 저작권신고 접수인을 표시해야 한다

### 2.2 저작권신고 등록

🟢 **[G-SFR-CPR-010]** MVP _(confidence: 92%)_
WHEN 관리자가 저작권신고 접수인을 등록하면 (`insertCpyrhtInfo`)
THE SYSTEM **MUST** 다음 정보를 저장해야 한다:
- 담당자명 (필수)
- 전화번호
- 이메일
- 팩스

### 2.3 저작권신고 수정/삭제

🟢 **[G-SFR-CPR-020]** MVP _(confidence: 91%)_
WHEN 관리자가 저작권신고 접수인을 수정하면 (`updateCpyrhtInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-CPR-021]** MVP _(confidence: 91%)_
WHEN 관리자가 저작권신고 접수인을 삭제하면 (`deleteCpyrhtInfo`)
THE SYSTEM **MUST** 해당 접수인 정보를 삭제해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-CPR-*)

🟢 **[G-INR-CPR-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/in/cpyrht/selectCpyrhtSysList.do` | 시스템별 저작권신고 |
| GET | `/apple/in/cpyrht/selectCpyrhtList.do` | 저작권신고 목록 |
| POST | `/apple/in/cpyrht/insertCpyrhtInfo.do` | 접수인 등록 |
| POST | `/apple/in/cpyrht/updateCpyrhtInfo.do` | 접수인 수정 |
| POST | `/apple/in/cpyrht/deleteCpyrhtInfo.do` | 접수인 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-CPR-*)

🟢 **[G-DAR-CPR-001]** MVP
```yaml
CopyrightReport:
  cpyrht_sn: integer (PK, 저작권신고순번)
  sys_id: string (FK, 시스템ID)
  charger_nm: string (담당자명)
  telno: string (전화번호)
  email: string (이메일)
  fax: string (팩스)
  creat_dt: datetime (등록일)
  updt_dt: datetime (수정일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/in/web/InCpyrhtController.java
Methods: 5
Confidence: 91% (AI refined from 64%)
```
