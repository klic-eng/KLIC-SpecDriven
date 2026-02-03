# 로그인/인증 관리 (loLogin)

---
module_id: "co-login"
module_name: "로그인/인증 관리"
module_name_en: "Authentication Management"
source_controller: "loLoginController.java"
status: refined
confidence: 95%
refined_at: "2026-01-26"
refined_by: "AI"
---

## 1. 모듈 개요

### 1.1 목적
사용자 인증(로그인/로그아웃), 아이디/비밀번호 찾기, 비밀번호 변경 기능을 제공한다.

### 1.2 주요 기능
- 일반 로그인 (ID/Password + SHA 암호화 + Salt)
- 교직원 인증 로그인 (인증키 기반)
- 로그인 실패 횟수 제한 (5회)
- 아이디 찾기
- 비밀번호 찾기/변경
- 로그아웃

### 1.3 보안 특성
- 비밀번호 SHA 암호화
- Salt 적용 (사용자별 고유 salt)
- 로그인 실패 5회 시 계정 잠금
- 세션 기반 인증

---

## 2. 기능 요구사항 (G-SFR-LO-*)

### 2.1 로그인

🟢 **[G-SFR-LO-001]** MVP _(confidence: 98%)_
WHEN 사용자가 로그인 페이지에 접근하면
THE SYSTEM **MUST** 로그인 폼을 표시해야 한다
- 단, 이미 로그인된 상태면 "이미 로그인이 된 상태입니다" 메시지 표시

🟢 **[G-SFR-LO-002]** MVP _(confidence: 98%)_
WHEN 사용자가 ID와 비밀번호를 입력하여 로그인을 요청하면
THE SYSTEM **MUST** 다음 절차로 인증해야 한다:
1. 사용자 Salt 조회 (`lo_login.selectMberSaltInfo`)
2. 입력 비밀번호 = Salt + Password → SHA 암호화
3. DB 저장 비밀번호와 비교 (`lo_login.selectMberInfo`)

🟢 **[G-SFR-LO-003]** MVP _(confidence: 95%)_
WHEN 교직원 인증 로그인(loginType=1)이 요청되면
THE SYSTEM **MUST** 인증키 기반으로 검증해야 한다 (`lo_login.selectMberInfoForCertiKey`)

🟢 **[G-SFR-LO-004]** MVP _(confidence: 98%)_
WHEN 로그인 실패 횟수가 5회 이상이면
THE SYSTEM **MUST** 로그인을 차단하고 오류 메시지를 반환해야 한다

🟢 **[G-SFR-LO-005]** MVP _(confidence: 95%)_
WHEN 로그인이 성공하면
THE SYSTEM **MUST** 세션에 사용자 정보를 저장해야 한다
- 사용자 ID, 이름, 권한 정보 등

### 2.2 로그아웃

🟢 **[G-SFR-LO-010]** MVP _(confidence: 98%)_
WHEN 사용자가 로그아웃을 요청하면
THE SYSTEM **MUST** 세션을 무효화하고 로그인 페이지로 리다이렉트해야 한다

### 2.3 아이디 찾기

🟢 **[G-SFR-LO-020]** MVP _(confidence: 90%)_
WHEN 사용자가 아이디 찾기를 요청하면
THE SYSTEM **MUST** 본인 확인 정보(이름, 이메일 또는 휴대폰)를 입력받아야 한다

🟢 **[G-SFR-LO-021]** MVP _(confidence: 90%)_
WHEN 본인 확인이 완료되면
THE SYSTEM **MUST** 마스킹된 아이디를 표시해야 한다 (예: abc***@domain.com)

### 2.4 비밀번호 찾기

🟢 **[G-SFR-LO-030]** MVP _(confidence: 90%)_
WHEN 사용자가 비밀번호 찾기를 요청하면
THE SYSTEM **MUST** ID와 본인 확인 정보를 입력받아야 한다

🟢 **[G-SFR-LO-031]** MVP _(confidence: 90%)_
WHEN 본인 확인이 완료되면
THE SYSTEM **MUST** 임시 비밀번호를 발급하거나 비밀번호 재설정 링크를 제공해야 한다

### 2.5 비밀번호 변경

🟢 **[G-SFR-LO-040]** MVP _(confidence: 95%)_
WHEN 비밀번호 변경 주기가 도래하면
THE SYSTEM **MUST** 비밀번호 변경 알림을 표시해야 한다 (`updatePasswordAlert`)

🟢 **[G-SFR-LO-041]** MVP _(confidence: 95%)_
WHEN 사용자가 비밀번호 변경을 요청하면
THE SYSTEM **MUST** 현재 비밀번호, 새 비밀번호, 새 비밀번호 확인을 입력받아야 한다

🟢 **[G-SFR-LO-042]** MVP _(confidence: 95%)_
WHEN 새 비밀번호가 정책을 충족하면
THE SYSTEM **MUST** Salt + 새 비밀번호를 SHA 암호화하여 저장해야 한다

---

## 3. 인터페이스 요구사항 (G-INR-LO-*)

### 3.1 API 엔드포인트

🟢 **[G-INR-LO-001]** MVP
| Method | URL | 설명 |
|--------|-----|------|
| GET | `/{ctx}/lo/login/loginPage.do` | 로그인 페이지 |
| POST | `/{ctx}/lo/login/login.do` | 로그인 처리 |
| GET | `/{ctx}/lo/login/logout.do` | 로그아웃 |
| GET | `/{ctx}/lo/login/searchIdPage.do` | 아이디 찾기 페이지 |
| POST | `/{ctx}/lo/login/searchId.do` | 아이디 찾기 처리 |
| GET | `/{ctx}/lo/login/searchPwPage.do` | 비밀번호 찾기 페이지 |
| POST | `/{ctx}/lo/login/searchPw.do` | 비밀번호 찾기 처리 |
| GET | `/{ctx}/lo/login/updatePasswordAlert.do` | 비밀번호 변경 알림 |
| GET | `/{ctx}/lo/login/updatePasswordPage.do` | 비밀번호 변경 페이지 |
| POST | `/{ctx}/lo/login/updatePasswordAfter.do` | 비밀번호 변경 처리 |

> `{ctx}`: 시스템 컨텍스트 (apple, orange 등 멀티테넌트 지원)

---

## 4. 보안 요구사항 (G-SER-LO-*)

🟢 **[G-SER-LO-001]** MVP _(confidence: 98%)_
THE SYSTEM **MUST** 비밀번호를 Salt + SHA 방식으로 암호화해야 한다
```java
String pullPw = pwSalt + mberPassword;
String encryptedPw = CommonUtil.encryptSha(pullPw);
```

🟢 **[G-SER-LO-002]** MVP _(confidence: 98%)_
THE SYSTEM **MUST** 로그인 실패 시 실패 횟수를 기록하고, 5회 이상 시 계정을 잠가야 한다

🟢 **[G-SER-LO-003]** MVP _(confidence: 95%)_
THE SYSTEM **MUST** 세션 타임아웃을 설정해야 한다 (기본 30분)

🔵 **[G-SER-LO-004]** Core _(confidence: 85%)_
THE SYSTEM **SHOULD** 로그인 성공/실패 이력을 로그에 기록해야 한다

🔵 **[G-SER-LO-005]** Core _(confidence: 85%)_
THE SYSTEM **SHOULD** 동시 로그인을 제한하거나 기존 세션을 만료시켜야 한다

---

## 5. 데이터 요구사항 (G-DAR-LO-*)

### 5.1 회원 인증 정보

🟢 **[G-DAR-LO-001]** MVP
```yaml
MemberAuth:
  mber_id: string (PK, 아이디)
  mber_password: string (SHA 암호화된 비밀번호)
  pw_salt: string (비밀번호 Salt)
  login_fail_cnt: integer (로그인 실패 횟수)
  last_login_dt: datetime (마지막 로그인 일시)
  pw_change_dt: datetime (비밀번호 변경일)
```

---

## 6. 비기능 요구사항

### 6.1 성능
- 로그인 처리: 500ms 이내
- 동시 로그인 처리: 100 TPS 이상

### 6.2 가용성
- 인증 서비스 가용률: 99.9% 이상

---

## 7. 원본 코드 참조

```
Source: egovframework/nfu/co/lo/web/loLoginController.java
Lines: ~500
Methods: 10
Confidence: 95% (AI refined from 65%)
```
