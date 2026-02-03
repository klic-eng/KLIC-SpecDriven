# 도움말 댓글 관리 (HcHelpComment)

---
module_id: "ap-helpcomment"
module_name: "도움말 댓글 관리"
module_name_en: "Help Comment Management"
source_controller: "HcHelpCommentController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
도움말 게시글에 대한 댓글(코멘트)을 관리한다.

### 1.2 주요 기능
- 댓글 CRUD
- 댓글 목록 페이징
- 댓글 조회

---

## 2. 기능 요구사항 (G-SFR-HC-*)

### 2.1 댓글 목록 조회

🟢 **[G-SFR-HC-001]** MVP _(confidence: 95%)_
WHEN 관리자가 도움말 댓글 목록에 접근하면 (`selectHpcmList`)
THE SYSTEM **MUST** 댓글 목록을 표시해야 한다
- 표시 항목: 댓글내용, 작성자, 작성일, 대상글

🟢 **[G-SFR-HC-002]** MVP _(confidence: 90%)_
WHEN 댓글 목록 페이징 카운트를 조회하면 (`selectHpcmListPagingCount`)
THE SYSTEM **MUST** 전체 댓글 수를 반환해야 한다

🟢 **[G-SFR-HC-003]** MVP _(confidence: 90%)_
WHEN 댓글 상세를 조회하면 (`selectHpcm`)
THE SYSTEM **MUST** 댓글 상세 정보를 반환해야 한다

🔵 **[G-SFR-HC-004]** Core _(confidence: 88%)_
WHEN 공통 댓글을 조회하면 (`selectCommonHpcm`)
THE SYSTEM **SHOULD** 공통으로 사용되는 댓글 정보를 반환해야 한다

### 2.2 댓글 등록

🟢 **[G-SFR-HC-010]** MVP _(confidence: 95%)_
WHEN 관리자가 댓글 등록을 요청하면 (`insertHpcm`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 댓글 내용 (필수)
- 대상글 ID (필수)
- 작성자 (자동: 로그인 사용자)

### 2.3 댓글 수정/삭제

🟢 **[G-SFR-HC-020]** MVP _(confidence: 95%)_
WHEN 관리자가 댓글 수정을 요청하면 (`updateHpcm`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-HC-021]** MVP _(confidence: 95%)_
WHEN 관리자가 댓글 삭제를 요청하면 (`deleteHpcm`)
THE SYSTEM **MUST** 해당 댓글을 삭제해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-HC-*)

🟢 **[G-INR-HC-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/hc/hpcm/selectHpcmList.do` | 댓글 목록 |
| GET | `/apple/hc/hpcm/selectHpcmListPagingCount.do` | 페이징 카운트 |
| GET | `/apple/hc/hpcm/insertVotePage.do` | 등록 화면 |
| POST | `/apple/hc/hpcm/insertHpcm.do` | 댓글 등록 |
| GET | `/apple/hc/hpcm/infoHpcmPage.do` | 댓글 상세 화면 |
| GET | `/apple/hc/hpcm/updateHpcmPage.do` | 수정 화면 |
| POST | `/apple/hc/hpcm/updateHpcm.do` | 댓글 수정 |
| POST | `/apple/hc/hpcm/deleteHpcm.do` | 댓글 삭제 |
| GET | `/apple/hc/hpcm/selectHpcm.do` | 댓글 조회 |
| GET | `/apple/hc/hpcm/selectCommonHpcm.do` | 공통 댓글 조회 |

---

## 4. 데이터 요구사항 (G-DAR-HC-*)

🟢 **[G-DAR-HC-001]** MVP
```yaml
HelpComment:
  hpcm_sn: integer (PK, 댓글순번)
  hpcm_cn: text (댓글내용)
  trget_id: string (대상글ID)
  wrter_id: string (FK, 작성자ID)
  wrter_nm: string (작성자명)
  regist_dt: datetime (등록일)
  updt_dt: datetime (수정일)
  sys_id: string (시스템ID)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/hc/web/HcHelpCommentController.java
Methods: 10
Confidence: 91% (AI refined from 62%)
```
