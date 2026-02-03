# 게시판/게시글 이력 관리 (BoardNttHist)

---
module_id: "ap-history-board"
module_name: "게시판/게시글 이력 관리"
module_name_en: "Board & Article History Management"
source_controllers:
  - "BhBbsHistController.java"
  - "NhNttHistController.java"
  - "NhNttAnHistController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
게시판 변경 이력, 게시글 변경 이력, 댓글 이력을 관리한다.

### 1.2 주요 기능
- 게시판 변경 이력 조회
- 게시글 변경 이력 조회
- 댓글 이력 조회
- 시스템별 이력 조회
- 엑셀 다운로드

---

## 2. 기능 요구사항 (G-SFR-BH-*)

### 2.1 게시판 이력 조회

🟢 **[G-SFR-BH-001]** MVP _(confidence: 92%)_
WHEN 관리자가 게시판 이력을 조회하면 (`selectBbsHist`)
THE SYSTEM **MUST** 게시판 변경 이력을 표시해야 한다
- 표시 항목: 게시판아이디, 게시판명, 수정자명, 수정자아이디, 수정일, 수정타입
- 수정타입: 등록(I)/수정(U)/삭제(D)

🔵 **[G-SFR-BH-002]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 게시판 이력을 조회하면 (`selectBbsHistSmList`)
THE SYSTEM **SHOULD** 전체 시스템 게시판 이력을 표시해야 한다

🔵 **[G-SFR-BH-003]** Core _(confidence: 88%)_
WHEN 관리자가 게시판 이력을 엑셀로 다운로드하면 (`bbsHistListExcelDown`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다

### 2.2 게시글 이력 조회

🟢 **[G-SFR-BH-010]** MVP _(confidence: 92%)_
WHEN 관리자가 게시글 이력을 조회하면 (`selectNhList`)
THE SYSTEM **MUST** 게시글 변경 이력을 표시해야 한다
- 표시 항목: 게시물번호, 게시물명, 수정일, 아이디, 이름, 타입
- 타입: 입력(I)/수정(U)/삭제(D)/복구(R)/백업(B)/이동(M)/공유(S)
- 날짜 범위 검색 (기본: 이번 달)

🔵 **[G-SFR-BH-011]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 게시글 이력을 조회하면 (`selectNhSmList`)
THE SYSTEM **SHOULD** 전체 시스템 게시글 이력을 표시해야 한다

🔵 **[G-SFR-BH-012]** Core _(confidence: 88%)_
WHEN 관리자가 게시글 이력을 엑셀로 다운로드하면 (`nhNttHistExcelDown`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다

### 2.3 댓글 이력 조회

🔵 **[G-SFR-BH-020]** Core _(confidence: 87%)_
WHEN 관리자가 댓글 이력을 조회하면 (`selectNahList`)
THE SYSTEM **SHOULD** 댓글 변경 이력을 표시해야 한다
- 날짜 범위 검색 (기본: 이번 달)
- 시스템별 필터

---

## 3. 인터페이스 요구사항 (G-INR-BH-*)

🟢 **[G-INR-BH-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/bh/bbshist/selectBbsHist.do` | 게시판이력 목록 |
| GET | `/apple/bh/bbshist/selectBbsHistSmList.do` | 시스템별 게시판이력 |
| GET | `/apple/bh/bbsHist/bbsHistListExcelDown.do` | 게시판이력 엑셀 |
| GET | `/apple/nh/ntthist/selectNhList.do` | 게시글이력 목록 |
| GET | `/apple/nh/ntthist/selectNhSmList.do` | 시스템별 게시글이력 |
| GET | `/apple/nh/ntthist/selectNhSmListCount.do` | 검색 건수 |
| GET | `/apple/nh/nttHist/nhNttHistExcelDown.do` | 게시글이력 엑셀 |
| GET | `/apple/nh/nttanhist/selectNahList.do` | 댓글이력 목록 |

---

## 4. 데이터 요구사항 (G-DAR-BH-*)

🟢 **[G-DAR-BH-001]** MVP
```yaml
BoardHistory:
  hist_id: integer (PK, 이력ID)
  bbs_id: string (FK, 게시판ID)
  bbs_sj: string (게시판명)
  hist_ty: string (이력유형: I/U/D)
  hist_user_id: string (FK, 수정자ID)
  hist_user_nm: string (수정자명)
  hist_dt: datetime (수정일시)

ArticleHistory:
  hist_id: integer (PK, 이력ID)
  ntt_sn: integer (FK, 게시글번호)
  ntt_sj: string (게시글명)
  hist_ty: string (이력유형: I/U/D/R/B/M/S)
  hist_user_id: string (FK, 수정자ID)
  hist_user_nm: string (수정자명)
  hist_dt: datetime (수정일시)

CommentHistory:
  hist_id: integer (PK, 이력ID)
  ntt_sn: integer (FK, 게시글번호)
  answer_sn: integer (FK, 댓글번호)
  hist_ty: string (이력유형)
  hist_dt: datetime (수정일시)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/bh/web/BhBbsHistController.java (3 methods)
        egovframework/nfu/ap/nh/web/NhNttHistController.java (5 methods)
        egovframework/nfu/ap/nh/web/NhNttAnHistController.java (1 method)
Methods: 9
Confidence: 91% (AI refined from 64%)
```
