# 회원/비밀번호 이력 관리 (MemberPasswdHist)

---
module_id: "ap-history-member"
module_name: "회원/비밀번호 이력 관리"
module_name_en: "Member & Password History Management"
source_controllers:
  - "MbMberHistController.java"
  - "MpMphrController.java"
status: refined
confidence: 91%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
회원정보 변경 이력과 비밀번호 변경 이력을 관리한다.

### 1.2 주요 기능
- 회원정보 변경 이력 조회
- 비밀번호 변경/초기화 이력 조회
- 시스템별 이력 조회
- 엑셀 다운로드

---

## 2. 기능 요구사항 (G-SFR-MH-*)

### 2.1 회원 이력 조회

🟢 **[G-SFR-MH-001]** MVP _(confidence: 92%)_
WHEN 관리자가 회원 이력을 조회하면 (`selectMberHist`)
THE SYSTEM **MUST** 회원정보 변경 이력을 표시해야 한다
- 표시 항목: 기관, 회원(아이디), 회원구분, 전화번호, 수정자, 수정타입, 수정일
- 수정타입: 입력(I)/수정(U)/삭제(D)/탈퇴(S)/승인(Y)/승인취소(N)/휴면상태(R)

🔵 **[G-SFR-MH-002]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 회원 이력을 조회하면 (`selectMberHistSysList`)
THE SYSTEM **SHOULD** 전체 시스템 회원 이력을 표시해야 한다

🔵 **[G-SFR-MH-003]** Core _(confidence: 88%)_
WHEN 관리자가 회원 이력을 엑셀로 다운로드하면 (`mberHistExcelDown`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다

### 2.2 비밀번호 이력 조회

🟢 **[G-SFR-MH-010]** MVP _(confidence: 92%)_
WHEN 관리자가 비밀번호 변경 이력을 조회하면 (`selectMphList`)
THE SYSTEM **MUST** 비밀번호 변경/초기화 이력을 표시해야 한다
- 표시 항목: 변경구분, 회원명(아이디), 회원구분, 변경자명(아이디), 변경일
- 변경구분: 초기화(initl)/변경(updt)

🔵 **[G-SFR-MH-011]** Core _(confidence: 88%)_
WHEN 통합운영자가 시스템별 비밀번호 이력을 조회하면 (`selectMphSmList`)
THE SYSTEM **SHOULD** 전체 시스템 비밀번호 이력을 표시해야 한다

🔵 **[G-SFR-MH-012]** Core _(confidence: 88%)_
WHEN 관리자가 비밀번호 이력을 엑셀로 다운로드하면 (`mphHistListExcelDown`)
THE SYSTEM **SHOULD** 엑셀 파일을 제공해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-MH-*)

🟢 **[G-INR-MH-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/mb/mberhist/selectMberHist.do` | 회원이력 목록 |
| GET | `/apple/mb/mberhist/selectMberHistSysList.do` | 시스템별 회원이력 |
| GET | `/apple/mb/mberhist/selectMberHistSysListCount.do` | 검색 건수 |
| GET | `/apple/mb/mberHist/mberHistExcelDown.do` | 회원이력 엑셀 |
| GET | `/apple/mp/mph/selectMphList.do` | 비밀번호이력 목록 |
| GET | `/apple/mp/mph/selectMphSmList.do` | 시스템별 비밀번호이력 |
| GET | `/apple/mp/mph/selectMphSmListCount.do` | 검색 건수 |
| GET | `/apple/mp/mphHist/mphHistListExcelDown.do` | 비밀번호이력 엑셀 |

---

## 4. 데이터 요구사항 (G-DAR-MH-*)

🟢 **[G-DAR-MH-001]** MVP
```yaml
MemberHistory:
  hist_id: integer (PK, 이력ID)
  sys_id: string (FK, 시스템ID)
  instt_code: string (FK, 기관코드)
  mber_id: string (FK, 회원ID)
  mber_nm: string (회원명)
  mber_ty: string (회원구분)
  mbtlnum: string (전화번호)
  hist_ty: string (이력유형: I/U/D/S/Y/N/R)
  hist_usid: string (FK, 수정자ID)
  hist_usnm: string (수정자명)
  hist_dt: datetime (수정일시)

PasswordHistory:
  hist_id: integer (PK, 이력ID)
  sys_id: string (FK, 시스템ID)
  mber_id: string (FK, 회원ID)
  mber_nm: string (회원명)
  mber_ty: string (회원구분)
  mph_ty: string (변경유형: initl/updt)
  updt_usid: string (FK, 변경자ID)
  updt_usnm: string (변경자명)
  updt_dt: datetime (변경일시)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/ap/mb/web/MbMberHistController.java (4 methods)
        egovframework/nfu/ap/mp/web/MpMphrController.java (4 methods)
Methods: 8
Confidence: 91% (AI refined from 64%)
```
