# User Authentication - 태스크 목록

> TDD 방식: RED → GREEN → REFACTOR

## Phase 1: 데이터 레이어 (G-DAT-*)

### Task 1.1: User 스키마 구현
- **요구사항**: G-DAT-USER-001
- **우선순위**: P0

- [ ] RED: User 모델 테스트 작성
  - [ ] 필수 필드 검증 테스트
  - [ ] 이메일 유니크 제약 테스트
  - [ ] 상태 enum 값 테스트
- [ ] GREEN: Prisma 스키마 정의
  ```prisma
  model User {
    id            String   @id @default(uuid())
    email         String   @unique
    passwordHash  String   @map("password_hash")
    name          String
    role          Role     @default(USER)
    status        Status   @default(ACTIVE)
    createdAt     DateTime @default(now())
    updatedAt     DateTime @updatedAt
    lastLoginAt   DateTime?
    loginAttempts Int      @default(0)
  }
  ```
- [ ] REFACTOR: 인덱스 최적화

### Task 1.2: RefreshToken 스키마 구현
- **요구사항**: G-DAT-TOKEN-001
- **우선순위**: P0

- [ ] RED: RefreshToken 모델 테스트
- [ ] GREEN: Prisma 스키마 정의
- [ ] REFACTOR: FK 제약조건 검증

### Task 1.3: AuditLog 스키마 구현
- **요구사항**: G-DAT-AUDIT-001
- **우선순위**: P1

- [ ] RED: AuditLog 모델 테스트
- [ ] GREEN: Prisma 스키마 정의
- [ ] REFACTOR: 파티셔닝 전략 적용

---

## Phase 2: 인증 핵심 기능 (G-FUN-AUTH-*)

### Task 2.1: 회원가입 구현
- **요구사항**: G-FUN-AUTH-001, G-FUN-AUTH-002, G-FUN-AUTH-003
- **우선순위**: P0

- [ ] RED: 회원가입 테스트
  - [ ] 정상 가입 테스트
  - [ ] 중복 이메일 테스트 (G-FUN-AUTH-002)
  - [ ] 비밀번호 정책 테스트 (G-FUN-AUTH-003)
- [ ] GREEN: RegisterService 구현
  ```typescript
  // src/services/auth/register.service.ts
  async register(dto: RegisterDto): Promise<User>
  ```
- [ ] GREEN: POST /auth/register 엔드포인트
- [ ] REFACTOR: 에러 핸들링 개선

### Task 2.2: 로그인 구현
- **요구사항**: G-FUN-AUTH-010, G-FUN-AUTH-011, G-FUN-AUTH-012
- **우선순위**: P0

- [ ] RED: 로그인 테스트
  - [ ] 정상 로그인 테스트 (G-FUN-AUTH-010)
  - [ ] 잠금 테스트 (G-FUN-AUTH-011)
  - [ ] 로그인 기록 테스트 (G-FUN-AUTH-012)
- [ ] GREEN: LoginService 구현
- [ ] GREEN: JWT 토큰 생성 로직
- [ ] GREEN: POST /auth/login 엔드포인트
- [ ] REFACTOR: 로그인 시도 카운터 최적화

### Task 2.3: 토큰 갱신 구현
- **요구사항**: G-FUN-AUTH-020, G-FUN-AUTH-021
- **우선순위**: P0

- [ ] RED: 토큰 갱신 테스트
  - [ ] 정상 갱신 테스트 (G-FUN-AUTH-020)
  - [ ] 로그아웃 시 무효화 테스트 (G-FUN-AUTH-021)
- [ ] GREEN: TokenService 구현
- [ ] GREEN: POST /auth/refresh 엔드포인트
- [ ] GREEN: POST /auth/logout 엔드포인트
- [ ] REFACTOR: 토큰 블랙리스트 Redis 적용

### Task 2.4: 비밀번호 재설정 구현
- **요구사항**: G-FUN-AUTH-030, G-FUN-AUTH-031
- **우선순위**: P1

- [ ] RED: 비밀번호 재설정 테스트
  - [ ] 재설정 요청 테스트 (G-FUN-AUTH-030)
  - [ ] 재설정 완료 테스트 (G-FUN-AUTH-031)
- [ ] GREEN: PasswordResetService 구현
- [ ] GREEN: 이메일 발송 연동
- [ ] REFACTOR: 재설정 토큰 보안 강화

---

## Phase 3: 보안/품질 (G-OPS-*)

### Task 3.1: 성능 최적화
- **요구사항**: G-OPS-PERF-001, G-OPS-PERF-002, G-OPS-PERF-003
- **우선순위**: P1

- [ ] 성능 테스트 환경 구축
- [ ] 200ms 응답 시간 벤치마크 (G-OPS-PERF-001)
- [ ] 동시 1000명 부하 테스트 (G-OPS-PERF-002)
- [ ] Redis 세션 캐시 구현 (G-OPS-PERF-003)

### Task 3.2: 보안 강화
- **요구사항**: G-OPS-SEC-001, G-OPS-SEC-002, G-OPS-SEC-003, G-OPS-SEC-004
- **우선순위**: P0

- [ ] bcrypt cost=12 적용 (G-OPS-SEC-001)
- [ ] TLS 1.3 설정 (G-OPS-SEC-002)
- [ ] 감사 로그 미들웨어 (G-OPS-SEC-003)
- [ ] Rate Limiter 구현 (G-OPS-SEC-004)

---

## Phase 4: 비즈니스 로직 (G-BIZ-*)

### Task 4.1: 계정 정책 구현
- **요구사항**: G-BIZ-POLICY-001, G-BIZ-POLICY-002, G-BIZ-POLICY-003
- **우선순위**: P2

- [ ] 휴면 계정 전환 배치 (G-BIZ-POLICY-001)
- [ ] 탈퇴 유예 기간 처리 (G-BIZ-POLICY-002)
- [ ] 나이 제한 검증 (G-BIZ-POLICY-003)

### Task 4.2: 역할 관리 구현
- **요구사항**: G-BIZ-ROLE-001, G-BIZ-ROLE-002
- **우선순위**: P1

- [ ] RBAC 미들웨어 구현 (G-BIZ-ROLE-001)
- [ ] 역할 변경 알림 (G-BIZ-ROLE-002)

---

## 진행 현황

| Phase | 완료 | 총 | 진행률 |
|-------|------|-----|--------|
| Phase 1: 데이터 | 0 | 3 | 0% |
| Phase 2: 인증 | 0 | 4 | 0% |
| Phase 3: 보안 | 0 | 2 | 0% |
| Phase 4: 비즈니스 | 0 | 2 | 0% |
| **전체** | **0** | **11** | **0%** |

---

## 의존성 그래프

```
Phase 1 (데이터)
    └── Task 1.1 (User)
        └── Task 1.2 (Token)
        └── Task 1.3 (Audit)

Phase 2 (인증) ← depends on Phase 1
    └── Task 2.1 (회원가입)
    └── Task 2.2 (로그인) ← depends on 2.1
    └── Task 2.3 (토큰) ← depends on 2.2
    └── Task 2.4 (비밀번호) ← depends on 2.1

Phase 3 (보안) ← depends on Phase 2
Phase 4 (비즈니스) ← depends on Phase 2
```
