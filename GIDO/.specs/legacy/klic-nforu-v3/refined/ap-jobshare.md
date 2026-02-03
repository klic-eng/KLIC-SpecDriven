# 업무분장/업무공유 관리 (JoJobShare)

---
module_id: "ap-jobshare"
module_name: "업무분장 관리"
module_name_en: "Job Share Management"
source_controller: "JoJobShareController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
조직의 업무분장 및 담당자 정보를 관리한다.

### 1.2 주요 기능
- 업무분장 CRUD
- 업무 담당자 관리
- 업무 유형 관리
- 업무 순서 관리
- 일괄 등록/파일 다운로드

---

## 2. 기능 요구사항 (G-SFR-JO-*)

### 2.1 업무분장 목록 조회

🟢 **[G-SFR-JO-001]** MVP _(confidence: 95%)_
WHEN 관리자가 업무분장 목록에 접근하면 (`selectJobShareList`)
THE SYSTEM **MUST** 업무분장 목록을 표시해야 한다
- 표시 항목: 업무명, 담당자, 부서, 연락처

🟢 **[G-SFR-JO-002]** MVP _(confidence: 90%)_
WHEN 업무분장 상세를 조회하면 (`selectJobShareView`)
THE SYSTEM **MUST** 업무분장 상세 정보를 표시해야 한다

🟢 **[G-SFR-JO-003]** MVP _(confidence: 95%)_
WHEN 업무분장 정보를 조회하면 (`selectJobShareInfo`)
THE SYSTEM **MUST** 업무 정보를 반환해야 한다

### 2.2 업무분장 등록

🟢 **[G-SFR-JO-010]** MVP _(confidence: 95%)_
WHEN 관리자가 업무분장 등록을 요청하면 (`insertJobShareInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 업무명 (필수)
- 업무 유형 (필수)
- 담당자 (필수)
- 연락처 (선택)
- 업무 내용 (선택)

🟢 **[G-SFR-JO-011]** MVP _(confidence: 90%)_
WHEN 관리자가 업무 담당자를 등록하면 (`insertJobChrgInfo`)
THE SYSTEM **MUST** 담당자 정보를 저장해야 한다

🔵 **[G-SFR-JO-012]** Core _(confidence: 88%)_
WHEN 관리자가 업무분장 일괄 등록을 요청하면 (`insertJobShareAll`)
THE SYSTEM **SHOULD** 엑셀 파일로 업무분장을 일괄 등록해야 한다

### 2.3 업무분장 수정

🟢 **[G-SFR-JO-020]** MVP _(confidence: 95%)_
WHEN 관리자가 업무 직위 수정을 요청하면 (`updateJobOfcpsInfo`)
THE SYSTEM **MUST** 직위 정보를 수정해야 한다

🟢 **[G-SFR-JO-021]** MVP _(confidence: 95%)_
WHEN 관리자가 담당자 수정을 요청하면 (`updateJobChrgInfo`)
THE SYSTEM **MUST** 담당자 정보를 수정해야 한다

### 2.4 업무 순서 관리

🟢 **[G-SFR-JO-030]** MVP _(confidence: 90%)_
WHEN 업무 순서를 조회하면 (`selectJobShareOrder`)
THE SYSTEM **MUST** 업무 표시 순서를 반환해야 한다

🟢 **[G-SFR-JO-031]** MVP _(confidence: 90%)_
WHEN 관리자가 업무 순서를 변경하면 (`updateJobShareOrdr`)
THE SYSTEM **MUST** 업무 표시 순서를 변경해야 한다

🟢 **[G-SFR-JO-032]** MVP _(confidence: 90%)_
WHEN 관리자가 담당자 순서를 변경하면 (`updateJobChrgOrdr`)
THE SYSTEM **MUST** 담당자 표시 순서를 변경해야 한다

### 2.5 업무 유형 관리

🟢 **[G-SFR-JO-040]** MVP _(confidence: 90%)_
WHEN 관리자가 업무 유형 화면에 접근하면 (`selectJobTypePage`)
THE SYSTEM **MUST** 업무 유형 목록을 표시해야 한다

🟢 **[G-SFR-JO-041]** MVP _(confidence: 90%)_
WHEN 관리자가 업무 유형을 수정하면 (`updateJobType`)
THE SYSTEM **MUST** 업무 유형 정보를 수정해야 한다

🔵 **[G-SFR-JO-042]** Core _(confidence: 85%)_
WHEN 업무 유형 템플릿을 조회하면 (`selectJobTypeTmplatView`)
THE SYSTEM **SHOULD** 템플릿 미리보기를 표시해야 한다

### 2.6 업무분장 삭제

🟢 **[G-SFR-JO-050]** MVP _(confidence: 95%)_
WHEN 관리자가 업무분장 삭제를 요청하면 (`deleteJobShareInfo`)
THE SYSTEM **MUST** 해당 업무분장을 삭제해야 한다

🟢 **[G-SFR-JO-051]** MVP _(confidence: 95%)_
WHEN 관리자가 담당자 삭제를 요청하면 (`deletejobChrgInfo`)
THE SYSTEM **MUST** 해당 담당자를 삭제해야 한다

### 2.7 파일 다운로드

🔵 **[G-SFR-JO-060]** Core _(confidence: 88%)_
WHEN 관리자가 업무분장 파일 다운로드를 요청하면 (`downloadJobShareFile`)
THE SYSTEM **SHOULD** 업무분장 파일을 다운로드해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-JO-*)

🟢 **[G-INR-JO-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/jo/jobshare/selectJobShareList.do` | 업무분장 목록 |
| GET | `/{ctx}/jo/jobshare/selectJobShareView.do` | 업무분장 상세 |
| GET | `/apple/jo/jobshare/selectJobTypePage.do` | 업무유형 화면 |
| POST | `/apple/jo/jobshare/updateJobType.do` | 업무유형 수정 |
| GET | `/apple/jo/jobshare/selectJobTypeTmplatView.do` | 유형 템플릿 |
| GET | `/apple/jo/jobshare/selectJobShareInfo.do` | 업무 정보 |
| GET | `/apple/jo/jobshare/selectJobShareOrder.do` | 업무 순서 |
| POST | `/apple/jo/jobshare/insertJobShareInfo.do` | 업무분장 등록 |
| POST | `/apple/jo/jobshare/insertJobChrgInfo.do` | 담당자 등록 |
| POST | `/apple/jo/jobshare/updateJobOfcpsInfo.do` | 직위 수정 |
| POST | `/apple/jo/jobshare/updateJobChrgInfo.do` | 담당자 수정 |
| POST | `/apple/jo/jobshare/updateJobShareOrdr.do` | 업무 순서 변경 |
| POST | `/apple/jo/jobshare/updateJobChrgOrdr.do` | 담당자 순서 변경 |
| POST | `/apple/jo/jobshare/deletejobChrgInfo.do` | 담당자 삭제 |
| POST | `/apple/jo/jobshare/deleteJobShareInfo.do` | 업무분장 삭제 |
| GET | `/apple/jo/jobshare/insertAllJobSharePage.do` | 일괄 등록 화면 |
| GET | `/apple/jo/jobshare/downloadJobShareFile.do` | 파일 다운로드 |
| POST | `/apple/jo/jobshare/insertJobShareAll.do` | 일괄 등록 |

---

## 4. 데이터 요구사항 (G-DAR-JO-*)

### 4.1 업무분장 테이블

🟢 **[G-DAR-JO-001]** MVP
```yaml
JobShare:
  job_id: integer (PK, 업무ID)
  job_nm: string (업무명)
  job_ty: string (업무유형)
  job_cn: text (업무내용)
  job_ordr: integer (순서)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

### 4.2 업무 담당자 테이블

🟢 **[G-DAR-JO-002]** MVP
```yaml
JobCharge:
  chrg_id: integer (PK, 담당자ID)
  job_id: integer (FK, 업무ID)
  mber_id: string (FK, 회원ID)
  ofcps: string (직위)
  telno: string (연락처)
  email: string (이메일)
  chrg_ordr: integer (순서)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/jo/web/JoJobShareController.java
Methods: 18
Confidence: 93% (AI refined from 65%)
```
