# 게시판 관리 (BmBbs)

---
module_id: "ap-board"
module_name: "게시판 관리"
module_name_en: "Board (BBS) Management"
source_controller: "BmBbsController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
게시판 유형(공지사항, Q&A, 자료실 등)을 생성/관리하고, 게시판별 접근 권한을 설정한다.

### 1.2 주요 기능
- 게시판 유형 CRUD
- 게시판별 권한 설정 (읽기/쓰기/관리)
- 추가 필드 관리 (확장 속성)
- 게시판 설정 (페이지당 글 수, 첨부파일 등)

### 1.3 게시판 유형
- 공지사항 (notice)
- 자료실 (pds)
- Q&A (qna)
- FAQ (faq)
- 자유게시판 (free)
- 갤러리 (gallery)

---

## 2. 기능 요구사항 (G-SFR-BM-*)

### 2.1 게시판 목록 조회

🟢 **[G-SFR-BM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 게시판 목록 페이지에 접근하면
THE SYSTEM **MUST** 등록된 게시판 목록을 표시해야 한다
- 표시 항목: 게시판ID, 게시판명, 유형, 상태, 등록일

🟢 **[G-SFR-BM-002]** MVP _(confidence: 90%)_
WHEN 게시판 상세 조회 시 (`selectBbsView`)
THE SYSTEM **MUST** 게시판의 전체 설정 정보를 표시해야 한다

### 2.2 게시판 생성

🟢 **[G-SFR-BM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 새 게시판 생성을 요청하면
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 게시판 ID (필수, 영문)
- 게시판명 (필수)
- 게시판 유형 (필수)
- 페이지당 글 수 (기본값: 10)
- 첨부파일 허용 여부
- 첨부파일 최대 크기

🟢 **[G-SFR-BM-011]** MVP _(confidence: 90%)_
WHEN 게시판 생성이 완료되면
THE SYSTEM **MUST** 기본 권한(총관리자 전체 권한)을 자동 설정해야 한다

### 2.3 게시판 수정/삭제

🟢 **[G-SFR-BM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 게시판 정보 수정을 요청하면 (`updateBbsInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-BM-021]** MVP _(confidence: 95%)_
WHEN 관리자가 게시판 삭제를 요청하면 (`deleteBbsInfo`)
THE SYSTEM **MUST** 해당 게시판을 삭제해야 한다

🔵 **[G-SFR-BM-022]** Core _(confidence: 90%)_
WHEN 삭제 대상 게시판에 게시글이 존재하면
THE SYSTEM **SHOULD** 경고 메시지를 표시하고 확인을 요청해야 한다

### 2.4 게시판 권한 관리

🟢 **[G-SFR-BM-030]** MVP _(confidence: 95%)_
WHEN 관리자가 게시판 권한 설정을 요청하면 (`updateBbsAuthor`)
THE SYSTEM **MUST** 권한별 접근 범위를 설정할 수 있어야 한다
- 목록 조회 권한
- 글 읽기 권한
- 글 쓰기 권한
- 댓글 권한
- 관리 권한

🔵 **[G-SFR-BM-031]** Core _(confidence: 85%)_
WHEN 권한 설정 시
THE SYSTEM **SHOULD** 회원등급별로 차등 권한을 설정할 수 있어야 한다

### 2.5 추가 필드 관리

🔵 **[G-SFR-BM-040]** Core _(confidence: 88%)_
WHEN 관리자가 게시판 추가 필드를 관리하면 (`selectBbsAditManage`)
THE SYSTEM **SHOULD** 게시판별 확장 속성을 정의할 수 있어야 한다
- 필드명, 필드타입, 필수여부, 표시순서

🔵 **[G-SFR-BM-041]** Core _(confidence: 88%)_
WHEN 추가 필드 CRUD 요청 시 (`{action}BbsAditInfo`)
THE SYSTEM **SHOULD** insert/update/delete 동작을 수행해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-BM-*)

### 3.1 API 엔드포인트

🟢 **[G-INR-BM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/bm/bbs/selectBbsList.do` | 게시판 목록 |
| GET | `/apple/bm/bbs/selectBbsView.do` | 게시판 상세 |
| GET | `/apple/bm/bbs/selectBbsInfo.do` | 게시판 정보 |
| GET | `/apple/bm/bbs/insertBbsPage.do` | 게시판 등록 화면 |
| POST | `/apple/bm/bbs/insertBbsInfo.do` | 게시판 등록 처리 |
| GET | `/apple/bm/bbs/updateBbsPage.do` | 게시판 수정 화면 |
| POST | `/apple/bm/bbs/updateBbsInfo.do` | 게시판 수정 처리 |
| POST | `/apple/bm/bbs/updateBbsAuthor.do` | 게시판 권한 수정 |
| POST | `/apple/bm/bbs/deleteBbsInfo.do` | 게시판 삭제 |
| GET | `/apple/bm/bbs/selectBbsAditManage.do` | 추가필드 관리 화면 |
| POST | `/apple/bm/bbs/{action}BbsAditInfo.do` | 추가필드 CRUD |
| GET | `/apple/bm/bbs/selectBbsAditList.do` | 추가필드 목록 |

---

## 4. 데이터 요구사항 (G-DAR-BM-*)

### 4.1 게시판 마스터 테이블

🟢 **[G-DAR-BM-001]** MVP
```yaml
BoardMaster:
  bbs_id: string (PK, 게시판ID)
  bbs_nm: string (게시판명)
  bbs_ty: string (유형: notice/pds/qna/faq/free/gallery)
  bbs_sttus: string (상태: 사용/중지)
  page_cnt: integer (페이지당 글 수)
  atch_posbl_yn: boolean (첨부파일 허용)
  atch_max_size: integer (첨부파일 최대크기 MB)
  creat_dt: datetime (등록일)
```

### 4.2 게시판 권한 테이블

🟢 **[G-DAR-BM-002]** MVP
```yaml
BoardAuthority:
  bbs_id: string (FK → BoardMaster)
  author_code: string (FK → Authority)
  list_yn: boolean (목록조회)
  read_yn: boolean (글읽기)
  write_yn: boolean (글쓰기)
  reply_yn: boolean (댓글)
  manage_yn: boolean (관리)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/bm/web/BmBbsController.java
Methods: 12
Confidence: 92% (AI refined from 66%)
```
