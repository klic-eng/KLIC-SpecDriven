# Phase 1: 인증/권한 시스템 - 요구사항 정의서

---
spec_id: "edu-homepage-platform/phase-1-auth"
version: "1.0.0"
title: "인증/권한 시스템"
title_en: "Authentication & Authorization System"
status: draft
priority: high
tier: MVP
created_at: "2026-01-27"
updated_at: "2026-01-27"
parent_spec: "edu-homepage-platform"
phase: 1
duration: "2주"

# 자동화용 요구사항 테이블
requirements:
  functional:
    # 로그인/로그아웃
    - { id: G-SFR-LO-001, tier: MVP, priority: MUST, status: pending, desc: "로그인 페이지 표시" }
    - { id: G-SFR-LO-002, tier: MVP, priority: MUST, status: pending, desc: "ID/PW 인증 처리" }
    - { id: G-SFR-LO-003, tier: MVP, priority: MUST, status: pending, desc: "JWT 토큰 발급" }
    - { id: G-SFR-LO-004, tier: MVP, priority: MUST, status: pending, desc: "로그인 실패 횟수 제한" }
    - { id: G-SFR-LO-005, tier: MVP, priority: MUST, status: pending, desc: "로그아웃 처리" }
    - { id: G-SFR-LO-006, tier: Core, priority: SHOULD, status: pending, desc: "아이디 찾기" }
    - { id: G-SFR-LO-007, tier: Core, priority: SHOULD, status: pending, desc: "비밀번호 찾기/재설정" }
    - { id: G-SFR-LO-008, tier: MVP, priority: MUST, status: pending, desc: "비밀번호 변경" }
    - { id: G-SFR-LO-009, tier: Core, priority: SHOULD, status: pending, desc: "토큰 갱신" }
    # 회원 관리
    - { id: G-SFR-MM-001, tier: MVP, priority: MUST, status: pending, desc: "회원 목록 조회" }
    - { id: G-SFR-MM-002, tier: MVP, priority: MUST, status: pending, desc: "회원 등록" }
    - { id: G-SFR-MM-003, tier: MVP, priority: MUST, status: pending, desc: "회원 상세 조회" }
    - { id: G-SFR-MM-004, tier: MVP, priority: MUST, status: pending, desc: "회원 정보 수정" }
    - { id: G-SFR-MM-005, tier: MVP, priority: MUST, status: pending, desc: "회원 승인/반려" }
    - { id: G-SFR-MM-006, tier: MVP, priority: MUST, status: pending, desc: "비밀번호 초기화" }
    - { id: G-SFR-MM-007, tier: MVP, priority: MUST, status: pending, desc: "계정 잠금 해제" }
    - { id: G-SFR-MM-008, tier: Core, priority: SHOULD, status: pending, desc: "회원 탈퇴 처리" }
    - { id: G-SFR-MM-009, tier: Product, priority: MAY, status: pending, desc: "회원 영구 삭제" }
    # 권한 관리
    - { id: G-SFR-AU-001, tier: MVP, priority: MUST, status: pending, desc: "권한 목록 조회" }
    - { id: G-SFR-AU-002, tier: MVP, priority: MUST, status: pending, desc: "권한 등록" }
    - { id: G-SFR-AU-003, tier: MVP, priority: MUST, status: pending, desc: "권한 수정/삭제" }
    - { id: G-SFR-AU-004, tier: MVP, priority: MUST, status: pending, desc: "회원-권한 매핑" }
    - { id: G-SFR-AU-005, tier: Core, priority: SHOULD, status: pending, desc: "메뉴별 권한 설정" }
  interface:
    - { id: G-INR-001, tier: MVP, priority: MUST, status: pending, desc: "인증 REST API" }
    - { id: G-INR-002, tier: MVP, priority: MUST, status: pending, desc: "회원관리 REST API" }
    - { id: G-INR-003, tier: MVP, priority: MUST, status: pending, desc: "권한관리 REST API" }
    - { id: G-INR-004, tier: MVP, priority: MUST, status: pending, desc: "React 로그인 UI" }
    - { id: G-INR-005, tier: MVP, priority: MUST, status: pending, desc: "React 회원관리 UI" }
  data:
    - { id: G-DAR-001, tier: MVP, priority: MUST, status: pending, desc: "회원 테이블" }
    - { id: G-DAR-002, tier: MVP, priority: MUST, status: pending, desc: "권한 테이블" }
    - { id: G-DAR-003, tier: MVP, priority: MUST, status: pending, desc: "회원-권한 매핑 테이블" }
    - { id: G-DAR-004, tier: Core, priority: SHOULD, status: pending, desc: "로그인 이력 테이블" }
  security:
    - { id: G-SER-001, tier: MVP, priority: MUST, status: pending, desc: "비밀번호 암호화" }
    - { id: G-SER-002, tier: MVP, priority: MUST, status: pending, desc: "JWT 토큰 보안" }
    - { id: G-SER-003, tier: MVP, priority: MUST, status: pending, desc: "RBAC 권한 검증" }
    - { id: G-SER-004, tier: MVP, priority: MUST, status: pending, desc: "세션 타임아웃" }
    - { id: G-SER-005, tier: Core, priority: SHOULD, status: pending, desc: "감사 로그" }
  constitution:
    - { id: G-COR-CONST-001, tier: MVP, priority: MUST, status: pending, desc: "TDD 준수" }
    - { id: G-COR-CONST-002, tier: MVP, priority: MUST, status: pending, desc: "시크릿 하드코딩 금지" }

tags: [auth, security, jwt, rbac, member, phase-1]
estimation:
  complexity: "high"
  scope: "medium"
quality_gates:
  test_coverage: 80
  lint_pass: true
related_files:
  - "src/main/java/egovframework/edu/auth/"
  - "src/main/java/egovframework/edu/member/"
  - "frontend/src/pages/auth/"
  - "frontend/src/pages/admin/member/"
dependencies: []
legacy_refs:
  - ".specs/legacy/klic-nforu-v3/refined/co-login.md"
  - ".specs/legacy/klic-nforu-v3/refined/ap-member.md"
  - ".specs/legacy/klic-nforu-v3/refined/ap-authority.md"
---

## 1. 개요 (Overview)

### 1.1 목적 (Purpose)

교육기관 홈페이지 플랫폼의 인증 및 권한 관리 시스템을 구축하여 보안된 사용자 접근 관리를 제공한다.

### 1.2 배경 (Background)

- 레거시 KLIC nForU v3.3의 co-login, ap-member, ap-authority 모듈 마이그레이션 필요
- Session 기반 인증에서 JWT 기반 Stateless 인증으로 전환 필요
- Spring Security 6.x + eGovFrame 5.0 통합 보안 체계 구축 필요

### 1.3 범위 (Scope)

| 모듈 | 레거시 | 신규 | 기능 |
|------|--------|------|------|
| 로그인 | co-login | auth-service | 로그인/로그아웃, 토큰 관리 |
| 회원 | ap-member | member-service | 회원 CRUD, 승인/탈퇴 |
| 권한 | ap-authority | authority-service | 권한 CRUD, 매핑 관리 |

### 1.4 기술 스택 (Technology Stack)

- **Backend**: eGovFramework 5.0.0 + Spring Boot 3.x + Spring Security 6.x
- **Frontend**: React 19 + React Router + Zustand
- **Database**: PostgreSQL 15+ / Tibero 7
- **Auth**: JWT (Access + Refresh Token)

---

## 2. 사용자 스토리 (User Stories)

### 2.1 인증 사용자 스토리

**US-AUTH-001: 로그인**
```
AS A 사용자
I WANT TO 아이디와 비밀번호로 로그인
SO THAT 시스템의 개인화된 서비스를 이용할 수 있다

Acceptance Criteria:
- 로그인 폼에 아이디, 비밀번호 입력 필드가 표시된다
- 로그인 성공 시 JWT 토큰이 발급된다
- 로그인 실패 시 적절한 에러 메시지가 표시된다
- 5회 실패 시 계정이 잠긴다
```

**US-AUTH-002: 로그아웃**
```
AS A 사용자
I WANT TO 로그아웃
SO THAT 내 정보 보호를 위해 세션을 종료할 수 있다

Acceptance Criteria:
- 로그아웃 버튼 클릭 시 토큰이 무효화된다
- 로그인 페이지로 리다이렉트된다
```

**US-AUTH-003: 비밀번호 찾기**
```
AS A 사용자
I WANT TO 비밀번호를 찾을 수 있다
SO THAT 비밀번호를 잊어버려도 계정에 접근할 수 있다

Acceptance Criteria:
- 본인 확인(이름+이메일) 후 재설정 링크가 발송된다
- 재설정 링크 유효시간은 30분이다
```

### 2.2 관리자 사용자 스토리

**US-ADMIN-001: 회원 등록**
```
AS A 관리자
I WANT TO 새로운 회원을 등록할 수 있다
SO THAT 교직원/학생들이 시스템을 이용할 수 있다

Acceptance Criteria:
- 회원 정보(아이디, 비밀번호, 이름, 이메일)를 입력한다
- 중복 아이디/이메일 검증이 수행된다
- 등록 시 회원 상태는 '승인대기'이다
```

**US-ADMIN-002: 회원 승인**
```
AS A 관리자
I WANT TO 가입 신청을 승인/반려할 수 있다
SO THAT 적격한 사용자만 시스템을 이용하게 한다

Acceptance Criteria:
- 승인대기 회원 목록을 조회한다
- 승인 시 회원 상태가 '정상'으로 변경된다
- 반려 시 사유 입력이 필수이다
```

**US-ADMIN-003: 권한 관리**
```
AS A 총관리자
I WANT TO 회원에게 권한을 부여/회수할 수 있다
SO THAT 역할에 맞는 기능만 이용하게 한다

Acceptance Criteria:
- 회원별 권한 목록을 표시한다
- 권한 부여/회수가 즉시 반영된다
- 자기 자신의 권한은 수정할 수 없다
```

---

## 3. 기능 요구사항 (Functional Requirements)

### 3.1 로그인/로그아웃 (G-SFR-LO-*)

#### 3.1.1 로그인 페이지

🟢 **[G-SFR-LO-001]** MVP
WHEN 사용자가 로그인 페이지에 접근하면
THE SYSTEM **MUST** 로그인 폼을 표시해야 한다
- 입력 필드: 아이디, 비밀번호
- 옵션: 아이디 저장, 자동 로그인
- 링크: 아이디 찾기, 비밀번호 찾기, 회원가입

#### 3.1.2 로그인 처리

🟢 **[G-SFR-LO-002]** MVP
WHEN 사용자가 ID와 비밀번호를 입력하여 로그인을 요청하면
THE SYSTEM **MUST** 다음 절차로 인증해야 한다:
1. 회원 정보 조회 (MBER_ID)
2. 계정 상태 확인 (정상/잠금/탈퇴)
3. 비밀번호 검증 (Salt + SHA-256)
4. 로그인 실패 횟수 확인

```java
// 비밀번호 검증 로직
String inputHash = SHA256Util.encrypt(salt + inputPassword);
boolean isValid = inputHash.equals(storedPassword);
```

🟢 **[G-SFR-LO-003]** MVP
WHEN 로그인이 성공하면
THE SYSTEM **MUST** JWT 토큰을 발급해야 한다
- Access Token: 15분 (Header: Authorization)
- Refresh Token: 7일 (HttpOnly Cookie)

```json
{
  "accessToken": "eyJhbGciOiJIUzI1NiIs...",
  "refreshToken": "eyJhbGciOiJIUzI1NiIs...",
  "tokenType": "Bearer",
  "expiresIn": 900
}
```

🟢 **[G-SFR-LO-004]** MVP
WHEN 로그인 실패 횟수가 5회 이상이면
THE SYSTEM **MUST** 계정을 잠그고 오류 메시지를 반환해야 한다
- 잠금 시 관리자 또는 본인 인증으로 해제

🟢 **[G-SFR-LO-005]** MVP
WHEN 사용자가 로그아웃을 요청하면
THE SYSTEM **MUST** 토큰을 무효화해야 한다
- Access Token: 블랙리스트 등록 (Redis 권장)
- Refresh Token: DB에서 삭제

#### 3.1.3 아이디/비밀번호 찾기

🔵 **[G-SFR-LO-006]** Core
WHEN 사용자가 아이디 찾기를 요청하면
THE SYSTEM **SHOULD** 본인 확인 후 마스킹된 아이디를 표시해야 한다
- 본인 확인: 이름 + 이메일 또는 휴대폰 인증
- 마스킹: `abc***@domain.com`

🔵 **[G-SFR-LO-007]** Core
WHEN 사용자가 비밀번호 찾기를 요청하면
THE SYSTEM **SHOULD** 본인 확인 후 비밀번호 재설정 링크를 발송해야 한다
- 재설정 링크 유효시간: 30분
- 이메일 또는 SMS 발송

🟢 **[G-SFR-LO-008]** MVP
WHEN 사용자가 비밀번호 변경을 요청하면
THE SYSTEM **MUST** 현재 비밀번호 확인 후 변경해야 한다
- 비밀번호 정책: 8자 이상, 영문+숫자+특수문자 조합
- 최근 3개 비밀번호 재사용 금지

#### 3.1.4 토큰 갱신

🔵 **[G-SFR-LO-009]** Core
WHEN Access Token이 만료되면
THE SYSTEM **SHOULD** Refresh Token으로 새 토큰을 발급해야 한다
- Refresh Token 유효 시: 새 Access Token 발급
- Refresh Token 만료 시: 재로그인 요청

---

### 3.2 회원 관리 (G-SFR-MM-*)

#### 3.2.1 회원 목록

🟢 **[G-SFR-MM-001]** MVP
WHEN 관리자가 회원 목록 페이지에 접근하면
THE SYSTEM **MUST** 등록된 회원 목록을 표시해야 한다

| 필드 | 설명 | 검색 | 정렬 |
|------|------|------|------|
| MBER_ID | 회원 ID | ✅ | ✅ |
| MBER_NM | 이름 | ✅ | ✅ |
| MBER_EMAIL | 이메일 | ✅ | - |
| MBER_STTUS | 상태 | ✅ (필터) | - |
| FRST_REGIST_DT | 가입일 | - | ✅ |

- 페이징: 기본 20건/페이지
- 검색: 아이디, 이름, 이메일
- 필터: 상태 (전체/승인대기/정상/잠금/탈퇴)

#### 3.2.2 회원 등록

🟢 **[G-SFR-MM-002]** MVP
WHEN 관리자가 회원 등록을 요청하면
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다

| 필드 | 필수 | 검증 |
|------|------|------|
| MBER_ID | ✅ | 영문+숫자, 4-20자, 중복불가 |
| PASSWORD | ✅ | 8자 이상, 영문+숫자+특수문자 |
| MBER_NM | ✅ | 2-50자 |
| MBER_EMAIL | ✅ | 이메일 형식, 중복불가 |
| MBTLNUM | - | 휴대폰 형식 |
| INSTT_CODE | - | 소속기관 코드 |

#### 3.2.3 회원 조회/수정

🟢 **[G-SFR-MM-003]** MVP
WHEN 관리자가 회원 상세 정보를 요청하면
THE SYSTEM **MUST** 회원의 전체 정보를 표시해야 한다
- 기본 정보 + 권한 정보 + 로그인 이력

🟢 **[G-SFR-MM-004]** MVP
WHEN 관리자가 회원 정보 수정을 요청하면
THE SYSTEM **MUST** 수정된 정보를 저장해야 한다
- 회원 ID는 수정 불가
- 변경 이력 기록

#### 3.2.4 회원 승인/상태 관리

🟢 **[G-SFR-MM-005]** MVP
WHEN 관리자가 회원 승인을 요청하면
THE SYSTEM **MUST** 회원 상태를 변경해야 한다
- 승인대기 → 정상: 승인
- 승인대기 → 반려: 사유 입력 필수

🟢 **[G-SFR-MM-006]** MVP
WHEN 관리자가 비밀번호 초기화를 요청하면
THE SYSTEM **MUST** 임시 비밀번호를 생성하고 회원에게 전달해야 한다
- 임시 비밀번호: 8자 랜덤 생성
- 최초 로그인 시 변경 강제

🟢 **[G-SFR-MM-007]** MVP
WHEN 관리자가 계정 잠금 해제를 요청하면
THE SYSTEM **MUST** 로그인 실패 횟수를 초기화해야 한다
- LOGIN_FAIL_CNT = 0
- MBER_STTUS = '정상'

#### 3.2.5 회원 탈퇴/삭제

🔵 **[G-SFR-MM-008]** Core
WHEN 관리자가 회원 탈퇴 처리를 요청하면
THE SYSTEM **SHOULD** 회원 상태를 '탈퇴'로 변경해야 한다
- 논리 삭제 (데이터 보존)
- SECSN_DT 기록

🟡 **[G-SFR-MM-009]** Product
WHEN 관리자가 회원 영구 삭제를 요청하면
THE SYSTEM **MAY** 회원 데이터를 물리적으로 삭제할 수 있다
- 관련 데이터 Cascade 처리
- 총관리자만 실행 가능

---

### 3.3 권한 관리 (G-SFR-AU-*)

#### 3.3.1 권한 체계

```
ROLE_SUPER_ADMIN (총관리자)
├── ROLE_ADMIN (관리자)
│   ├── ROLE_CONTENT_ADMIN (콘텐츠관리자)
│   └── ROLE_USER_ADMIN (회원관리자)
└── ROLE_USER (일반사용자)
```

#### 3.3.2 권한 CRUD

🟢 **[G-SFR-AU-001]** MVP
WHEN 관리자가 권한 목록 페이지에 접근하면
THE SYSTEM **MUST** 등록된 권한 목록을 표시해야 한다
- 권한코드, 권한명, 설명, 회원수, 등록일

🟢 **[G-SFR-AU-002]** MVP
WHEN 관리자가 새 권한 등록을 요청하면
THE SYSTEM **MUST** 다음 정보를 입력받아야 한다
- AUTHOR_CODE: 영문 대문자 + 언더스코어 (예: ROLE_EDITOR)
- AUTHOR_NM: 권한명
- AUTHOR_DC: 설명

🟢 **[G-SFR-AU-003]** MVP
WHEN 관리자가 권한 수정/삭제를 요청하면
THE SYSTEM **MUST** 처리해야 한다
- 수정: 권한명, 설명만 가능 (코드 불변)
- 삭제: 매핑된 회원이 없을 때만 가능

#### 3.3.3 회원-권한 매핑

🟢 **[G-SFR-AU-004]** MVP
WHEN 관리자가 회원에게 권한을 부여/회수하면
THE SYSTEM **MUST** 매핑 정보를 저장/삭제해야 한다
- 다중 권한 부여 가능
- 자기 자신의 권한은 수정 불가

🔵 **[G-SFR-AU-005]** Core
WHEN 관리자가 메뉴별 권한을 설정하면
THE SYSTEM **SHOULD** 메뉴-권한 매핑을 저장해야 한다
- 메뉴 접근 권한 설정
- URL 패턴 기반 접근 제어

---

## 4. 인터페이스 요구사항 (Interface Requirements)

### 4.1 인증 API (G-INR-001)

🟢 **[G-INR-001]** MVP

| Method | Endpoint | 설명 | 인증 |
|--------|----------|------|------|
| POST | `/api/v1/auth/login.do` | 로그인 | - |
| POST | `/api/v1/auth/logout.do` | 로그아웃 | ✅ |
| POST | `/api/v1/auth/refresh.do` | 토큰 갱신 | Refresh |
| POST | `/api/v1/auth/password.do` | 비밀번호 변경 | ✅ |
| POST | `/api/v1/auth/find-id.do` | 아이디 찾기 | - |
| POST | `/api/v1/auth/find-pw.do` | 비밀번호 찾기 | - |
| POST | `/api/v1/auth/reset-pw.do` | 비밀번호 재설정 | - |

### 4.2 회원관리 API (G-INR-002)

🟢 **[G-INR-002]** MVP

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/mber/selectMberList.do` | 회원 목록 | ADMIN |
| GET | `/api/v1/mber/selectMber.do` | 회원 상세 | ADMIN |
| POST | `/api/v1/mber/insertMber.do` | 회원 등록 | ADMIN |
| PUT | `/api/v1/mber/updateMber.do` | 회원 수정 | ADMIN |
| POST | `/api/v1/mber/approveMber.do` | 회원 승인 | ADMIN |
| POST | `/api/v1/mber/rejectMber.do` | 회원 반려 | ADMIN |
| POST | `/api/v1/mber/resetPassword.do` | 비밀번호 초기화 | ADMIN |
| POST | `/api/v1/mber/unlockAccount.do` | 잠금 해제 | ADMIN |
| POST | `/api/v1/mber/withdrawMber.do` | 회원 탈퇴 | ADMIN |
| DELETE | `/api/v1/mber/deleteMber.do` | 회원 삭제 | SUPER_ADMIN |

### 4.3 권한관리 API (G-INR-003)

🟢 **[G-INR-003]** MVP

| Method | Endpoint | 설명 | 권한 |
|--------|----------|------|------|
| GET | `/api/v1/author/selectAuthorList.do` | 권한 목록 | SUPER_ADMIN |
| GET | `/api/v1/author/selectAuthor.do` | 권한 상세 | SUPER_ADMIN |
| POST | `/api/v1/author/insertAuthor.do` | 권한 등록 | SUPER_ADMIN |
| PUT | `/api/v1/author/updateAuthor.do` | 권한 수정 | SUPER_ADMIN |
| DELETE | `/api/v1/author/deleteAuthor.do` | 권한 삭제 | SUPER_ADMIN |
| GET | `/api/v1/author/selectMberByAuthor.do` | 권한별 회원 | SUPER_ADMIN |
| POST | `/api/v1/author/grantAuthor.do` | 권한 부여 | SUPER_ADMIN |
| POST | `/api/v1/author/revokeAuthor.do` | 권한 회수 | SUPER_ADMIN |

### 4.4 React UI (G-INR-004, G-INR-005)

🟢 **[G-INR-004]** MVP - 로그인 UI

```
frontend/src/
├── pages/
│   └── auth/
│       ├── LoginPage.tsx       # 로그인
│       ├── FindIdPage.tsx      # 아이디 찾기
│       ├── FindPwPage.tsx      # 비밀번호 찾기
│       └── ResetPwPage.tsx     # 비밀번호 재설정
├── components/
│   └── auth/
│       ├── LoginForm.tsx
│       └── PasswordChangeModal.tsx
└── hooks/
    └── useAuth.ts              # 인증 상태 관리
```

🟢 **[G-INR-005]** MVP - 회원관리 UI

```
frontend/src/
├── pages/
│   └── admin/
│       ├── member/
│       │   ├── MemberListPage.tsx
│       │   ├── MemberDetailPage.tsx
│       │   └── MemberFormPage.tsx
│       └── authority/
│           ├── AuthorityListPage.tsx
│           └── AuthorityFormPage.tsx
└── components/
    └── admin/
        ├── MemberTable.tsx
        ├── MemberSearchForm.tsx
        └── AuthorityTree.tsx
```

---

## 5. 데이터 요구사항 (Data Requirements)

### 5.1 회원 테이블 (G-DAR-001)

🟢 **[G-DAR-001]** MVP

```sql
CREATE TABLE COMTN_MBER (
    MBER_ID         VARCHAR(20)     PRIMARY KEY,
    PASSWORD        VARCHAR(200)    NOT NULL,
    PW_SALT         VARCHAR(100)    NOT NULL,
    MBER_NM         VARCHAR(50)     NOT NULL,
    MBER_EMAIL      VARCHAR(100)    NOT NULL UNIQUE,
    MBTLNUM         VARCHAR(20),
    INSTT_CODE      VARCHAR(20),
    MBER_STTUS      VARCHAR(10)     NOT NULL DEFAULT 'P',  -- P:승인대기, A:정상, L:잠금, W:탈퇴
    LOGIN_FAIL_CNT  INT             NOT NULL DEFAULT 0,
    LAST_LOGIN_DT   TIMESTAMP,
    PW_CHANGE_DT    TIMESTAMP,
    FRST_REGIST_DT  TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    LAST_UPDT_DT    TIMESTAMP,
    SECSN_DT        TIMESTAMP,

    CONSTRAINT FK_MBER_INSTT FOREIGN KEY (INSTT_CODE) REFERENCES COMTN_INSTT(INSTT_CODE)
);

CREATE INDEX IDX_MBER_EMAIL ON COMTN_MBER(MBER_EMAIL);
CREATE INDEX IDX_MBER_STTUS ON COMTN_MBER(MBER_STTUS);
```

### 5.2 권한 테이블 (G-DAR-002)

🟢 **[G-DAR-002]** MVP

```sql
CREATE TABLE COMTN_AUTHOR (
    AUTHOR_CODE     VARCHAR(30)     PRIMARY KEY,
    AUTHOR_NM       VARCHAR(60)     NOT NULL,
    AUTHOR_DC       VARCHAR(200),
    AUTHOR_CREAT_DT TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    AUTHOR_UPDT_DT  TIMESTAMP
);

-- 초기 데이터
INSERT INTO COMTN_AUTHOR VALUES ('ROLE_SUPER_ADMIN', '총관리자', '시스템 전체 관리 권한', CURRENT_TIMESTAMP, NULL);
INSERT INTO COMTN_AUTHOR VALUES ('ROLE_ADMIN', '관리자', '일반 관리 권한', CURRENT_TIMESTAMP, NULL);
INSERT INTO COMTN_AUTHOR VALUES ('ROLE_USER', '일반사용자', '일반 사용자 권한', CURRENT_TIMESTAMP, NULL);
```

### 5.3 회원-권한 매핑 테이블 (G-DAR-003)

🟢 **[G-DAR-003]** MVP

```sql
CREATE TABLE COMTN_MBER_AUTHOR (
    MBER_ID         VARCHAR(20)     NOT NULL,
    AUTHOR_CODE     VARCHAR(30)     NOT NULL,
    GRANT_DT        TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,
    GRANT_USER_ID   VARCHAR(20),

    PRIMARY KEY (MBER_ID, AUTHOR_CODE),
    CONSTRAINT FK_MBER_AUTH_MBER FOREIGN KEY (MBER_ID) REFERENCES COMTN_MBER(MBER_ID) ON DELETE CASCADE,
    CONSTRAINT FK_MBER_AUTH_AUTHOR FOREIGN KEY (AUTHOR_CODE) REFERENCES COMTN_AUTHOR(AUTHOR_CODE)
);
```

### 5.4 토큰/로그인 이력 테이블 (G-DAR-004)

🔵 **[G-DAR-004]** Core

```sql
-- Refresh Token 저장
CREATE TABLE COMTN_REFRESH_TOKEN (
    TOKEN_ID        VARCHAR(36)     PRIMARY KEY,
    MBER_ID         VARCHAR(20)     NOT NULL,
    TOKEN_VALUE     VARCHAR(500)    NOT NULL,
    EXPIRES_AT      TIMESTAMP       NOT NULL,
    CREATED_AT      TIMESTAMP       NOT NULL DEFAULT CURRENT_TIMESTAMP,

    CONSTRAINT FK_TOKEN_MBER FOREIGN KEY (MBER_ID) REFERENCES COMTN_MBER(MBER_ID) ON DELETE CASCADE
);

-- 로그인 이력
CREATE TABLE COMTN_LOGIN_HIST (
    HIST_ID         BIGSERIAL       PRIMARY KEY,
    MBER_ID         VARCHAR(20)     NOT NULL,
    LOGIN_DT        TIMESTAMP       NOT NULL,
    LOGIN_IP        VARCHAR(50),
    LOGIN_RESULT    VARCHAR(10),    -- SUCCESS, FAIL, LOCKED
    FAIL_REASON     VARCHAR(100),
    USER_AGENT      VARCHAR(500)
);

CREATE INDEX IDX_LOGIN_HIST_MBER ON COMTN_LOGIN_HIST(MBER_ID, LOGIN_DT DESC);
```

---

## 6. 보안 요구사항 (Security Requirements)

### 6.1 비밀번호 보안 (G-SER-001)

🟢 **[G-SER-001]** MVP
THE SYSTEM **MUST** 비밀번호를 안전하게 관리해야 한다

```java
// Salt 생성 (사용자별 고유)
String salt = SecureRandomUtil.generateSalt(32);

// 비밀번호 암호화
String hashedPassword = SHA256Util.encrypt(salt + rawPassword);
```

- 정책: 8자 이상, 영문+숫자+특수문자
- 저장: Salt + SHA-256 해시
- 만료: 90일 권장 (설정 가능)

### 6.2 JWT 보안 (G-SER-002)

🟢 **[G-SER-002]** MVP
THE SYSTEM **MUST** JWT 토큰을 안전하게 관리해야 한다

```yaml
jwt:
  secret: ${JWT_SECRET}          # 환경변수로 관리
  access-expiration: 900000      # 15분
  refresh-expiration: 604800000  # 7일
  issuer: edu-homepage-platform
```

- Access Token: Authorization Header
- Refresh Token: HttpOnly, Secure Cookie
- 토큰 블랙리스트: Redis 또는 DB

### 6.3 RBAC 검증 (G-SER-003)

🟢 **[G-SER-003]** MVP
THE SYSTEM **MUST** 모든 요청에 대해 권한을 검증해야 한다

```java
@PreAuthorize("hasRole('ADMIN')")
@GetMapping("/api/v1/mber/selectMberList.do")
public ResponseEntity<?> selectMberList() { ... }
```

### 6.4 세션/타임아웃 (G-SER-004)

🟢 **[G-SER-004]** MVP
THE SYSTEM **MUST** 세션 타임아웃을 설정해야 한다
- Access Token: 15분
- Refresh Token: 7일
- 유휴 시간 초과 시 자동 로그아웃

### 6.5 감사 로그 (G-SER-005)

🔵 **[G-SER-005]** Core
THE SYSTEM **SHOULD** 중요 작업을 감사 로그에 기록해야 한다
- 로그인 성공/실패
- 회원 정보 변경
- 권한 변경

---

## 7. 헌법 준수 요구사항 (Constitution Requirements)

🟢 **[G-COR-CONST-001]** MVP
THE SYSTEM **MUST** TDD 원칙을 준수해야 한다
- 모든 Service 메서드에 대해 테스트 코드 선작성
- 테스트 커버리지 80% 이상

🟢 **[G-COR-CONST-002]** MVP
THE SYSTEM **MUST** 시크릿을 하드코딩하지 않아야 한다
- JWT Secret: 환경변수
- DB Password: 환경변수 또는 Vault
- application.yml에 평문 저장 금지

---

## 8. 전자정부 표준 준수 (Government Standards Compliance)

### 8.1 보안 (Security)

**IF** 시스템이 전자정부 표준을 준수한다면 **THE SYSTEM SHALL** 다음 보안 요구사항을 만족해야 한다 (MUST):

| 항목 | 기준 | 준수 방법 |
|------|------|-----------|
| 비밀번호 보안 | Salt+SHA-256 | 사용자별 고유 Salt 생성 |
| 세션 관리 | 15분 타임아웃 | Access Token 15분 만료 |
| 로그인 실패 제한 | 5회 잠금 | LOGIN_FAIL_CNT 관리 |
| 감사 로그 | 2년 보관 | COMTN_LOGIN_HIST 테이블 |
| 입력 검증 | 모든 사용자 입력 | @Valid 어노테이션 |

### 8.2 접근성 (Accessibility)

**WHERE** 웹 접근성이 필요한 경우 **THE SYSTEM SHALL** 다음을 준수해야 한다 (SHOULD):

| 항목 | 기준 | 준수 방법 |
|------|------|-----------|
| 키보드 네비게이션 | 모든 기능 | Tab 인덱스 설정 |
| 색상 대비율 | 4.5:1 이상 | WCAG 2.1 AA |
| 스크린 리더 | ARIA 라벨 | React aria-* 속성 |
| 포커스 표시 | 명확한 표시 | outline 스타일 |

### 8.3 데이터 (Data)

**WHEN** 민감 정보를 처리할 때 **THE SYSTEM SHALL** 다음을 준수해야 한다 (MUST):

| 항목 | 기준 | 준수 방법 |
|------|------|-----------|
| 비밀번호 | 암호화 저장 | Salt + SHA-256 |
| 이메일 | 마스킹 표시 | abc***@domain.com |
| 로그 | 민감 정보 필터링 | Logback Masking |
| 백업 | 암호화 | GPG 암호화 |

### 8.4 성능 (Performance)

**IF** 성능 기준이 설정되면 **THE SYSTEM SHALL** 다음을 만족해야 한다 (SHOULD):

| 항목 | 목표값 | 측정 방법 |
|------|--------|-----------|
| 로그인 응답 시간 | < 300ms (p95) | JMeter |
| 토큰 검증 시간 | < 50ms | 벤치마크 |
| 회원 목록 조회 | < 200ms (p95) | JMeter |
| 동시 접속 | >= 1,000명 | JMeter |

---

## 9. 사용자 피드백 (User Feedback)

### 9.1 기존 피드백

1. "로그인 폼이 너무 복잡함" → 아이디 저장, 자동 로그인 옵션 추가 필요
2. "비밀번호 찾기가 어려움" → 이메일/휴대폰 선택 가능하게 개선
3. "회원 승인이 느림" → 일괄 승인 기능 추가 필요

### 9.2 개선 계획

- [ ] 소셜 로그인 연동 (Google, Naver)
- [ ] 다중 인증 (MFA) 지원
- [ ] 비밀번호 만료 알림
- [ ] 로그인 이력 대시보드

---

## 10. 품질 게이트 (Quality Gates)

### 10.1 코드 품질

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 테스트 커버리지 | >= 80% | `mvn jacoco:report` |
| 린트 경고 | 0 | `mvn checkstyle:check` |
| 복잡도 | 10 이하 | PMD 복잡도 검사 |
| 중복 코드 | < 5% | CPD 중복 코드 검사 |

### 10.2 성능 기준

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| API 응답 시간 | < 300ms (p95) | JMeter 부하 테스트 |
| 메모리 사용량 | < 512MB | 프로파일링 |
| 시작 시간 | < 10초 | 타이머 측정 |

### 10.3 보안 기준

| 기준 | 목표값 | 검증 방법 |
|------|--------|-----------|
| 취약점 | 0 (High) | OWASP Dependency Check |
| 시크릿 노출 | 0 | Gitleaks 스캔 |
| 권한 검증 | 100% | 코드 리뷰 |

---

## 11. 테스트 계획 (Test Plan)

### 11.1 단위 테스트

```
test/
├── java/egovframework/edu/
│   ├── auth/
│   │   ├── AuthServiceTest.java
│   │   └── JwtTokenProviderTest.java
│   ├── member/
│   │   └── MemberServiceTest.java
│   └── authority/
│       └── AuthorityServiceTest.java
```

### 11.2 통합 테스트

- 로그인 → 토큰 발급 → API 호출 → 로그아웃
- 회원 등록 → 권한 부여 → 로그인 → 접근 검증

### 11.3 E2E 테스트

- Playwright 또는 Cypress
- 로그인 시나리오
- 회원 CRUD 시나리오

---

## 12. 레거시 참조 (Legacy References)

| 신규 | 레거시 파일 | 신뢰도 |
|------|-------------|--------|
| auth-service | co-login.md | 95% |
| member-service | ap-member.md | 93% |
| authority-service | ap-authority.md | 94% |

상세 스펙: `.specs/legacy/klic-nforu-v3/refined/`
