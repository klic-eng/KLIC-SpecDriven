# 회원가입/구독 관리 (SbSbscrb)

---
module_id: "co-subscribe"
module_name: "회원가입/구독 관리"
module_name_en: "Subscribe & Registration Management"
source_controller: "sbSbscrbController.java"
status: refined
confidence: 93%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
사용자 회원가입 및 정보 관리를 수행한다.

### 1.2 주요 기능
- 회원가입 단계별 처리
- 회원 정보 조회/수정
- 자녀 정보 관리
- 회원 탈퇴
- 개인정보 동의 처리

---

## 2. 기능 요구사항 (G-SFR-SB-*)

### 2.1 회원가입

🟢 **[G-SFR-SB-001]** MVP _(confidence: 95%)_
WHEN 사용자가 회원가입 1단계에 접근하면 (`insertSbscrbInfo01`)
THE SYSTEM **MUST** 약관 동의 화면을 표시해야 한다

🟢 **[G-SFR-SB-002]** MVP _(confidence: 95%)_
WHEN 사용자가 회원가입 2단계에 접근하면 (`insertSbscrbInfo02`)
THE SYSTEM **MUST** 본인인증 화면을 표시해야 한다

🟢 **[G-SFR-SB-003]** MVP _(confidence: 95%)_
WHEN 사용자가 회원가입 3단계에 접근하면 (`insertSbscrbInfo03`)
THE SYSTEM **MUST** 정보 입력 화면을 표시해야 한다

🟢 **[G-SFR-SB-004]** MVP _(confidence: 95%)_
WHEN 사용자가 회원가입 4단계에 접근하면 (`insertSbscrbInfo04`)
THE SYSTEM **MUST** 가입 완료 화면을 표시해야 한다

🟢 **[G-SFR-SB-005]** MVP _(confidence: 95%)_
WHEN 사용자가 회원가입을 완료하면 (`insertSbscrbInfo`)
THE SYSTEM **MUST** 회원 정보를 저장해야 한다

🟢 **[G-SFR-SB-006]** MVP _(confidence: 90%)_
WHEN 회원 ID 중복을 검사하면 (`selectMberIdInfo`)
THE SYSTEM **MUST** 중복 여부를 반환해야 한다

### 2.2 회원 정보 관리

🟢 **[G-SFR-SB-010]** MVP _(confidence: 95%)_
WHEN 사용자가 회원 정보를 조회하면 (`selectSbscrbInfo`)
THE SYSTEM **MUST** 회원 정보를 표시해야 한다

🟢 **[G-SFR-SB-011]** MVP _(confidence: 95%)_
WHEN 사용자가 회원 정보를 수정하면 (`updateSbscrbInfo`)
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다

🟢 **[G-SFR-SB-012]** MVP _(confidence: 90%)_
WHEN 사용자가 시스템 탈퇴를 요청하면 (`deleteMberSysInfo`)
THE SYSTEM **MUST** 시스템에서 회원을 제거해야 한다

🟢 **[G-SFR-SB-013]** MVP _(confidence: 90%)_
WHEN 사용자가 완전 탈퇴를 요청하면 (`secsnMberInfo`)
THE SYSTEM **MUST** 모든 회원 정보를 삭제해야 한다

### 2.3 자녀 정보 관리

🔵 **[G-SFR-SB-020]** Core _(confidence: 88%)_
WHEN 사용자가 자녀 정보를 등록하면 (`insertChldrnInfo`)
THE SYSTEM **SHOULD** 자녀 정보를 저장해야 한다

🔵 **[G-SFR-SB-021]** Core _(confidence: 88%)_
WHEN 사용자가 자녀 정보를 수정하면 (`updateChldrnInfo`)
THE SYSTEM **SHOULD** 수정된 정보를 저장해야 한다

🔵 **[G-SFR-SB-022]** Core _(confidence: 88%)_
WHEN 사용자가 자녀 정보를 삭제하면 (`deleteChldrnInfo`)
THE SYSTEM **SHOULD** 자녀 정보를 삭제해야 한다

### 2.4 학급 홈페이지 연동

🔵 **[G-SFR-SB-030]** Core _(confidence: 85%)_
WHEN 학급 홈페이지 정보를 조회하면 (`selectMbClasHmpgInfo`)
THE SYSTEM **SHOULD** 회원의 학급 홈페이지 정보를 반환해야 한다

🔵 **[G-SFR-SB-031]** Core _(confidence: 85%)_
WHEN 소속 기관 정보를 조회하면 (`selectSbscrbInstt`)
THE SYSTEM **SHOULD** 회원의 소속 기관을 반환해야 한다

🔵 **[G-SFR-SB-032]** Core _(confidence: 85%)_
WHEN 시스템 학급 목록을 조회하면 (`selectSysClasList`)
THE SYSTEM **SHOULD** 해당 시스템의 학급 목록을 반환해야 한다

### 2.5 개인정보 동의

🔵 **[G-SFR-SB-040]** Core _(confidence: 88%)_
WHEN 개인정보 동의 화면에 접근하면 (`indvdlinfoAgerPage`)
THE SYSTEM **SHOULD** 개인정보 동의 화면을 표시해야 한다

🔵 **[G-SFR-SB-041]** Core _(confidence: 88%)_
WHEN 사용자가 동의를 등록하면 (`insertAgreAt`)
THE SYSTEM **SHOULD** 동의 정보를 저장해야 한다

### 2.6 회원 유형 선택

🔵 **[G-SFR-SB-050]** Core _(confidence: 88%)_
WHEN 회원 유형 선택 화면에 접근하면 (`insertMberTyPage`)
THE SYSTEM **SHOULD** 회원 유형 선택 화면을 표시해야 한다

🔵 **[G-SFR-SB-051]** Core _(confidence: 88%)_
WHEN 사용자가 회원 유형을 등록하면 (`insertMberTy`)
THE SYSTEM **SHOULD** 회원 유형을 저장해야 한다

### 2.7 분류 및 PIN 관리

🔵 **[G-SFR-SB-060]** Core _(confidence: 85%)_
WHEN 분류 목록을 조회하면 (`selectClsfList`)
THE SYSTEM **SHOULD** 분류 목록을 반환해야 한다

🔵 **[G-SFR-SB-061]** Core _(confidence: 85%)_
WHEN PIN 등록 화면에 접근하면 (`insertSbscrbPinPage`)
THE SYSTEM **SHOULD** PIN 등록 화면을 표시해야 한다

🔵 **[G-SFR-SB-062]** Core _(confidence: 85%)_
WHEN 사용자가 PIN을 등록하면 (`insertSbscrbPin`)
THE SYSTEM **SHOULD** PIN 정보를 저장해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-SB-*)

🟢 **[G-INR-SB-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/sb/sbscrb/insertSbscrbInfo01.do` | 가입 1단계 |
| GET | `/{ctx}/sb/sbscrb/insertSbscrbInfo02.do` | 가입 2단계 |
| GET | `/{ctx}/sb/sbscrb/insertSbscrbInfo03.do` | 가입 3단계 |
| GET | `/{ctx}/sb/sbscrb/insertSbscrbInfo04.do` | 가입 4단계 |
| POST | `/{ctx}/sb/sbscrb/insertSbscrbInfo.do` | 회원가입 완료 |
| GET | `/{ctx}/sb/sbscrb/selectMberIdInfo.do` | ID 중복 체크 |
| GET | `/{ctx}/sb/sbscrb/selectMbClasHmpgInfo.do` | 학급 홈페이지 |
| GET | `/{ctx}/sb/sbscrb/selectSbscrbInfo.do` | 회원 정보 조회 |
| POST | `/{ctx}/sb/sbscrb/updateSbscrbInfo.do` | 회원 정보 수정 |
| POST | `/{ctx}/sb/sbscrb/updateChldrnInfo.do` | 자녀 정보 수정 |
| POST | `/{ctx}/sb/sbscrb/deleteMberSysInfo.do` | 시스템 탈퇴 |
| POST | `/{ctx}/sb/sbscrb/deleteChldrnInfo.do` | 자녀 정보 삭제 |
| POST | `/{ctx}/sb/sbscrb/insertChldrnInfo.do` | 자녀 정보 등록 |
| POST | `/{ctx}/sb/sbscrb/secsnMberInfo.do` | 완전 탈퇴 |
| GET | `/{ctx}/sb/sbscrb/selectSbscrbInstt.do` | 소속 기관 |
| GET | `/{ctx}/sb/sbscrb/indvdlinfoAgerPage.do` | 개인정보 동의 |
| POST | `/{ctx}/sb/sbscrb/insertAgreAt.do` | 동의 등록 |
| GET | `/{ctx}/sb/sbscrb/insertMberTyPage.do` | 회원유형 선택 |
| POST | `/{ctx}/sb/sbscrb/insertMberTy.do` | 회원유형 등록 |
| GET | `/{ctx}/sb/sbscrb/selectClsfList.do` | 분류 목록 |
| GET | `/{ctx}/sb/sbscrb/selectSysClasList.do` | 시스템 학급 |
| GET | `/{ctx}/sb/sbscrb/insertSbscrbPinPage.do` | PIN 등록 화면 |
| POST | `/{ctx}/sb/sbscrb/insertSbscrbPin.do` | PIN 등록 |

---

## 4. 데이터 요구사항 (G-DAR-SB-*)

🟢 **[G-DAR-SB-001]** MVP
```yaml
Subscribe:
  mber_id: string (PK, 회원ID)
  mber_nm: string (회원명)
  password: string (비밀번호 해시)
  email: string (이메일)
  mbtlnum: string (휴대폰)
  mber_ty: string (회원유형)
  instt_code: string (소속기관코드)
  clas_id: integer (학급ID)
  pin: string (PIN)
  agre_at: boolean (동의여부)
  sbscrb_dt: datetime (가입일)
```

### 4.2 자녀 정보 테이블

🔵 **[G-DAR-SB-002]** Core
```yaml
Children:
  chldrn_id: integer (PK, 자녀ID)
  parent_id: string (FK, 부모ID)
  chldrn_nm: string (자녀명)
  clas_id: integer (학급ID)
  regist_dt: datetime (등록일)
```

---

## 5. 원본 코드 참조

```
Source: egovframework/nfu/co/sb/web/sbSbscrbController.java
Methods: 23
Confidence: 93% (AI refined from 65%)
```
