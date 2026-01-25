---
spec_id: "test-auth"
version: "1.0.0"
title: "사용자 인증"
title_en: "User Authentication"
tier: "core"
status: draft
priority: high
created_at: "2026-01-25"
updated_at: "2026-01-25"
owner: "GIDO"
team: "Backend"
tags:
  - "authentication"
  - "security"
  - "jwt"
estimation:
  effort_days: 5
  complexity: medium
  risk_level: low
quality_gates:
  test_coverage: 80
  security_review: required
---

# 사용자 인증 - 요구사항 명세서

## 1. 개요

### 1.1 배경

사용자 인증은 시스템의 보안과 개인화된 서비스 제공을 위한 핵심 기능이다.

### 1.2 목표

- JWT 기반 인증 시스템 구현
- SNS 간편 로그인 지원
- 보안 강화 (비밀번호 암호화, 로그인 시도 제한)

---

## 2. 요구사항 상세

### 2.1. 기능 (G-SFR) ✅ MVP

**[G-SFR-AUTH-001] 이메일/비밀번호 로그인**
- **WHEN** 사용자가 유효한 이메일과 비밀번호를 입력하면,
- 시스템은 **MUST** 인증하고 JWT 토큰(access_token, refresh_token)을 반환해야 한다.

**[G-SFR-AUTH-002] 회원가입**
- **WHEN** 사용자가 이메일, 비밀번호, 이름을 입력하면,
- 시스템은 **MUST** 계정을 생성하고 이메일 인증 링크를 발송해야 한다.

**[G-SFR-AUTH-003] 로그아웃**
- **WHEN** 사용자가 로그아웃을 요청하면,
- 시스템은 **MUST** refresh_token을 무효화해야 한다.

**[G-SFR-AUTH-004] 토큰 갱신**
- **WHEN** access_token이 만료되고 유효한 refresh_token이 있으면,
- 시스템은 **MUST** 새로운 access_token을 발급해야 한다.

**[G-SFR-AUTH-005] SNS 로그인**
- **WHEN** 사용자가 SNS 로그인 버튼을 클릭하면,
- 시스템은 **SHOULD** 카카오, 네이버, 구글 계정으로 로그인을 제공해야 한다.

### 2.2. 데이터 (G-DAR) ✅ MVP

**[G-DAR-AUTH-001] 사용자 정보 저장**
- 시스템은 **MUST** 다음 사용자 정보를 저장해야 한다:
  - id (UUID)
  - email (unique)
  - password_hash (bcrypt)
  - name
  - created_at, updated_at

**[G-DAR-AUTH-002] 세션 정보 저장**
- 시스템은 **MUST** Redis에 세션 정보를 저장하고 TTL(24h)을 설정해야 한다.

**[G-DAR-AUTH-003] 로그인 이력 저장**
- 시스템은 **SHOULD** 로그인 시도 이력(IP, 시간, 성공여부)을 저장해야 한다.

### 2.3. 인터페이스 (G-INR) ✅ MVP

**[G-INR-AUTH-001] 로그인 폼**
- 시스템은 **MUST** 이메일, 비밀번호 입력 필드와 로그인 버튼을 제공해야 한다.

**[G-INR-AUTH-002] 반응형 디자인**
- **WHILE** 모바일 기기(< 768px)로 접속하는 경우,
- 시스템은 **MUST** 터치 친화적인 로그인 화면을 제공해야 한다.

**[G-INR-AUTH-003] 에러 메시지**
- **WHEN** 로그인 실패 시,
- 시스템은 **MUST** 사용자에게 명확한 에러 메시지를 표시해야 한다.

### 2.4. 제약 (G-COR) ✅ MVP

**[G-COR-AUTH-001] 기술 스택 제약**
- 시스템은 **MUST** Node.js + Express 기반으로 구현해야 한다.

**[G-COR-AUTH-002] 일정 제약**
- 시스템은 **MUST** 2주 내에 MVP를 완료해야 한다.

**[G-COR-AUTH-003] 외부 의존성 제약**
- 시스템은 **SHOULD** 유료 서비스 의존성을 최소화해야 한다.

### 2.5. 성능 (G-PER) 🔵 Core+

**[G-PER-AUTH-001] 인증 응답 시간**
- 시스템은 **MUST** 로그인 요청에 대해 500ms 이내에 응답해야 한다.
- 조건: 동시 사용자 100명

**[G-PER-AUTH-002] 토큰 검증 시간**
- 시스템은 **MUST** JWT 토큰 검증을 50ms 이내에 완료해야 한다.

### 2.6. 보안 (G-SER) 🔵 Core+

**[G-SER-AUTH-001] 비밀번호 암호화**
- **WHEN** 사용자가 비밀번호를 설정할 때,
- 시스템은 **MUST** bcrypt(cost=12)로 암호화하여 저장해야 한다.

**[G-SER-AUTH-002] 로그인 시도 제한**
- **WHEN** 5회 연속 로그인 실패 시,
- 시스템은 **MUST** 계정을 15분간 잠금 처리해야 한다.

**[G-SER-AUTH-003] HTTPS 필수**
- 시스템은 **MUST** 모든 인증 API를 HTTPS로만 제공해야 한다.

**[G-SER-AUTH-004] JWT 보안**
- 시스템은 **MUST** access_token 만료시간을 15분으로 설정해야 한다.
- 시스템은 **MUST** refresh_token 만료시간을 7일로 설정해야 한다.

### 2.7. 테스트 (G-TER) 🔵 Core+

**[G-TER-AUTH-001] 단위 테스트 커버리지**
- 인증 모듈은 **MUST** 80% 이상의 코드 커버리지를 유지해야 한다.

**[G-TER-AUTH-002] 통합 테스트**
- 시스템은 **MUST** 다음 시나리오에 대한 통합 테스트를 포함해야 한다:
  - 정상 로그인/로그아웃
  - 잘못된 비밀번호
  - 토큰 갱신
  - 계정 잠금

**[G-TER-AUTH-003] 보안 테스트**
- 시스템은 **SHOULD** SQL Injection, XSS 취약점 테스트를 통과해야 한다.

---

## 3. 수락 기준 (Acceptance Criteria)

- [ ] [G-SFR-AUTH-001] 유효한 자격증명으로 로그인 시 JWT 토큰 반환
- [ ] [G-SFR-AUTH-002] 회원가입 후 이메일 인증 링크 발송
- [ ] [G-SER-AUTH-001] 비밀번호가 bcrypt로 암호화되어 저장됨
- [ ] [G-SER-AUTH-002] 5회 실패 후 계정 잠금 동작
- [ ] [G-PER-AUTH-001] 로그인 응답 시간 500ms 이내
- [ ] [G-TER-AUTH-001] 테스트 커버리지 80% 이상

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-25 | 초안 작성 (Core 티어) | GIDO |
