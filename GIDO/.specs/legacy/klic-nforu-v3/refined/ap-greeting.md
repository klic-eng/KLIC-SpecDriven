# 인사말 관리 (GtGrt)

---
module_id: "ap-greeting"
module_name: "인사말 관리"
module_name_en: "Greeting Management"
source_controller: "GtGrtController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
학교장/기관장 인사말을 관리하고 표시한다.

### 1.2 주요 기능
- 인사말 CRUD
- 인사말 파일(사진) 관리
- 템플릿 미리보기

---

## 2. 기능 요구사항 (G-SFR-GT-*)

### 2.1 인사말 목록 조회

🟢 **[G-SFR-GT-001]** MVP _(confidence: 95%)_
WHEN 관리자가 인사말 목록에 접근하면 (`selectGrtList`)
THE SYSTEM **MUST** 등록된 인사말 목록을 표시해야 한다
- 표시 항목: 제목, 인사자, 직위, 등록일

🟢 **[G-SFR-GT-002]** MVP _(confidence: 95%)_
WHEN 인사말 상세 정보를 조회하면 (`selectGrtInfo`)
THE SYSTEM **MUST** 해당 인사말의 전체 정보를 표시해야 한다

🟢 **[G-SFR-GT-003]** MVP _(confidence: 90%)_
WHEN 인사말 뷰 화면에 접근하면 (`selectGrtView`)
THE SYSTEM **MUST** 인사말을 시각적으로 표시해야 한다

### 2.2 인사말 등록

🟢 **[G-SFR-GT-010]** MVP _(confidence: 95%)_
WHEN 관리자가 인사말 등록 화면에 접근하면 (`insertGrtPage`)
THE SYSTEM **MUST** 인사말 등록 폼을 표시해야 한다

🟢 **[G-SFR-GT-011]** MVP _(confidence: 95%)_
WHEN 관리자가 인사말 등록을 요청하면 (via insertGrtPage POST)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 제목 (필수)
- 인사자명 (필수)
- 직위 (필수)
- 인사말 내용 (필수)
- 사진 (선택)

### 2.3 인사말 수정/삭제

🟢 **[G-SFR-GT-020]** MVP _(confidence: 95%)_
WHEN 관리자가 인사말 수정 화면에 접근하면 (`updateGrtPage`)
THE SYSTEM **MUST** 인사말 수정 폼을 표시해야 한다

🟢 **[G-SFR-GT-021]** MVP _(confidence: 95%)_
WHEN 관리자가 인사말 삭제를 요청하면 (`deleteGrtInfo`)
THE SYSTEM **MUST** 해당 인사말을 삭제해야 한다

### 2.4 파일 관리

🔵 **[G-SFR-GT-030]** Core _(confidence: 88%)_
WHEN 인사말 파일 다운로드를 요청하면 (`downloadGrtFile`)
THE SYSTEM **SHOULD** 첨부 파일(사진)을 다운로드해야 한다

🔵 **[G-SFR-GT-031]** Core _(confidence: 85%)_
WHEN 관리자가 인사말 파일 삭제를 요청하면 (`deleteGrtFile`)
THE SYSTEM **SHOULD** 첨부된 파일을 삭제해야 한다

### 2.5 템플릿 미리보기

🔵 **[G-SFR-GT-040]** Core _(confidence: 85%)_
WHEN 인사말 템플릿을 조회하면 (`selectGrtTmplatView`)
THE SYSTEM **SHOULD** 템플릿 미리보기를 표시해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-GT-*)

🟢 **[G-INR-GT-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/gt/grt/selectGrtList.do` | 인사말 목록 |
| GET | `/apple/gt/grt/selectGrtInfo.do` | 인사말 상세 |
| GET | `/{ctx}/gt/grt/selectGrtView.do` | 인사말 뷰 |
| GET | `/apple/gt/grt/insertGrtPage.do` | 등록 화면 |
| GET | `/apple/gt/grt/updateGrtPage.do` | 수정 화면 |
| POST | `/apple/gt/grt/deleteGrtInfo.do` | 인사말 삭제 |
| GET | `/apple/gt/grt/downloadGrtFile.do` | 파일 다운로드 |
| POST | `/apple/gt/grt/deleteGrtFile.do` | 파일 삭제 |
| GET | `/apple/ap/grt/selectGrtTmplatView.do` | 템플릿 미리보기 |

---

## 4. 데이터 요구사항 (G-DAR-GT-*)

🟢 **[G-DAR-GT-001]** MVP
```yaml
Greeting:
  grt_id: integer (PK, 인사말ID)
  grt_sj: string (제목)
  grt_cn: text (인사말내용)
  grtr_nm: string (인사자명)
  ofcps: string (직위)
  photo_file_id: string (FK, 사진파일ID)
  atch_file_id: string (FK, 첨부파일ID)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/gt/web/GtGrtController.java
Methods: 9
Confidence: 92% (AI refined from 64%)
```
