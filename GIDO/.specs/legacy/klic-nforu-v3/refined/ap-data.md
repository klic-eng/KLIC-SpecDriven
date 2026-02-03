# 자료 관리 (DtDta)

---
module_id: "ap-data"
module_name: "자료 관리"
module_name_en: "Data/Resource Management"
source_controller: "DtDtaController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
각종 자료(문서, 서식, 양식 등)를 업로드하고 관리한다.

### 1.2 주요 기능
- 자료 CRUD
- 시스템별 자료 관리
- 파일 업로드/다운로드

---

## 2. 기능 요구사항 (G-SFR-DT-*)

### 2.1 자료 목록 조회

🟢 **[G-SFR-DT-001]** MVP _(confidence: 95%)_
WHEN 관리자가 자료 관리 페이지에 접근하면 (`selectDtaSysList`)
THE SYSTEM **MUST** 시스템별 자료 목록을 표시해야 한다

🟢 **[G-SFR-DT-002]** MVP _(confidence: 95%)_
WHEN 자료 목록을 조회하면 (`selectDtaList`)
THE SYSTEM **MUST** 등록된 자료를 표시해야 한다
- 표시 항목: 자료명, 분류, 파일, 등록일, 조회수

🟢 **[G-SFR-DT-003]** MVP _(confidence: 95%)_
WHEN 자료 상세 정보를 조회하면 (`selectDtaInfo`)
THE SYSTEM **MUST** 해당 자료의 전체 정보를 표시해야 한다

### 2.2 자료 등록

🟢 **[G-SFR-DT-010]** MVP _(confidence: 95%)_
WHEN 관리자가 자료 등록 화면에 접근하면 (`insertDtaPage`)
THE SYSTEM **MUST** 자료 등록 폼을 표시해야 한다

🟢 **[G-SFR-DT-011]** MVP _(confidence: 95%)_
WHEN 관리자가 자료 등록을 요청하면 (`insertDtaInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 자료명 (필수)
- 자료 분류 (필수)
- 첨부 파일 (필수)
- 자료 설명 (선택)
- 공개 여부 (기본: 공개)

### 2.3 자료 수정/삭제

🟢 **[G-SFR-DT-020]** MVP _(confidence: 95%)_
WHEN 관리자가 자료 수정 화면에 접근하면 (`updateDtaPage`)
THE SYSTEM **MUST** 수정 폼을 표시해야 한다

🟢 **[G-SFR-DT-021]** MVP _(confidence: 95%)_
WHEN 관리자가 자료 수정을 요청하면 (`updateDtaInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-DT-022]** MVP _(confidence: 95%)_
WHEN 관리자가 자료 삭제를 요청하면 (`deleteDtaInfo`)
THE SYSTEM **MUST** 해당 자료를 삭제해야 한다
- 첨부 파일도 함께 삭제

---

## 3. 인터페이스 요구사항 (G-INR-DT-*)

🟢 **[G-INR-DT-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/dt/dta/selectDtaSysList.do` | 시스템별 목록 |
| GET | `/apple/dt/dta/selectDtaList.do` | 자료 목록 |
| GET | `/apple/dt/dta/selectDtaInfo.do` | 자료 상세 |
| GET | `/apple/dt/dta/insertDtaPage.do` | 등록 화면 |
| POST | `/apple/dt/dta/insertDtaInfo.do` | 자료 등록 |
| GET | `/apple/dt/dta/updateDtaPage.do` | 수정 화면 |
| POST | `/apple/dt/dta/updateDtaInfo.do` | 자료 수정 |
| POST | `/apple/dt/dta/deleteDtaInfo.do` | 자료 삭제 |

---

## 4. 데이터 요구사항 (G-DAR-DT-*)

🟢 **[G-DAR-DT-001]** MVP
```yaml
Data:
  dta_id: integer (PK, 자료ID)
  dta_nm: string (자료명)
  dta_cl: string (자료분류)
  dta_dc: text (자료설명)
  atch_file_id: string (FK, 첨부파일ID)
  rdcnt: integer (조회수)
  othbc_yn: boolean (공개여부)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
  updt_dt: datetime (수정일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/dt/web/DtDtaController.java
Methods: 8
Confidence: 92% (AI refined from 63%)
```
