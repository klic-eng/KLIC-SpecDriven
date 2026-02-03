# 요청/신청 관리 (RmReqst)

---
module_id: "ap-request"
module_name: "요청/신청 관리"
module_name_en: "Request Management"
source_controller: "RmReqstController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시설 예약, 프로그램 신청 등 각종 요청/신청을 관리한다.

### 1.2 주요 기능
- 요청 CRUD
- 요청 승인/반려 처리
- 회원별 요청 관리
- 요청 현황 엑셀 다운로드

### 1.3 요청 유형
- 시설 예약 (facility)
- 프로그램 신청 (program)
- 일반 요청 (general)

---

## 2. 기능 요구사항 (G-SFR-RM-*)

### 2.1 요청 목록 조회

🟢 **[G-SFR-RM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 요청 관리 메인 페이지에 접근하면 (`main`)
THE SYSTEM **MUST** 요청 현황 대시보드를 표시해야 한다
- 대기중, 승인, 반려 건수 표시

🟢 **[G-SFR-RM-002]** MVP _(confidence: 95%)_
WHEN 서브메뉴별 요청 목록을 조회하면 (`selectReqstSmList`)
THE SYSTEM **MUST** 요청 유형별 목록을 표시해야 한다
- 표시 항목: 요청자, 요청유형, 요청일, 상태

### 2.2 요청 등록

🟢 **[G-SFR-RM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 요청 등록 화면에 접근하면 (`insertPage`)
THE SYSTEM **MUST** 요청 등록 폼을 표시해야 한다

🟢 **[G-SFR-RM-011]** MVP _(confidence: 95%)_
WHEN 관리자가 요청을 등록하면 (`reqstInsert`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 요청 유형 (필수)
- 요청 제목 (필수)
- 요청 내용 (필수)
- 요청자 정보 (필수)
- 희망일시 (선택)

🟢 **[G-SFR-RM-012]** MVP _(confidence: 90%)_
WHEN 회원 정보와 함께 요청을 등록하면 (`insertReqstMberInfo`)
THE SYSTEM **MUST** 회원 정보를 연결하여 요청을 저장해야 한다

### 2.3 요청 상세/수정

🟢 **[G-SFR-RM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 요청 상세를 조회하면 (`viewPage`)
THE SYSTEM **MUST** 요청의 전체 정보를 표시해야 한다

🟢 **[G-SFR-RM-021]** MVP _(confidence: 95%)_
WHEN 관리자가 요청 수정 화면에 접근하면 (`updatePage`)
THE SYSTEM **MUST** 수정 가능한 폼을 표시해야 한다

🟢 **[G-SFR-RM-022]** MVP _(confidence: 95%)_
WHEN 관리자가 요청을 수정하면 (`reqstUpdate`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-RM-023]** MVP _(confidence: 95%)_
WHEN 관리자가 요청을 삭제하면 (`reqstDelete`)
THE SYSTEM **MUST** 해당 요청을 삭제해야 한다

### 2.4 요청 승인/반려

🟢 **[G-SFR-RM-030]** MVP _(confidence: 95%)_
WHEN 관리자가 요청을 승인하면 (`updateReqstConfmApprove`)
THE SYSTEM **MUST** 요청 상태를 '승인'으로 변경해야 한다

🟢 **[G-SFR-RM-031]** MVP _(confidence: 95%)_
WHEN 관리자가 요청을 반려하면 (`updateReqstConfmReject`)
THE SYSTEM **MUST** 요청 상태를 '반려'로 변경해야 한다
- 반려 사유 입력 필수

🔵 **[G-SFR-RM-032]** Core _(confidence: 88%)_
WHEN 관리자가 처리 상태를 확인하면 (`sttusPage`)
THE SYSTEM **SHOULD** 요청 처리 현황을 표시해야 한다

### 2.5 엑셀 다운로드

🔵 **[G-SFR-RM-040]** Core _(confidence: 88%)_
WHEN 관리자가 요청 목록 엑셀 다운로드를 요청하면 (`reqstExcelDownload`)
THE SYSTEM **SHOULD** 요청 목록을 엑셀 파일로 제공해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-RM-*)

🟢 **[G-INR-RM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/rm/reqst/main.do` | 메인 대시보드 |
| GET | `/apple/rm/reqst/selectReqstSmList.do` | 서브메뉴 목록 |
| GET | `/apple/rm/reqst/insertPage.do` | 등록 화면 |
| POST | `/apple/rm/reqst/reqstInsert.do` | 요청 등록 |
| POST | `/apple/rm/reqst/insertReqstMberInfo.do` | 회원+요청 등록 |
| GET | `/apple/rm/reqst/viewPage.do` | 요청 상세 |
| GET | `/apple/rm/reqst/updatePage.do` | 수정 화면 |
| POST | `/apple/rm/reqst/reqstUpdate.do` | 요청 수정 |
| POST | `/apple/rm/reqst/reqstDelete.do` | 요청 삭제 |
| POST | `/apple/rm/reqst/updateReqstConfmApprove.do` | 요청 승인 |
| POST | `/apple/rm/reqst/updateReqstConfmReject.do` | 요청 반려 |
| GET | `/apple/rm/reqst/sttusPage.do` | 처리 현황 |
| GET | `/apple/rm/reqst/reqstExcelDownload.do` | 엑셀 다운로드 |

---

## 4. 데이터 요구사항 (G-DAR-RM-*)

🟢 **[G-DAR-RM-001]** MVP
```yaml
Request:
  reqst_id: integer (PK, 요청ID)
  reqst_ty: string (요청유형: facility/program/general)
  reqst_sj: string (요청 제목)
  reqst_cn: text (요청 내용)
  reqst_dt: datetime (요청일시)
  hope_dt: datetime (희망일시)
  sttus: string (상태: pending/approved/rejected)
  reject_resn: string (반려사유)
  mber_id: string (FK, 요청자ID)
  process_dt: datetime (처리일시)
  sys_id: string (시스템ID)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/rm/web/RmReqstController.java
Methods: 13
Confidence: 92% (AI refined from 65%)
```
