# User Authentication - 요구사항 명세서

> GIDO Style + EARS + RFC 2119 형식

## 1. 기능 요구사항 (G-FUN: Functional)

### 1.1 회원가입

**G-FUN-AUTH-001**: WHEN 사용자가 유효한 이메일, 비밀번호, 이름을 입력하면
    THE SYSTEM SHALL 새 계정을 생성하고 확인 이메일을 발송해야 한다 (MUST)

**G-FUN-AUTH-002**: WHEN 이미 등록된 이메일로 가입을 시도하면
    THE SYSTEM SHALL "이미 사용 중인 이메일입니다" 오류를 반환해야 한다 (MUST)

**G-FUN-AUTH-003**: WHEN 비밀번호가 8자 미만이거나 숫자/특수문자가 없으면
    THE SYSTEM SHALL 비밀번호 정책 위반 오류를 반환해야 한다 (MUST)

### 1.2 로그인

**G-FUN-AUTH-010**: WHEN 사용자가 유효한 이메일과 비밀번호를 입력하면
    THE SYSTEM SHALL 인증하고 JWT 액세스 토큰과 리프레시 토큰을 반환해야 한다 (MUST)

**G-FUN-AUTH-011**: WHEN 잘못된 비밀번호로 5회 이상 로그인 시도하면
    THE SYSTEM SHALL 계정을 30분간 잠금 처리해야 한다 (MUST)

**G-FUN-AUTH-012**: WHEN 로그인 성공 시
    THE SYSTEM SHOULD 마지막 로그인 시간과 IP를 기록해야 한다

### 1.3 토큰 관리

**G-FUN-AUTH-020**: WHEN 액세스 토큰이 만료되고 유효한 리프레시 토큰이 있으면
    THE SYSTEM SHALL 새 액세스 토큰을 발급해야 한다 (MUST)

**G-FUN-AUTH-021**: WHEN 사용자가 로그아웃하면
    THE SYSTEM SHALL 해당 리프레시 토큰을 무효화해야 한다 (MUST)

### 1.4 비밀번호 재설정

**G-FUN-AUTH-030**: WHEN 사용자가 비밀번호 재설정을 요청하면
    THE SYSTEM SHALL 1시간 유효한 재설정 링크를 이메일로 발송해야 한다 (MUST)

**G-FUN-AUTH-031**: WHEN 유효한 재설정 토큰과 새 비밀번호가 제공되면
    THE SYSTEM SHALL 비밀번호를 변경하고 모든 세션을 만료시켜야 한다 (MUST)

---

## 2. 운영/품질 요구사항 (G-OPS: Operational)

### 2.1 성능

**G-OPS-PERF-001**: THE SYSTEM SHALL 로그인 요청을 200ms 이내에 처리해야 한다 (MUST)

**G-OPS-PERF-002**: THE SYSTEM SHOULD 동시 1000명 로그인 요청을 처리할 수 있어야 한다

**G-OPS-PERF-003**: THE SYSTEM MAY 자주 사용되는 사용자 세션을 캐시할 수 있다

### 2.2 가용성

**G-OPS-AVAIL-001**: THE SYSTEM SHALL 99.9% 가용성을 유지해야 한다 (MUST)

**G-OPS-AVAIL-002**: THE SYSTEM SHOULD 장애 발생 시 5분 이내 자동 복구되어야 한다

### 2.3 보안

**G-OPS-SEC-001**: THE SYSTEM SHALL 모든 비밀번호를 bcrypt(cost=12)로 해시해야 한다 (MUST)

**G-OPS-SEC-002**: THE SYSTEM SHALL HTTPS/TLS 1.3을 통해서만 통신해야 한다 (MUST)

**G-OPS-SEC-003**: THE SYSTEM SHALL 모든 인증 이벤트를 감사 로그에 기록해야 한다 (MUST)

**G-OPS-SEC-004**: THE SYSTEM SHOULD Rate Limiting(분당 60회)을 적용해야 한다

---

## 3. 비즈니스 요구사항 (G-BIZ: Business Logic)

### 3.1 계정 정책

**G-BIZ-POLICY-001**: WHEN 계정이 90일간 비활성 상태이면
    THE SYSTEM SHALL 휴면 계정으로 전환하고 알림을 발송해야 한다 (MUST)

**G-BIZ-POLICY-002**: WHEN 사용자가 탈퇴를 요청하면
    THE SYSTEM SHALL 30일 유예 기간 후 데이터를 삭제해야 한다 (MUST)

**G-BIZ-POLICY-003**: THE SYSTEM SHOULD 14세 미만 가입을 제한해야 한다

### 3.2 권한 관리

**G-BIZ-ROLE-001**: THE SYSTEM SHALL User, Admin, SuperAdmin 역할을 지원해야 한다 (MUST)

**G-BIZ-ROLE-002**: WHEN Admin이 사용자 역할을 변경하면
    THE SYSTEM SHALL 변경 이력을 기록하고 알림을 발송해야 한다 (MUST)

---

## 4. 데이터 요구사항 (G-DAT: Data Schema)

### 4.1 User 스키마

**G-DAT-USER-001**: User 엔티티는 다음 필드를 포함해야 한다 (MUST):
- `id`: UUID (PK)
- `email`: VARCHAR(255) UNIQUE NOT NULL
- `password_hash`: VARCHAR(255) NOT NULL
- `name`: VARCHAR(100) NOT NULL
- `role`: ENUM('user', 'admin', 'superadmin') DEFAULT 'user'
- `status`: ENUM('active', 'locked', 'dormant', 'deleted')
- `created_at`: TIMESTAMP
- `updated_at`: TIMESTAMP
- `last_login_at`: TIMESTAMP NULL
- `login_attempts`: INT DEFAULT 0

### 4.2 Token 스키마

**G-DAT-TOKEN-001**: RefreshToken 엔티티는 다음 필드를 포함해야 한다 (MUST):
- `id`: UUID (PK)
- `user_id`: UUID (FK → User)
- `token_hash`: VARCHAR(255) NOT NULL
- `expires_at`: TIMESTAMP NOT NULL
- `revoked_at`: TIMESTAMP NULL
- `created_at`: TIMESTAMP

### 4.3 AuditLog 스키마

**G-DAT-AUDIT-001**: AuditLog 엔티티는 다음 필드를 포함해야 한다 (MUST):
- `id`: UUID (PK)
- `user_id`: UUID (FK → User) NULL
- `action`: VARCHAR(50) NOT NULL
- `ip_address`: VARCHAR(45)
- `user_agent`: TEXT
- `details`: JSONB
- `created_at`: TIMESTAMP

---

## 용어 정의

| 용어 | 정의 |
|------|------|
| JWT | JSON Web Token - 인증 토큰 형식 |
| 액세스 토큰 | 15분 유효, API 요청 시 사용 |
| 리프레시 토큰 | 7일 유효, 액세스 토큰 갱신용 |
| 휴면 계정 | 90일 이상 미접속 계정 |

---

## 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0 | 2026-01-25 | 초안 작성 | GIDO |
