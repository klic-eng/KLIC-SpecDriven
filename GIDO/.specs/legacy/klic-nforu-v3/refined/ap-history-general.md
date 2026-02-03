# 연혁 관리 (History/Chronicle)

---
module_id: "ap-history-general"
module_name: "연혁 관리"
module_name_en: "History/Chronicle Management"
source_controller: "HmHistController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
기관/학교의 연혁(역사) 정보를 관리한다.

### 1.2 주요 기능
- 연혁 CRUD
- 연혁 엑셀 일괄 등록
- 시스템별 연혁 조회

---

## 2. 기능 요구사항 (G-SFR-HM-*)

### 2.1 연혁 조회

🟢 **[G-SFR-HM-001]** MVP _(confidence: 93%)_
WHEN 관리자가 연혁 관리 화면에 접근하면 (`histMain`)
THE SYSTEM **MUST** 연혁 목록을 표시해야 한다
- 시간순 정렬
- 연도별 그룹핑

🟢 **[G-SFR-HM-002]** MVP _(confidence: 92%)_
WHEN 사용자가 연혁을 조회하면 (`selectHistList`)
THE SYSTEM **MUST** 연혁 목록을 표시해야 한다
- 표시 항목: 날짜, 내용

🔵 **[G-SFR-HM-003]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 연혁을 조회하면 (`selectHistSmList`)
THE SYSTEM **SHOULD** 전체 시스템 연혁을 표시해야 한다

### 2.2 연혁 등록

🟢 **[G-SFR-HM-010]** MVP _(confidence: 93%)_
WHEN 관리자가 연혁을 등록하면 (`insertHistInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 날짜 (필수)
- 내용 (필수)

### 2.3 연혁 수정/삭제

🟢 **[G-SFR-HM-020]** MVP _(confidence: 92%)_
WHEN 관리자가 연혁을 수정하면 (`updateHistInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-HM-021]** MVP _(confidence: 92%)_
WHEN 관리자가 연혁을 삭제하면 (`deleteHistInfo`)
THE SYSTEM **MUST** 해당 연혁을 삭제해야 한다
- 단일/복수 삭제 지원

### 2.4 엑셀 일괄 등록

🔵 **[G-SFR-HM-030]** Core _(confidence: 88%)_
WHEN 관리자가 엑셀 업로드 화면에 접근하면 (`excelUploadPage`)
THE SYSTEM **SHOULD** 엑셀 업로드 폼을 표시해야 한다

🔵 **[G-SFR-HM-031]** Core _(confidence: 88%)_
WHEN 관리자가 엑셀 파일을 업로드하면 (`excelUpload`)
THE SYSTEM **SHOULD** 연혁을 일괄 등록해야 한다
- 파일명 검증: "연혁_일괄등록양식" 포함
- 확장자 검증: xlsx만 허용
- 컬럼: 날짜, 내용

🔵 **[G-SFR-HM-032]** Core _(confidence: 87%)_
WHEN 관리자가 엑셀 양식을 다운로드하면 (`excelUploadFile`)
THE SYSTEM **SHOULD** 엑셀 양식 파일을 제공해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-HM-*)

🟢 **[G-INR-HM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/hm/hist/histMain.do` | 연혁 관리 화면 |
| GET | `/apple/hm/hist/selectHistSmList.do` | 시스템별 연혁 |
| GET | `/apple/hm/hist/selectHistSmListCount.do` | 검색 건수 |
| GET | `/{ctx}/hm/hist/selectHistList.do` | 연혁 조회 (사용자) |
| POST | `/apple/hm/hist/insertHistInfo.do` | 연혁 등록 |
| POST | `/apple/hm/hist/updateHistInfo.do` | 연혁 수정 |
| POST | `/apple/hm/hist/deleteHistInfo.do` | 연혁 삭제 |
| GET | `/apple/hm/hist/excelUploadPage.do` | 엑셀 업로드 화면 |
| POST | `/apple/hm/hist/excelUpload.do` | 엑셀 업로드 |
| GET | `/apple/hm/hist/excelUploadFile.do` | 엑셀 양식 다운로드 |

---

## 4. 데이터 요구사항 (G-DAR-HM-*)

🟢 **[G-DAR-HM-001]** MVP
```yaml
History:
  hist_sn: integer (PK, 연혁순번)
  sys_id: string (FK, 시스템ID)
  hist_dt: date (연혁날짜)
  hist_cn: text (연혁내용)
  wrter_id: string (FK, 작성자ID)
  wrter_ip: string (작성자IP)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/hm/web/HmHistController.java
Methods: 10
Confidence: 92% (AI refined from 63%)
```
