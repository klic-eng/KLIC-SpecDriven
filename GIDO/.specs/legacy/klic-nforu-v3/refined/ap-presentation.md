# 프레젠테이션/발표자료 관리 (PnPresnatn)

---
module_id: "ap-presentation"
module_name: "프레젠테이션 관리"
module_name_en: "Presentation Management"
source_controller: "PnPresnatnController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
프레젠테이션/발표자료를 업로드하고 관리하며, 결과를 기록한다.

### 1.2 주요 기능
- 프레젠테이션 CRUD
- 발표 결과 등록
- 홈페이지별 프레젠테이션 관리
- 엑셀 다운로드

---

## 2. 기능 요구사항 (G-SFR-PN-*)

### 2.1 프레젠테이션 목록 조회

🟢 **[G-SFR-PN-001]** MVP _(confidence: 95%)_
WHEN 관리자가 프레젠테이션 목록에 접근하면 (`selectPresnatnMainList`)
THE SYSTEM **MUST** 프레젠테이션 목록을 표시해야 한다
- 표시 항목: 제목, 발표자, 발표일, 상태

🟢 **[G-SFR-PN-002]** MVP _(confidence: 90%)_
WHEN 홈페이지별 프레젠테이션을 조회하면 (`selectPresnatnHmpgList`)
THE SYSTEM **MUST** 해당 홈페이지의 프레젠테이션을 표시해야 한다

🟢 **[G-SFR-PN-003]** MVP _(confidence: 90%)_
WHEN 프레젠테이션 검색 화면에 접근하면 (`selectPresnatnSrchPage`)
THE SYSTEM **MUST** 검색 폼을 표시해야 한다

🟢 **[G-SFR-PN-004]** MVP _(confidence: 90%)_
WHEN 프레젠테이션을 검색하면 (`selectPresnatnSrchList`)
THE SYSTEM **MUST** 검색 조건에 맞는 결과를 반환해야 한다

### 2.2 프레젠테이션 등록/수정/삭제

🟢 **[G-SFR-PN-010]** MVP _(confidence: 95%)_
WHEN 관리자가 프레젠테이션 등록을 요청하면 (`insertPresnatnInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 제목 (필수)
- 발표자 (필수)
- 발표일 (필수)
- 첨부파일 (선택)
- 내용 (선택)

🟢 **[G-SFR-PN-011]** MVP _(confidence: 95%)_
WHEN 관리자가 프레젠테이션 수정을 요청하면 (`updatePresnatnInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-PN-012]** MVP _(confidence: 95%)_
WHEN 관리자가 프레젠테이션 삭제를 요청하면 (`deletePresnatnInfo`)
THE SYSTEM **MUST** 해당 프레젠테이션을 삭제해야 한다

### 2.3 발표 결과 관리

🔵 **[G-SFR-PN-020]** Core _(confidence: 88%)_
WHEN 발표 결과 업로드 화면에 접근하면 (`uploadPresnatnResultPage`)
THE SYSTEM **SHOULD** 결과 업로드 폼을 표시해야 한다

🔵 **[G-SFR-PN-021]** Core _(confidence: 88%)_
WHEN 발표 결과를 업로드하면 (`uploadPresnatnResultList`)
THE SYSTEM **SHOULD** 결과 파일을 저장해야 한다

🔵 **[G-SFR-PN-022]** Core _(confidence: 88%)_
WHEN 발표 결과를 조회하면 (`presnatnResultView`)
THE SYSTEM **SHOULD** 결과 정보를 표시해야 한다

🔵 **[G-SFR-PN-023]** Core _(confidence: 85%)_
WHEN 발표 결과를 삭제하면 (`deletePresnatnResultList`)
THE SYSTEM **SHOULD** 결과 데이터를 삭제해야 한다

### 2.4 엑셀 다운로드

🔵 **[G-SFR-PN-030]** Core _(confidence: 88%)_
WHEN 관리자가 프레젠테이션 목록 엑셀 다운로드를 요청하면 (`dwldPresnatnInfoToExcel`)
THE SYSTEM **SHOULD** 프레젠테이션 목록을 엑셀 파일로 제공해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-PN-*)

🟢 **[G-INR-PN-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/pn/presnatn/selectPresnatnMainList.do` | 메인 목록 |
| GET | `/{ctx}/pn/presnatn/selectPresnatnHmpgList.do` | 홈페이지별 목록 |
| GET | `/apple/pn/presnatn/{type}PresnatnPage.do` | 등록/수정 화면 |
| POST | `/apple/pn/presnatn/{type}PresnatnInfo.do` | 등록/수정/삭제 |
| GET | `/{ctx}/pn/presnatn/selectPresnatnSrchPage.do` | 검색 화면 |
| GET | `/{ctx}/pn/presnatn/selectPresnatnSrchList.do` | 검색 결과 |
| POST | `/apple/pn/presnatn/deletePresnatnResultList.do` | 결과 삭제 |
| GET | `/apple/pn/presnatn/uploadPresnatnResultPage.do` | 결과 업로드 화면 |
| GET | `/apple/pn/presnatn/presnatnResultView.do` | 결과 조회 |
| GET | `/apple/pn/presnatn/dwldPresnatnInfoToExcel.do` | 엑셀 다운로드 |
| POST | `/apple/pn/presnatn/uploadPresnatnResultList.do` | 결과 업로드 |

---

## 4. 데이터 요구사항 (G-DAR-PN-*)

🟢 **[G-DAR-PN-001]** MVP
```yaml
Presentation:
  presnatn_id: integer (PK, 프레젠테이션ID)
  presnatn_sj: string (제목)
  presnatn_cn: text (내용)
  presntr: string (발표자)
  presnt_dt: date (발표일)
  atch_file_id: string (FK, 첨부파일ID)
  hmpg_id: integer (FK, 홈페이지ID)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

### 4.2 발표 결과 테이블

🔵 **[G-DAR-PN-002]** Core
```yaml
PresentationResult:
  result_id: integer (PK, 결과ID)
  presnatn_id: integer (FK, 프레젠테이션ID)
  result_cn: text (결과내용)
  result_file_id: string (FK, 결과파일ID)
  regist_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/pn/web/PnPresnatnController.java
Methods: 11
Confidence: 92% (AI refined from 63%)
```
