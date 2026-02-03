# 투표 뷰 (VvVoteView)

---
module_id: "co-vote-view"
module_name: "투표 뷰"
module_name_en: "Vote View"
source_controller: "VvVoteViewController.java"
status: refined
confidence: 92%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
투표 참여 및 결과 조회 기능을 사용자에게 제공한다.

### 1.2 주요 기능
- 투표 목록 조회
- 투표 상세 조회
- 투표 참여
- 투표 결과 조회

---

## 2. 기능 요구사항 (G-SFR-VV-*)

### 2.1 투표 목록

🟢 **[G-SFR-VV-001]** MVP _(confidence: 93%)_
WHEN 사용자가 투표 목록을 조회하면 (`selectVoteViewList`)
THE SYSTEM **MUST** 참여 가능한 투표 목록을 표시해야 한다
- 표시 항목: 투표제목, 기간, 상태, 참여여부
- 진행중/마감 투표 구분
- 페이징 처리

🔵 **[G-SFR-VV-002]** Core _(confidence: 88%)_
WHEN 투표 건수를 조회하면 (`selectVoteListPagingCount2`)
THE SYSTEM **SHOULD** 투표 총 건수를 반환해야 한다
- 페이징 처리용

### 2.2 투표 상세

🟢 **[G-SFR-VV-010]** MVP _(confidence: 93%)_
WHEN 사용자가 투표 상세를 조회하면 (`viewVote`)
THE SYSTEM **MUST** 투표 정보를 표시해야 한다
- 투표 제목 및 설명
- 투표 항목 목록
- 투표 기간
- 참여자 통계 (익명 투표 시 제한)

### 2.3 투표 참여

🟢 **[G-SFR-VV-020]** MVP _(confidence: 94%)_
WHEN 사용자가 투표에 참여하면 (`voteCompt`)
THE SYSTEM **MUST** 투표를 처리해야 한다
- 단일선택/복수선택 지원
- 투표 완료 확인

🔵 **[G-SFR-VV-021]** Core _(confidence: 90%)_
WHEN 이미 투표한 사용자가 재투표를 시도하면
THE SYSTEM **SHOULD** 중복 투표를 방지해야 한다
- 중복 투표 검사
- 재투표 불가 메시지

🔵 **[G-SFR-VV-022]** Core _(confidence: 88%)_
WHEN 투표 자격이 없는 사용자가 투표를 시도하면
THE SYSTEM **SHOULD** 투표를 거부해야 한다
- 대상자 검증 (회원/학년/학급 등)
- 권한 없음 메시지

---

## 3. 인터페이스 요구사항 (G-INR-VV-*)

🟢 **[G-INR-VV-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/vv/vote/selectVoteViewList.do` | 투표 목록 |
| GET | `/{ctx}/vv/vote/viewVote.do` | 투표 상세 |
| POST | `/{ctx}/vv/vote/voteCompt.do` | 투표 참여 |
| GET | `/{ctx}/vv/vote/selectVoteListPagingCount2.do` | 투표 건수 |

---

## 4. 데이터 요구사항 (G-DAR-VV-*)

🟢 **[G-DAR-VV-001]** MVP
```yaml
VoteView:
  vote_id: integer (PK, 투표ID)
  vote_sj: string (투표제목)
  vote_cn: text (투표설명)
  bgng_de: datetime (시작일시)
  end_de: datetime (종료일시)
  annymty_at: boolean (익명여부)
  mltpl_at: boolean (복수선택여부)

VoteItem:
  vote_item_id: integer (PK, 항목ID)
  vote_id: integer (FK, 투표ID)
  item_cn: string (항목내용)
  sort_ordr: integer (정렬순서)

VoteResult:
  result_id: integer (PK, 결과ID)
  vote_id: integer (FK, 투표ID)
  vote_item_id: integer (FK, 항목ID)
  voter_id: string (FK, 투표자ID)
  vote_dt: datetime (투표일시)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/co/vv/web/VvVoteViewController.java
Methods: 4
Confidence: 92% (AI refined from 63%)
```
