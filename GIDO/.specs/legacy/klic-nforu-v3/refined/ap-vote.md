# 투표 관리 (VmVote)

---
module_id: "ap-vote"
module_name: "투표 관리"
module_name_en: "Vote Management"
source_controller: "VmVoteController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
온라인 투표를 생성/관리하고, 투표 참여 및 결과를 집계한다.

### 1.2 주요 기능
- 투표 CRUD (등록/조회/수정/삭제)
- 투표 항목 관리
- 투표 결과 집계
- 투표 복사
- 투표 결과 다운로드

### 1.3 투표 유형
- 단일 선택 (single)
- 복수 선택 (multi)
- 찬반 투표 (yesno)

---

## 2. 기능 요구사항 (G-SFR-VM-*)

### 2.1 투표 목록 조회

🟢 **[G-SFR-VM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 투표 목록 페이지에 접근하면 (`selectVoteList`)
THE SYSTEM **MUST** 등록된 투표 목록을 표시해야 한다
- 표시 항목: 투표명, 기간, 참여수, 상태

🟢 **[G-SFR-VM-002]** MVP _(confidence: 90%)_
WHEN 서브메뉴 투표 목록을 조회하면 (`selectVoteSmList`)
THE SYSTEM **MUST** 서브메뉴별 투표 목록을 표시해야 한다

🟢 **[G-SFR-VM-003]** MVP _(confidence: 95%)_
WHEN 투표 상세 정보를 조회하면 (`viewVote`)
THE SYSTEM **MUST** 투표 정보와 항목을 함께 표시해야 한다

### 2.2 투표 등록

🟢 **[G-SFR-VM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 투표 등록을 요청하면 (`insertVote`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 투표명 (필수)
- 투표 설명 (선택)
- 시작일 (필수)
- 종료일 (필수)
- 투표 유형 (단일/복수)
- 익명 여부
- 투표 항목 (최소 2개)

🟢 **[G-SFR-VM-011]** MVP _(confidence: 90%)_
WHEN 투표 등록 시 이미지가 있으면
THE SYSTEM **MUST** 이미지를 업로드하고 경로를 저장해야 한다

### 2.3 투표 수정/삭제

🟢 **[G-SFR-VM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 투표 수정을 요청하면 (`updateVote`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-VM-021]** MVP _(confidence: 95%)_
WHEN 관리자가 투표 삭제를 요청하면 (`deleteVote`)
THE SYSTEM **MUST** 해당 투표를 삭제해야 한다

🔵 **[G-SFR-VM-022]** Core _(confidence: 90%)_
WHEN 진행 중인 투표에 참여자가 있으면
THE SYSTEM **SHOULD** 수정/삭제 전 경고를 표시해야 한다

### 2.4 투표 복사

🔵 **[G-SFR-VM-030]** Core _(confidence: 88%)_
WHEN 관리자가 투표 복사를 요청하면 (`copyVote`)
THE SYSTEM **SHOULD** 기존 투표를 복사하여 새 투표를 생성해야 한다
- 항목 포함, 참여 기록 제외

### 2.5 투표 결과 관리

🟢 **[G-SFR-VM-040]** MVP _(confidence: 90%)_
WHEN 투표 파일 다운로드를 요청하면 (`downloadVoteFile`)
THE SYSTEM **MUST** 투표 첨부파일을 다운로드해야 한다

🔵 **[G-SFR-VM-041]** Core _(confidence: 88%)_
WHEN 투표 목록 파일 다운로드를 요청하면 (`downloadVoteListFile`)
THE SYSTEM **SHOULD** 투표 목록을 엑셀로 다운로드해야 한다

🔵 **[G-SFR-VM-042]** Core _(confidence: 88%)_
WHEN 투표 결과 다운로드를 요청하면 (`downloadVoteResult`)
THE SYSTEM **SHOULD** 투표 결과를 엑셀로 다운로드해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-VM-*)

🟢 **[G-INR-VM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/vm/vote/selectVoteList.do` | 투표 목록 |
| GET | `/apple/vm/vote/selectVoteSmList.do` | 서브메뉴 목록 |
| GET | `/apple/vm/vote/selectVoteSmListCount.do` | 카운트 |
| GET | `/apple/vm/vote/selectVoteListPagingCount2.do` | 페이징 카운트 |
| GET | `/apple/vm/vote/insertVotePage.do` | 등록 화면 |
| GET | `/apple/vm/vote/viewVote.do` | 투표 상세 |
| GET | `/apple/vm/vote/updateVotePage.do` | 수정 화면 |
| POST | `/apple/vm/vote/updateVote.do` | 투표 수정 |
| POST | `/apple/vm/vote/insertVote.do` | 투표 등록 |
| POST | `/apple/vm/vote/deleteVote.do` | 투표 삭제 |
| POST | `/apple/vm/vote/copyVote.do` | 투표 복사 |
| GET | `/apple/vm/vote/downloadVoteFile.do` | 파일 다운로드 |
| GET | `/apple/vm/vote/downloadVoteListFile.do` | 목록 다운로드 |
| GET | `/apple/vm/vote/downloadVoteResult.do` | 결과 다운로드 |

---

## 4. 데이터 요구사항 (G-DAR-VM-*)

### 4.1 투표 테이블

🟢 **[G-DAR-VM-001]** MVP
```yaml
Vote:
  vote_id: integer (PK, 투표ID)
  vote_nm: string (투표명)
  vote_dc: text (설명)
  vote_ty: string (유형: single/multi/yesno)
  begin_dt: datetime (시작일)
  end_dt: datetime (종료일)
  anonym_yn: boolean (익명여부)
  use_yn: boolean (사용여부)
  sys_id: string (시스템ID)
  creat_dt: datetime (등록일)
```

### 4.2 투표 항목 테이블

🟢 **[G-DAR-VM-002]** MVP
```yaml
VoteItem:
  vote_item_id: integer (PK, 항목ID)
  vote_id: integer (FK → Vote)
  item_cn: string (항목 내용)
  item_ordr: integer (순서)
  vote_cnt: integer (득표수)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/vm/web/VmVoteController.java
Methods: 14
Confidence: 92% (AI refined from 63%)
```
