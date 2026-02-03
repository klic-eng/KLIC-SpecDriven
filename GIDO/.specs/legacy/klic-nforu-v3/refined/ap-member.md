# 회원 관리 (MmMber)

---
module_id: "ap-member"
module_name: "회원 관리"
module_name_en: "Member Management"
source_controller: "MmMberController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
시스템 회원(사용자)의 등록, 조회, 수정, 탈퇴 및 권한 관리를 수행한다.

### 1.2 주요 기능
- 회원 CRUD (등록/조회/수정/삭제)
- 회원 승인/반려
- 비밀번호 초기화
- 로그인 실패 횟수 초기화 (계정 잠금 해제)
- 회원 탈퇴 처리
- 회원별 권한 부여

### 1.3 회원 상태
```
가입신청 → 승인대기 → 정상 → 탈퇴
           ↓
         반려
```

---

## 2. 기능 요구사항 (G-SFR-MM-*)

### 2.1 회원 목록 조회

🟢 **[G-SFR-MM-001]** MVP _(confidence: 95%)_
WHEN 관리자가 회원 목록 페이지에 접근하면
THE SYSTEM **MUST** 등록된 회원 목록을 표시해야 한다
- 표시 항목: 회원ID, 이름, 이메일, 소속기관, 상태, 가입일

🟢 **[G-SFR-MM-002]** MVP _(confidence: 95%)_
WHEN 관리자가 시스템별 회원 목록을 요청하면 (`selectMberSysList`)
THE SYSTEM **MUST** 해당 시스템에 가입된 회원만 표시해야 한다

🟢 **[G-SFR-MM-003]** MVP _(confidence: 90%)_
WHEN 전체 회원 목록 조회 시 (`selectAllMberList`)
THE SYSTEM **MUST** 모든 시스템의 회원을 통합하여 표시해야 한다

🔵 **[G-SFR-MM-004]** Core _(confidence: 85%)_
WHEN 총관리자 목록 조회 시 (`selectMasterMberList`)
THE SYSTEM **SHOULD** 총관리자 권한을 가진 회원만 표시해야 한다

### 2.2 회원 등록

🟢 **[G-SFR-MM-010]** MVP _(confidence: 95%)_
WHEN 관리자가 회원 등록을 요청하면 (`insertCreateMberPage`)
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다:
- 회원ID (필수, 중복 불가)
- 비밀번호 (필수)
- 이름 (필수)
- 이메일 (필수)
- 휴대폰 (선택)
- 소속기관 (선택)

🟢 **[G-SFR-MM-011]** MVP _(confidence: 95%)_
WHEN 회원 등록이 완료되면
THE SYSTEM **MUST** 비밀번호를 Salt + SHA 방식으로 암호화하여 저장해야 한다

### 2.3 회원 정보 조회/수정

🟢 **[G-SFR-MM-020]** MVP _(confidence: 95%)_
WHEN 관리자가 회원 상세 정보를 요청하면 (`selectMberInfo`)
THE SYSTEM **MUST** 회원의 전체 정보를 표시해야 한다

🟢 **[G-SFR-MM-021]** MVP _(confidence: 95%)_
WHEN 관리자가 회원 정보 수정을 요청하면 (`updateMberAjax`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다
- 회원ID는 수정 불가

🔵 **[G-SFR-MM-022]** Core _(confidence: 90%)_
WHEN 수정 유형별 처리 시 (`updateMberAjax{updateType}`)
THE SYSTEM **SHOULD** updateType에 따라 다른 필드를 수정해야 한다

### 2.4 비밀번호 관리

🟢 **[G-SFR-MM-030]** MVP _(confidence: 95%)_
WHEN 관리자가 비밀번호 초기화를 요청하면 (`initlPasswordInfo`)
THE SYSTEM **MUST** 임시 비밀번호를 생성하고 회원에게 전달해야 한다

🟢 **[G-SFR-MM-031]** MVP _(confidence: 95%)_
WHEN 관리자가 로그인 실패 횟수 초기화를 요청하면 (`loginCntReset`)
THE SYSTEM **MUST** 로그인 실패 횟수를 0으로 리셋해야 한다
- 계정 잠금 해제 효과

### 2.5 회원 승인/탈퇴

🟢 **[G-SFR-MM-040]** MVP _(confidence: 95%)_
WHEN 관리자가 회원 승인을 요청하면 (`updateMberConfm`)
THE SYSTEM **MUST** 회원 상태를 '정상'으로 변경해야 한다

🟢 **[G-SFR-MM-041]** MVP _(confidence: 90%)_
WHEN 관리자가 회원 탈퇴 처리를 요청하면 (`secsnMberInfo`)
THE SYSTEM **MUST** 회원 상태를 '탈퇴'로 변경해야 한다
- 실제 데이터 삭제가 아닌 상태 변경 (논리 삭제)

🔵 **[G-SFR-MM-042]** Core _(confidence: 85%)_
WHEN 관리자가 회원 영구 삭제를 요청하면 (`deleteMberInfo`)
THE SYSTEM **SHOULD** 회원 데이터를 물리적으로 삭제해야 한다
- 관련 데이터 cascade 처리 필요

### 2.6 회원 권한 관리

🟢 **[G-SFR-MM-050]** MVP _(confidence: 90%)_
WHEN 관리자가 회원에게 부여 가능한 권한 목록을 요청하면 (`selectAuthorGiveList`)
THE SYSTEM **MUST** 사용 가능한 권한 목록을 반환해야 한다

🟢 **[G-SFR-MM-051]** MVP _(confidence: 90%)_
WHEN 관리자가 특정 회원의 권한 목록을 요청하면 (`selectAuthorMberList`)
THE SYSTEM **MUST** 해당 회원에게 부여된 권한 목록을 반환해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-MM-*)

### 3.1 API 엔드포인트

🟢 **[G-INR-MM-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/apple/mm/mber/selectMberSysList.do` | 시스템별 회원 목록 |
| GET | `/apple/mm/mber/selectMberTab.do` | 회원 탭 정보 |
| GET | `/apple/mm/mber/selectMasterMberList.do` | 총관리자 목록 |
| GET | `/apple/mm/mber/selectMberList.do` | 회원 목록 |
| GET | `/apple/mm/mber/selectAllMberList.do` | 전체 회원 목록 |
| GET | `/apple/mm/mber/selectMberInstt.do` | 회원 소속기관 |
| GET | `/apple/mm/mber/selectMberBaseInfo.do` | 회원 기본 정보 |
| GET | `/apple/mm/mber/selectMberInfo.do` | 회원 상세 정보 |
| POST | `/apple/mm/mber/loginCntReset.do` | 로그인 실패 초기화 |
| POST | `/apple/mm/mber/secsnMberInfo.do` | 회원 탈퇴 처리 |
| POST | `/apple/mm/mber/deleteMberInfo.do` | 회원 삭제 |
| POST | `/apple/mm/mber/updateMberAjax{type}.do` | 회원 정보 수정 |
| GET | `/apple/mm/mber/selectAuthorGiveList.do` | 부여 가능 권한 목록 |
| GET | `/apple/mm/mber/selectAuthorMberList.do` | 회원 권한 목록 |
| POST | `/apple/mm/mber/initlPasswordInfo.do` | 비밀번호 초기화 |
| GET | `/apple/mm/mber/mberConfmInfo.do` | 회원 승인 정보 |
| POST | `/apple/mm/mber/updateMberConfm.do` | 회원 승인 처리 |
| GET | `/apple/mm/mber/insertCreateMberPage.do` | 회원 등록 화면 |
| POST | `/apple/mm/mber/insertCreateMberInfo.do` | 회원 등록 처리 |

---

## 4. 보안 요구사항 (G-SER-MM-*)

🟢 **[G-SER-MM-001]** MVP _(confidence: 98%)_
THE SYSTEM **MUST** 회원 관리 기능은 관리자 권한이 있는 사용자만 접근 가능해야 한다

🟢 **[G-SER-MM-002]** MVP _(confidence: 98%)_
THE SYSTEM **MUST** 비밀번호는 평문으로 저장하지 않고 암호화해야 한다

🟢 **[G-SER-MM-003]** MVP _(confidence: 95%)_
THE SYSTEM **MUST** 비밀번호 초기화 시 임시 비밀번호는 1회용이어야 한다

🔵 **[G-SER-MM-004]** Core _(confidence: 90%)_
THE SYSTEM **SHOULD** 회원 정보 변경 이력을 감사 로그에 기록해야 한다

---

## 5. 데이터 요구사항 (G-DAR-MM-*)

### 5.1 회원 테이블

🟢 **[G-DAR-MM-001]** MVP
```yaml
Member:
  mber_id: string (PK, 회원ID)
  mber_password: string (암호화된 비밀번호)
  pw_salt: string (비밀번호 Salt)
  mber_nm: string (이름)
  mber_email: string (이메일)
  mber_telno: string (전화번호)
  instt_code: string (FK, 소속기관)
  mber_sttus: string (상태: 승인대기/정상/탈퇴)
  login_fail_cnt: integer (로그인 실패 횟수)
  sbscrb_dt: datetime (가입일)
  secsn_dt: datetime (탈퇴일)
```

---

## 6. 원본 코드 참조

```
Source: egovframework/nfu/ap/mm/web/MmMberController.java
Methods: 20
Confidence: 93% (AI refined from 65%)
```
