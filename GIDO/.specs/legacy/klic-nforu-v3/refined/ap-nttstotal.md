# 게시글 통합 관리 (NtNttsTotal)

---
module_id: "ap-nttstotal"
module_name: "게시글 통합 관리"
module_name_en: "Article Total Management"
source_controller: "NtNttsTotalController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
모든 게시판의 게시글을 통합 관리하고, 게시글 이동/숨김/삭제 등 일괄 작업을 수행한다.

### 1.2 주요 기능
- 게시글 통합 목록 조회
- 게시글 이동 (게시판 간)
- 게시글 숨김 처리
- 게시글 일괄 삭제
- 게시글 첨부파일 다운로드

### 1.3 사용 시나리오
- 여러 게시판의 글을 통합 검색
- 게시글을 다른 게시판으로 이동
- 부적절한 게시글 숨김 처리
- 대량 게시글 일괄 삭제

---

## 2. 기능 요구사항 (G-SFR-NT-*)

### 2.1 게시글 통합 목록 조회

🟢 **[G-SFR-NT-001]** MVP _(confidence: 95%)_
WHEN 관리자가 게시글 통합 목록 페이지에 접근하면 (`selectNttTotalList`)
THE SYSTEM **MUST** 모든 게시판의 게시글을 통합하여 표시해야 한다
- 표시 항목: 제목, 게시판명, 작성자, 작성일, 조회수

🟢 **[G-SFR-NT-002]** MVP _(confidence: 90%)_
WHEN 관리자가 서브메뉴 목록을 조회하면 (`selectNttTotalSmList`)
THE SYSTEM **MUST** 게시글 관리 서브메뉴 정보를 반환해야 한다

### 2.2 게시글 이동

🟢 **[G-SFR-NT-010]** MVP _(confidence: 95%)_
WHEN 관리자가 게시글 이동을 요청하면 (`selectMove`)
THE SYSTEM **MUST** 선택된 게시글을 대상 게시판으로 이동해야 한다

🟢 **[G-SFR-NT-011]** MVP _(confidence: 90%)_
WHEN 게시글 이동 팝업을 표시하면 (`selectMovePopup`)
THE SYSTEM **MUST** 이동 가능한 게시판 목록을 표시해야 한다

🔵 **[G-SFR-NT-012]** Core _(confidence: 85%)_
WHEN 게시글 이동 시
THE SYSTEM **SHOULD** 첨부파일도 함께 이동해야 한다

### 2.3 게시글 숨김 처리

🟢 **[G-SFR-NT-020]** MVP _(confidence: 95%)_
WHEN 관리자가 게시글 숨김 처리를 요청하면 (`nttsHideUpdate`)
THE SYSTEM **MUST** 해당 게시글을 숨김 상태로 변경해야 한다

🔵 **[G-SFR-NT-021]** Core _(confidence: 88%)_
WHEN 숨김 처리된 게시글은
THE SYSTEM **SHOULD** 일반 사용자에게 표시되지 않아야 한다

🔵 **[G-SFR-NT-022]** Core _(confidence: 85%)_
WHEN 숨김 처리 화면에서 (`nttsHideUpdatePage`)
THE SYSTEM **SHOULD** 숨김 사유를 입력받아야 한다

### 2.4 게시글 삭제

🟢 **[G-SFR-NT-030]** MVP _(confidence: 95%)_
WHEN 관리자가 게시글 삭제를 요청하면 (`deletenttTotalInfo`)
THE SYSTEM **MUST** 선택된 게시글을 삭제해야 한다

🔵 **[G-SFR-NT-031]** Core _(confidence: 90%)_
WHEN 게시글 삭제 시 첨부파일이 있으면
THE SYSTEM **SHOULD** 첨부파일도 함께 삭제해야 한다

🔵 **[G-SFR-NT-032]** Core _(confidence: 85%)_
WHEN 게시글 삭제 시 댓글이 있으면
THE SYSTEM **SHOULD** 댓글도 함께 삭제해야 한다

### 2.5 기타 기능

🔵 **[G-SFR-NT-040]** Core _(confidence: 88%)_
WHEN 게시글 결재선 변경을 요청하면 (`updateNttDtrnPage`)
THE SYSTEM **SHOULD** 게시글의 결재선을 수정할 수 있어야 한다

🔵 **[G-SFR-NT-041]** Core _(confidence: 85%)_
WHEN 첨부파일 다운로드를 요청하면 (`selectTarFileDown`)
THE SYSTEM **SHOULD** 첨부파일을 tar 형식으로 압축하여 다운로드해야 한다

🔵 **[G-SFR-NT-042]** Core _(confidence: 85%)_
WHEN 게시판 변경 요청 시 (`chageBbsList`)
THE SYSTEM **SHOULD** 게시글의 게시판을 변경해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-NT-*)

🟢 **[G-INR-NT-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/nt/ntts/selectNttTotalSmList.do` | 서브메뉴 목록 |
| GET | `/apple/nt/ntts/selectNttTotalList.do` | 게시글 통합 목록 |
| GET | `/apple/nt/ntts/selectMovePopup.do` | 이동 팝업 |
| POST | `/apple/nt/ntts/selectMove.do` | 게시글 이동 |
| GET | `/apple/nt/ntts/nttsHideUpdatePage.do` | 숨김 처리 화면 |
| POST | `/apple/nt/ntts/nttsHideUpdate.do` | 숨김 처리 |
| GET | `/apple/nt/ntts/updateNttDtrnPage.do` | 결재선 변경 화면 |
| POST | `/apple/nt/ntts/deletenttTotalInfo.do` | 게시글 삭제 |
| GET | `/apple/nt/ntts/selectTarFileDown.do` | 첨부파일 다운로드 |
| POST | `/apple/nt/ntts/chageBbsList.do` | 게시판 변경 |

---

## 4. 데이터 요구사항 (G-DAR-NT-*)

🟢 **[G-DAR-NT-001]** MVP
```yaml
Article:
  ntt_id: integer (PK, 게시글ID)
  bbs_id: string (FK → BoardMaster)
  ntt_sj: string (제목)
  ntt_cn: text (내용)
  wrter_nm: string (작성자)
  rdcnt: integer (조회수)
  hide_yn: boolean (숨김여부)
  del_yn: boolean (삭제여부)
  creat_dt: datetime (작성일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/nt/web/NtNttsTotalController.java
Methods: 10
Confidence: 91% (AI refined from 62%)
```
