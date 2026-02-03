# 게시글 관리 (NANtt)

---
module_id: "co-article"
module_name: "게시글 관리"
module_name_en: "Article Management"
source_controller: "NANttController.java"
status: refined
confidence: 94%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
홈페이지 게시글의 CRUD 및 파일 관리를 수행한다.

### 1.2 주요 기능
- 게시글 CRUD
- 답변 게시글 관리
- 파일 업로드/다운로드
- 승인 처리
- RSS 피드

---

## 2. 기능 요구사항 (G-SFR-NA-*)

### 2.1 게시글 목록 조회

🟢 **[G-SFR-NA-001]** MVP _(confidence: 95%)_
WHEN 사용자가 게시판에 접근하면 (`selectNttList`)
THE SYSTEM **MUST** 게시글 목록을 표시해야 한다
- 표시 항목: 제목, 작성자, 작성일, 조회수, 첨부파일
- 페이징 처리
- 검색 기능

### 2.2 게시글 상세 조회

🟢 **[G-SFR-NA-010]** MVP _(confidence: 95%)_
WHEN 사용자가 게시글 상세를 조회하면 (`selectNttInfo`)
THE SYSTEM **MUST** 게시글 전체 내용을 표시해야 한다
- 조회수 증가
- 첨부파일 목록 표시

🟢 **[G-SFR-NA-011]** MVP _(confidence: 90%)_
WHEN 게시글 내용만 조회하면 (`selectNttCnInfo`)
THE SYSTEM **MUST** 게시글 본문만 반환해야 한다

### 2.3 게시글 등록

🟢 **[G-SFR-NA-020]** MVP _(confidence: 95%)_
WHEN 사용자가 게시글 등록 화면에 접근하면 (`insertNttPage`)
THE SYSTEM **MUST** 게시글 등록 폼을 표시해야 한다

🟢 **[G-SFR-NA-021]** MVP _(confidence: 95%)_
WHEN 사용자가 게시글을 등록하면 (`insertNttInfo`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 제목 (필수)
- 내용 (필수)
- 첨부파일 (선택)
- 공지여부 (선택)

### 2.4 게시글 수정/삭제

🟢 **[G-SFR-NA-030]** MVP _(confidence: 95%)_
WHEN 사용자가 게시글 수정 화면에 접근하면 (`updateNttPage`)
THE SYSTEM **MUST** 게시글 수정 폼을 표시해야 한다

🟢 **[G-SFR-NA-031]** MVP _(confidence: 95%)_
WHEN 사용자가 게시글을 수정하면 (`updateNttInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-NA-032]** MVP _(confidence: 95%)_
WHEN 사용자가 게시글을 삭제하면 (`deleteNttInfo`)
THE SYSTEM **MUST** 해당 게시글을 삭제해야 한다

### 2.5 답변 게시글

🔵 **[G-SFR-NA-040]** Core _(confidence: 88%)_
WHEN 사용자가 답변을 등록하면 (`insertNttAnswer`)
THE SYSTEM **SHOULD** 답변 게시글을 저장해야 한다

🔵 **[G-SFR-NA-041]** Core _(confidence: 88%)_
WHEN 사용자가 답변을 수정하면 (`updateNttAnswer`)
THE SYSTEM **SHOULD** 수정된 답변을 저장해야 한다

🔵 **[G-SFR-NA-042]** Core _(confidence: 88%)_
WHEN 사용자가 답변을 삭제하면 (`deleteNttAnswer`)
THE SYSTEM **SHOULD** 답변을 삭제해야 한다

### 2.6 파일 관리

🟢 **[G-SFR-NA-050]** MVP _(confidence: 95%)_
WHEN 파일 업로드를 요청하면 (`nttFileUpload`)
THE SYSTEM **MUST** 파일을 저장해야 한다

🟢 **[G-SFR-NA-051]** MVP _(confidence: 95%)_
WHEN 파일 다운로드를 요청하면 (`nttFileDownload`)
THE SYSTEM **MUST** 파일을 다운로드해야 한다

🟢 **[G-SFR-NA-052]** MVP _(confidence: 90%)_
WHEN 파일 삭제를 요청하면 (`deleteFileInfo`)
THE SYSTEM **MUST** 첨부파일을 삭제해야 한다

🔵 **[G-SFR-NA-053]** Core _(confidence: 88%)_
WHEN 파일 목록을 조회하면 (`selectNttFileList`)
THE SYSTEM **SHOULD** 첨부파일 목록을 반환해야 한다

🔵 **[G-SFR-NA-054]** Core _(confidence: 85%)_
WHEN 파일 다운로드 권한을 검사하면 (`fileDownChk`)
THE SYSTEM **SHOULD** 다운로드 가능 여부를 반환해야 한다

### 2.7 승인 처리

🔵 **[G-SFR-NA-060]** Core _(confidence: 88%)_
WHEN 승인 여부를 조회하면 (`selectConfmAt`)
THE SYSTEM **SHOULD** 게시글 승인 상태를 반환해야 한다

🔵 **[G-SFR-NA-061]** Core _(confidence: 88%)_
WHEN 관리자가 승인 처리하면 (`updateNttConfmAt`)
THE SYSTEM **SHOULD** 승인 상태를 변경해야 한다

### 2.8 기타 기능

🔵 **[G-SFR-NA-070]** Core _(confidence: 85%)_
WHEN 게시판 ID를 변경하면 (`updateBbsId`)
THE SYSTEM **SHOULD** 게시글의 게시판을 이동해야 한다

🔵 **[G-SFR-NA-071]** Core _(confidence: 85%)_
WHEN 게시글 상태를 변경하면 (`updateNttSttus`)
THE SYSTEM **SHOULD** 게시글 상태를 수정해야 한다

🔵 **[G-SFR-NA-072]** Core _(confidence: 88%)_
WHEN RSS 피드를 요청하면 (`selectRssFeed`)
THE SYSTEM **SHOULD** RSS 형식으로 게시글을 반환해야 한다

🔵 **[G-SFR-NA-073]** Core _(confidence: 85%)_
WHEN 사진 뷰를 조회하면 (`selectPhtoView`)
THE SYSTEM **SHOULD** 사진 갤러리 형태로 표시해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-NA-*)

🟢 **[G-INR-NA-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/na/ntt/selectNttList.do` | 게시글 목록 |
| GET | `/{ctx}/na/ntt/insertNttPage.do` | 등록 화면 |
| GET | `/{ctx}/na/ntt/selectNttInfo.do` | 게시글 상세 |
| GET | `/{ctx}/na/ntt/selectNttCnInfo.do` | 게시글 내용 |
| GET | `/{ctx}/na/ntt/selectConfmAt.do` | 승인 여부 |
| POST | `/{ctx}/na/ntt/insertNttInfo.do` | 게시글 등록 |
| GET | `/{ctx}/na/ntt/updateNttPage.do` | 수정 화면 |
| POST | `/{ctx}/na/ntt/updateNttInfo.do` | 게시글 수정 |
| POST | `/{ctx}/na/ntt/updateNttConfmAt.do` | 승인 처리 |
| POST | `/{ctx}/na/ntt/deleteNttInfo.do` | 게시글 삭제 |
| POST | `/{ctx}/na/ntt/deleteFileInfo.do` | 파일 삭제 |
| GET | `/{ctx}/na/ntt/selectPhtoView.do` | 사진 뷰 |
| POST | `/common/nttFileUpload.do` | 파일 업로드 |
| GET | `/common/nttFileDownload.do` | 파일 다운로드 |
| POST | `/{ctx}/na/ntt/insertNttAnswer.do` | 답변 등록 |
| POST | `/{ctx}/na/ntt/updateNttAnswer.do` | 답변 수정 |
| POST | `/{ctx}/na/ntt/deleteNttAnswer.do` | 답변 삭제 |
| POST | `/{ctx}/na/ntt/updateBbsId.do` | 게시판 이동 |
| GET | `/{ctx}/na/ntt/selectNttFileList.do` | 파일 목록 |
| GET | `/{ctx}/na/ntt/fileDownChk.do` | 다운로드 권한 |
| POST | `/{ctx}/na/ntt/updateNttSttus.do` | 상태 변경 |
| GET | `/{ctx}/na/ntt/selectRssFeed.do` | RSS 피드 |

---

## 4. 데이터 요구사항 (G-DAR-NA-*)

🟢 **[G-DAR-NA-001]** MVP
```yaml
Article:
  ntt_id: integer (PK, 게시글ID)
  bbs_id: string (FK, 게시판ID)
  ntt_sj: string (제목)
  ntt_cn: text (내용)
  wrter_id: string (FK, 작성자ID)
  wrter_nm: string (작성자명)
  rdcnt: integer (조회수)
  notice_at: boolean (공지여부)
  confm_at: boolean (승인여부)
  answer_at: boolean (답변여부)
  parent_ntt_id: integer (FK, 부모글ID)
  atch_file_id: string (FK, 첨부파일ID)
  creat_dt: datetime (등록일)
  updt_dt: datetime (수정일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/co/na/web/NANttController.java
Methods: 22
Confidence: 94% (AI refined from 66%)
```
