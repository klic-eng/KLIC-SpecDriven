# 관리자 메인/공지 관리 (AmAppleMain)

---
module_id: "ap-admin-main"
module_name: "관리자 메인 관리"
module_name_en: "Admin Main Management"
source_controller: "AmAppleMainController.java"
status: refined
confidence: 94%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
관리자 시스템의 메인 페이지, 로그인/로그아웃, 관리자 공지사항을 관리한다.

### 1.2 주요 기능
- 관리자 로그인/로그아웃
- 관리자 대시보드
- 관리자 공지사항 CRUD
- 시스템별 관리 목록

---

## 2. 기능 요구사항 (G-SFR-AM-*)

### 2.1 관리자 로그인

🟢 **[G-SFR-AM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 로그인 화면에 접근하면 (`appleLoginPage`)
THE SYSTEM **MUST** 관리자 로그인 폼을 표시해야 한다

🟢 **[G-SFR-AM-002]** MVP _(confidence: 95%)_
WHEN 관리자가 시스템 로그인을 요청하면 (`appleSysLogin`)
THE SYSTEM **MUST** 시스템별 로그인을 처리해야 한다

🟢 **[G-SFR-AM-003]** MVP _(confidence: 95%)_
WHEN 관리자가 로그인을 요청하면 (`appleLogin`)
THE SYSTEM **MUST** 인증 후 관리자 세션을 생성해야 한다
- ID/PW 검증
- 접근 권한 확인
- 세션 생성

🟢 **[G-SFR-AM-004]** MVP _(confidence: 95%)_
WHEN 관리자가 로그아웃을 요청하면 (`appleLogout`)
THE SYSTEM **MUST** 세션을 종료해야 한다

### 2.2 관리 목록

🟢 **[G-SFR-AM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 관리 목록에 접근하면 (`selectManageList`)
THE SYSTEM **MUST** 관리 가능한 시스템/기능 목록을 표시해야 한다
- 시스템별 권한에 따라 표시

### 2.3 관리자 공지사항

🟢 **[G-SFR-AM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 공지사항 목록을 조회하면 (`selectNttList`)
THE SYSTEM **MUST** 관리자 공지사항 목록을 표시해야 한다
- 표시 항목: 제목, 작성자, 작성일, 조회수

🟢 **[G-SFR-AM-021]** MVP _(confidence: 95%)_
WHEN 관리자가 공지사항 상세를 조회하면 (`selectNoticeInfo`)
THE SYSTEM **MUST** 공지사항 전체 내용을 표시해야 한다

🟢 **[G-SFR-AM-022]** MVP _(confidence: 95%)_
WHEN 관리자가 공지사항 등록 화면에 접근하면 (`insertNttPage`)
THE SYSTEM **MUST** 공지사항 등록 폼을 표시해야 한다

🟢 **[G-SFR-AM-023]** MVP _(confidence: 95%)_
WHEN 관리자가 공지사항을 등록하면 (`insertNotice`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 제목 (필수)
- 내용 (필수)
- 첨부파일 (선택)
- 공지 기간 (선택)

🟢 **[G-SFR-AM-024]** MVP _(confidence: 95%)_
WHEN 관리자가 공지사항 수정 화면에 접근하면 (`updateNoticePage`)
THE SYSTEM **MUST** 공지사항 수정 폼을 표시해야 한다

🟢 **[G-SFR-AM-025]** MVP _(confidence: 95%)_
WHEN 관리자가 공지사항을 수정하면 (`updateNoticeInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-AM-026]** MVP _(confidence: 95%)_
WHEN 관리자가 공지사항을 삭제하면 (`deleteNoticeInfo`)
THE SYSTEM **MUST** 해당 공지사항을 삭제해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-AM-*)

🟢 **[G-INR-AM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/am/appleLoginPage.do` | 로그인 화면 |
| POST | `/apple/am/appleSysLogin.do` | 시스템 로그인 |
| POST | `/apple/am/appleLogin.do` | 로그인 |
| GET | `/apple/am/appleLogout.do` | 로그아웃 |
| GET | `/apple/am/selectManageList.do` | 관리 목록 |
| GET | `/apple/am/selectNttList.do` | 공지사항 목록 |
| GET | `/apple/am/selectNoticeInfo.do` | 공지사항 상세 |
| GET | `/apple/am/insertNttPage.do` | 공지 등록 화면 |
| POST | `/apple/am/insertNotice.do` | 공지사항 등록 |
| POST | `/apple/am/deleteNoticeInfo.do` | 공지사항 삭제 |
| GET | `/apple/am/updateNoticePage.do` | 공지 수정 화면 |
| POST | `/apple/am/updateNoticeInfo.do` | 공지사항 수정 |

---

## 4. 데이터 요구사항 (G-DAR-AM-*)

🟢 **[G-DAR-AM-001]** MVP
```yaml
AdminNotice:
  ntt_id: integer (PK, 공지ID)
  ntt_sj: string (제목)
  ntt_cn: text (내용)
  wrter_id: string (FK, 작성자ID)
  wrter_nm: string (작성자명)
  rdcnt: integer (조회수)
  notice_begin_de: date (공지 시작일)
  notice_end_de: date (공지 종료일)
  atch_file_id: string (FK, 첨부파일ID)
  creat_dt: datetime (등록일)
```

---

## 5. 보안 요구사항 (G-SER-AM-*)

🟢 **[G-SER-AM-001]** MVP
THE SYSTEM **MUST** 관리자 인증 없이 관리 기능에 접근하는 것을 차단해야 한다

🟢 **[G-SER-AM-002]** MVP
THE SYSTEM **MUST** 로그인 시 비밀번호를 안전하게 처리해야 한다
- 평문 전송 금지
- 해시 비교

🟢 **[G-SER-AM-003]** MVP
THE SYSTEM **MUST** 세션 타임아웃을 적용해야 한다
- 기본: 30분

---

## 6. 원본 코드 참조

```
Source: egovframework/nfu/ap/am/web/AmAppleMainController.java
Methods: 12
Confidence: 94% (AI refined from 66%)
```
