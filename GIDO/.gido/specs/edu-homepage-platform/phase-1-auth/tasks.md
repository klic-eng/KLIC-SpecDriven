# Phase 1: 인증/권한 시스템 - 구현 계획 및 작업 목록

---
spec_id: "edu-homepage-platform/phase-1-auth"
phase: "tasks"
version: "1.0.0"
created_at: "2026-01-27"
updated_at: "2026-01-27"

# 자동화용 마일스톤 테이블
milestones:
  - { id: M1, name: "프로젝트 초기화", type: primary, status: pending }
  - { id: M2, name: "Backend 인증", type: primary, status: pending, depends_on: [M1] }
  - { id: M3, name: "Backend 회원관리", type: primary, status: pending, depends_on: [M2] }
  - { id: M4, name: "Backend 권한관리", type: primary, status: pending, depends_on: [M2] }
  - { id: M5, name: "Frontend 인증", type: primary, status: pending, depends_on: [M2] }
  - { id: M6, name: "Frontend 회원관리", type: primary, status: pending, depends_on: [M3, M5] }
  - { id: M7, name: "통합 테스트", type: secondary, status: pending, depends_on: [M4, M6] }

# 자동화용 작업 테이블
tasks:
  # M1: 프로젝트 초기화
  - { id: TASK-001, milestone: M1, reqs: [], ac: [], status: pending, desc: "Backend 프로젝트 생성" }
  - { id: TASK-002, milestone: M1, reqs: [], ac: [], status: pending, depends_on: [TASK-001], desc: "Frontend 프로젝트 생성" }
  - { id: TASK-003, milestone: M1, reqs: [G-DAR-001, G-DAR-002, G-DAR-003], ac: [], status: pending, depends_on: [TASK-001], desc: "DB 스키마 생성" }
  # M2: Backend 인증
  - { id: TASK-010, milestone: M2, reqs: [G-SER-001], ac: [AC-001], status: pending, depends_on: [TASK-003], desc: "비밀번호 암호화 유틸" }
  - { id: TASK-011, milestone: M2, reqs: [G-SER-002], ac: [AC-002], status: pending, depends_on: [TASK-003], desc: "JWT Provider 구현" }
  - { id: TASK-012, milestone: M2, reqs: [G-SER-003], ac: [AC-003], status: pending, depends_on: [TASK-011], desc: "Security Config 구현" }
  - { id: TASK-013, milestone: M2, reqs: [G-SFR-LO-002, G-SFR-LO-003], ac: [AC-004], status: pending, depends_on: [TASK-012], desc: "AuthService 구현" }
  - { id: TASK-014, milestone: M2, reqs: [G-INR-001], ac: [AC-004], status: pending, depends_on: [TASK-013], desc: "AuthController 구현" }
  - { id: TASK-015, milestone: M2, reqs: [G-SFR-LO-004], ac: [AC-005], status: pending, depends_on: [TASK-013], desc: "계정 잠금 로직" }
  - { id: TASK-016, milestone: M2, reqs: [G-SFR-LO-005], ac: [AC-006], status: pending, depends_on: [TASK-014], desc: "로그아웃 구현" }
  - { id: TASK-017, milestone: M2, reqs: [G-SFR-LO-009], ac: [AC-007], status: pending, depends_on: [TASK-014], desc: "토큰 갱신 구현" }
  # M3: Backend 회원관리
  - { id: TASK-020, milestone: M3, reqs: [G-SFR-MM-001], ac: [AC-008], status: pending, depends_on: [TASK-003], desc: "MemberMapper 구현" }
  - { id: TASK-021, milestone: M3, reqs: [G-SFR-MM-001, G-SFR-MM-002, G-SFR-MM-003, G-SFR-MM-004], ac: [AC-009], status: pending, depends_on: [TASK-020], desc: "MemberService 구현" }
  - { id: TASK-022, milestone: M3, reqs: [G-INR-002], ac: [AC-009], status: pending, depends_on: [TASK-021], desc: "MemberController 구현" }
  - { id: TASK-023, milestone: M3, reqs: [G-SFR-MM-005], ac: [AC-010], status: pending, depends_on: [TASK-021], desc: "회원 승인/반려 로직" }
  - { id: TASK-024, milestone: M3, reqs: [G-SFR-MM-006], ac: [AC-011], status: pending, depends_on: [TASK-021], desc: "비밀번호 초기화 구현" }
  - { id: TASK-025, milestone: M3, reqs: [G-SFR-MM-007], ac: [AC-012], status: pending, depends_on: [TASK-021], desc: "계정 잠금해제 구현" }
  # M4: Backend 권한관리
  - { id: TASK-030, milestone: M4, reqs: [G-SFR-AU-001], ac: [AC-013], status: pending, depends_on: [TASK-003], desc: "AuthorityMapper 구현" }
  - { id: TASK-031, milestone: M4, reqs: [G-SFR-AU-001, G-SFR-AU-002, G-SFR-AU-003], ac: [AC-014], status: pending, depends_on: [TASK-030], desc: "AuthorityService 구현" }
  - { id: TASK-032, milestone: M4, reqs: [G-INR-003], ac: [AC-014], status: pending, depends_on: [TASK-031], desc: "AuthorityController 구현" }
  - { id: TASK-033, milestone: M4, reqs: [G-SFR-AU-004], ac: [AC-015], status: pending, depends_on: [TASK-031], desc: "회원-권한 매핑 로직" }
  # M5: Frontend 인증
  - { id: TASK-040, milestone: M5, reqs: [], ac: [], status: pending, depends_on: [TASK-002], desc: "API Client 설정" }
  - { id: TASK-041, milestone: M5, reqs: [], ac: [], status: pending, depends_on: [TASK-040], desc: "authStore 구현" }
  - { id: TASK-042, milestone: M5, reqs: [], ac: [], status: pending, depends_on: [TASK-041], desc: "useAuth 훅 구현" }
  - { id: TASK-043, milestone: M5, reqs: [G-SFR-LO-001, G-INR-004], ac: [AC-016], status: pending, depends_on: [TASK-042], desc: "LoginPage 구현" }
  - { id: TASK-044, milestone: M5, reqs: [G-SFR-LO-006], ac: [AC-017], status: pending, depends_on: [TASK-042], desc: "FindIdPage 구현" }
  - { id: TASK-045, milestone: M5, reqs: [G-SFR-LO-007], ac: [AC-018], status: pending, depends_on: [TASK-042], desc: "FindPwPage 구현" }
  - { id: TASK-046, milestone: M5, reqs: [G-SFR-LO-008], ac: [AC-019], status: pending, depends_on: [TASK-042], desc: "비밀번호 변경 모달" }
  # M6: Frontend 회원관리
  - { id: TASK-050, milestone: M6, reqs: [], ac: [], status: pending, depends_on: [TASK-042], desc: "Admin 레이아웃 구현" }
  - { id: TASK-051, milestone: M6, reqs: [G-INR-005], ac: [AC-020], status: pending, depends_on: [TASK-050], desc: "MemberListPage 구현" }
  - { id: TASK-052, milestone: M6, reqs: [G-INR-005], ac: [AC-020], status: pending, depends_on: [TASK-050], desc: "MemberDetailPage 구현" }
  - { id: TASK-053, milestone: M6, reqs: [G-INR-005], ac: [AC-020], status: pending, depends_on: [TASK-050], desc: "MemberFormPage 구현" }
  - { id: TASK-054, milestone: M6, reqs: [], ac: [AC-021], status: pending, depends_on: [TASK-050], desc: "AuthorityListPage 구현" }
  # M7: 통합 테스트
  - { id: TASK-060, milestone: M7, reqs: [G-COR-CONST-001], ac: [AC-022], status: pending, depends_on: [TASK-032, TASK-054], desc: "Backend 통합 테스트" }
  - { id: TASK-061, milestone: M7, reqs: [], ac: [AC-023], status: pending, depends_on: [TASK-054], desc: "E2E 테스트 (Playwright)" }
  - { id: TASK-062, milestone: M7, reqs: [], ac: [], status: pending, depends_on: [TASK-060, TASK-061], desc: "부하 테스트 (JMeter)" }

# 의존성
dependencies:
  specs: []
  external:
    - "eGovFrame 5.0.0 Boot Starter"
    - "PostgreSQL 15+ or Tibero 7"
    - "Node.js 20+"

# 리스크
risks:
  - { id: RISK-001, impact: high, probability: medium, mitigation: "레거시 비밀번호 마이그레이션 계획 수립" }
  - { id: RISK-002, impact: medium, probability: low, mitigation: "Tibero 호환성 테스트 선행" }
---

## 1. Implementation Overview (구현 개요)

### 1.1 목표

교육기관 홈페이지 플랫폼의 인증/권한 시스템을 eGovFrame 5.0 + React 19 기반으로 구축한다.

### 1.2 핵심 가치

- **보안**: JWT 기반 Stateless 인증, RBAC 권한 체계
- **확장성**: 멀티테넌트 지원 가능한 설계
- **호환성**: 레거시 데이터 마이그레이션 지원

---

## 2. Dependency Tree (의존성 트리)

### 2.1 마일스톤 의존성

```mermaid
graph LR
    M1[M1: 프로젝트 초기화]
    M2[M2: Backend 인증]
    M3[M3: Backend 회원관리]
    M4[M4: Backend 권한관리]
    M5[M5: Frontend 인증]
    M6[M6: Frontend 회원관리]
    M7[M7: 통합 테스트]

    M1 --> M2
    M2 --> M3
    M2 --> M4
    M2 --> M5
    M3 --> M6
    M5 --> M6
    M4 --> M7
    M6 --> M7

    classDef primary fill:#4ade80,stroke:#166534
    classDef secondary fill:#fbbf24,stroke:#b45309
    class M1,M2,M3,M4,M5,M6 primary
    class M7 secondary
```

### 2.2 태스크 의존성 (핵심)

```mermaid
graph TD
    subgraph M1["M1: 프로젝트 초기화"]
        T001[TASK-001<br/>Backend 프로젝트]
        T002[TASK-002<br/>Frontend 프로젝트]
        T003[TASK-003<br/>DB 스키마]
    end

    subgraph M2["M2: Backend 인증"]
        T010[TASK-010<br/>비밀번호 암호화]
        T011[TASK-011<br/>JWT Provider]
        T012[TASK-012<br/>Security Config]
        T013[TASK-013<br/>AuthService]
        T014[TASK-014<br/>AuthController]
    end

    subgraph M5["M5: Frontend 인증"]
        T041[TASK-041<br/>authStore]
        T042[TASK-042<br/>useAuth]
        T043[TASK-043<br/>LoginPage]
    end

    T001 --> T002
    T001 --> T003
    T003 --> T010
    T003 --> T011
    T011 --> T012
    T012 --> T013
    T013 --> T014

    T002 --> T041
    T041 --> T042
    T042 --> T043

    classDef m1 fill:#e2e8f0
    classDef m2 fill:#4ade80
    classDef m5 fill:#60a5fa
    class T001,T002,T003 m1
    class T010,T011,T012,T013,T014 m2
    class T041,T042,T043 m5
```

---

## 3. Milestones (마일스톤)

### Milestone 1: 프로젝트 초기화 (필수)

**목표**: Backend/Frontend 프로젝트 생성 및 DB 스키마 구축

**구현 항목**:
- [ ] eGovFrame 5.0 + Spring Boot 3.x 프로젝트 생성
- [ ] React 19 + Vite 프로젝트 생성
- [ ] PostgreSQL/Tibero DB 스키마 생성
- [ ] 초기 데이터 (권한) 삽입

**완료 기준**:
- Backend: `mvn clean install` 성공
- Frontend: `npm run build` 성공
- DB: 모든 테이블 생성 확인

**품질 게이트**:
- 빌드 오류 0개

---

### Milestone 2: Backend 인증 (필수)

**목표**: JWT 기반 인증 시스템 구현

**구현 항목**:
- [ ] SHA256Util, SecureRandomUtil 구현
- [ ] JwtTokenProvider 구현
- [ ] SecurityConfig (Spring Security 6.x)
- [ ] AuthService (로그인/로그아웃/토큰갱신)
- [ ] AuthController (REST API)
- [ ] 계정 잠금 로직

**완료 기준**:
- 로그인 API 정상 동작
- JWT 발급 및 검증 정상
- 잠금 로직 동작

**품질 게이트**:
- 단위 테스트 커버리지 80% 이상
- AuthService, JwtTokenProvider 테스트 필수

**의존성**: Milestone 1 완료 필수

---

### Milestone 3: Backend 회원관리 (필수)

**목표**: 회원 CRUD 및 상태 관리 기능 구현

**구현 항목**:
- [ ] MemberMapper (MyBatis)
- [ ] MemberService (CRUD, 승인, 상태변경)
- [ ] MemberController (REST API)
- [ ] 비밀번호 초기화 기능
- [ ] 계정 잠금 해제 기능

**완료 기준**:
- 회원 CRUD API 정상 동작
- 승인/반려 로직 정상
- 비밀번호 초기화 후 이메일 발송 (또는 응답)

**품질 게이트**:
- 단위 테스트 커버리지 80% 이상

**의존성**: Milestone 2 완료 필수

---

### Milestone 4: Backend 권한관리 (필수)

**목표**: 권한 CRUD 및 회원-권한 매핑 기능 구현

**구현 항목**:
- [ ] AuthorityMapper (MyBatis)
- [ ] AuthorityService (CRUD, 매핑)
- [ ] AuthorityController (REST API)
- [ ] 회원-권한 매핑 로직

**완료 기준**:
- 권한 CRUD API 정상 동작
- 회원 권한 부여/회수 정상

**품질 게이트**:
- 단위 테스트 커버리지 80% 이상

**의존성**: Milestone 2 완료 필수

---

### Milestone 5: Frontend 인증 (필수)

**목표**: React 기반 로그인 UI 구현

**구현 항목**:
- [ ] API Client (Fetch + interceptor)
- [ ] authStore (Zustand)
- [ ] useAuth 훅
- [ ] LoginPage (로그인 폼)
- [ ] FindIdPage (아이디 찾기)
- [ ] FindPwPage (비밀번호 찾기)
- [ ] 비밀번호 변경 모달

**완료 기준**:
- 로그인 → 토큰 저장 → 인증 필요 페이지 접근 가능
- 토큰 만료 시 자동 갱신

**품질 게이트**:
- 린트 경고 0개
- TypeScript strict 모드 통과

**의존성**: Milestone 2 완료 필수

---

### Milestone 6: Frontend 회원관리 (필수)

**목표**: React 기반 관리자 UI 구현

**구현 항목**:
- [ ] Admin 레이아웃 (사이드바, 헤더)
- [ ] MemberListPage (목록, 검색, 필터)
- [ ] MemberDetailPage (상세, 권한)
- [ ] MemberFormPage (등록, 수정)
- [ ] AuthorityListPage (권한 관리)

**완료 기준**:
- 회원 CRUD UI 정상 동작
- 권한 부여/회수 UI 정상

**품질 게이트**:
- 린트 경고 0개
- 접근성 검사 통과 (기본)

**의존성**: Milestone 3, 5 완료 필수

---

### Milestone 7: 통합 테스트 (선택)

**목표**: 전체 시스템 통합 검증

**구현 항목**:
- [ ] Backend 통합 테스트 (Spring Test)
- [ ] E2E 테스트 (Playwright)
- [ ] 부하 테스트 (JMeter)

**완료 기준**:
- 통합 테스트 100% 통과
- E2E 주요 시나리오 통과
- 응답 시간 < 300ms (p95)

**품질 게이트**:
- 통합 테스트 통과율 100%

**의존성**: Milestone 4, 6 완료 필수

---

## 4. Implementation Order (구현 순서)

```
Week 1: 기반 구축 (M1, M2 일부)
├── Day 1-2: 프로젝트 초기화 (TASK-001~003)
│   ├── eGovFrame 5.0 프로젝트 생성
│   ├── React 19 프로젝트 생성
│   └── DB 스키마 생성 및 초기 데이터
├── Day 3-4: 보안 기반 (TASK-010~012)
│   ├── SHA256Util, SecureRandomUtil
│   ├── JwtTokenProvider
│   └── SecurityConfig
└── Day 5: 인증 서비스 (TASK-013~014)
    ├── AuthService
    └── AuthController

Week 2: 핵심 기능 (M2 완료, M3, M4)
├── Day 1: 인증 완성 (TASK-015~017)
│   ├── 계정 잠금 로직
│   ├── 로그아웃 구현
│   └── 토큰 갱신 구현
├── Day 2-3: 회원관리 (TASK-020~025)
│   ├── MemberMapper
│   ├── MemberService
│   ├── MemberController
│   └── 승인/비밀번호/잠금 로직
└── Day 4-5: 권한관리 (TASK-030~033)
    ├── AuthorityMapper
    ├── AuthorityService
    ├── AuthorityController
    └── 회원-권한 매핑

Week 3: Frontend (M5, M6)
├── Day 1-2: 인증 UI (TASK-040~046)
│   ├── API Client, authStore
│   ├── useAuth 훅
│   ├── LoginPage
│   └── Find ID/PW Pages
└── Day 3-5: 관리자 UI (TASK-050~054)
    ├── Admin 레이아웃
    ├── MemberListPage
    ├── MemberDetailPage
    ├── MemberFormPage
    └── AuthorityListPage

Week 4: 통합 및 안정화 (M7)
├── Day 1-2: 통합 테스트 (TASK-060)
├── Day 3-4: E2E 테스트 (TASK-061)
└── Day 5: 부하 테스트 및 최적화 (TASK-062)
```

---

## 5. Task List (작업 목록)

### Phase 1: 프로젝트 초기화 (M1)

- [ ] **TASK-001**: Backend 프로젝트 생성
  - eGovFrame 5.0.0 Boot Starter 사용
  - Spring Boot 3.x, Java 17+
  - 관련: 없음
  - 예상: 2시간

- [ ] **TASK-002**: Frontend 프로젝트 생성
  - React 19 + Vite + TypeScript
  - Tailwind CSS, React Router, Zustand
  - 선행: TASK-001
  - 예상: 2시간

- [ ] **TASK-003**: DB 스키마 생성
  - COMTN_MBER, COMTN_AUTHOR, COMTN_MBER_AUTHOR 테이블
  - COMTN_REFRESH_TOKEN, COMTN_LOGIN_HIST 테이블
  - 인덱스 생성
  - 초기 권한 데이터 삽입
  - 관련: G-DAR-001, G-DAR-002, G-DAR-003, G-DAR-004
  - 선행: TASK-001
  - 예상: 2시간

### Phase 2: Backend 인증 (M2)

- [ ] **TASK-010**: 비밀번호 암호화 유틸
  - SHA256Util.encrypt(salt + password)
  - SecureRandomUtil.generateSalt(length)
  - 단위 테스트 작성
  - 관련: G-SER-001
  - AC: AC-001
  - 선행: TASK-003
  - 예상: 2시간

- [ ] **TASK-011**: JWT Provider 구현
  - createAccessToken(memberId, authorities)
  - createRefreshToken(memberId)
  - validateToken(token), getClaims(token)
  - 단위 테스트 작성
  - 관련: G-SER-002
  - AC: AC-002
  - 선행: TASK-003
  - 예상: 4시간

- [ ] **TASK-012**: Security Config 구현
  - JwtAuthenticationFilter 구현
  - SecurityFilterChain 설정
  - CORS 설정
  - 관련: G-SER-003
  - AC: AC-003
  - 선행: TASK-011
  - 예상: 4시간

- [ ] **TASK-013**: AuthService 구현
  - authenticate(loginId, password): TokenVO
  - logout(accessToken): void
  - refreshToken(refreshToken): TokenVO
  - 단위 테스트 작성
  - 관련: G-SFR-LO-002, G-SFR-LO-003
  - AC: AC-004
  - 선행: TASK-012
  - 예상: 6시간

- [ ] **TASK-014**: AuthController 구현
  - POST /api/v1/auth/login.do
  - POST /api/v1/auth/logout.do
  - POST /api/v1/auth/refresh.do
  - POST /api/v1/auth/password.do
  - 관련: G-INR-001
  - AC: AC-004
  - 선행: TASK-013
  - 예상: 4시간

- [ ] **TASK-015**: 계정 잠금 로직
  - 로그인 실패 횟수 카운트
  - 5회 실패 시 계정 잠금
  - 로그인 실패 이력 기록
  - 관련: G-SFR-LO-004
  - AC: AC-005
  - 선행: TASK-013
  - 예상: 3시간

- [ ] **TASK-016**: 로그아웃 구현
  - Access Token 블랙리스트 (Redis 또는 DB)
  - Refresh Token DB 삭제
  - 관련: G-SFR-LO-005
  - AC: AC-006
  - 선행: TASK-014
  - 예상: 2시간

- [ ] **TASK-017**: 토큰 갱신 구현
  - Refresh Token 검증
  - 새 Access Token 발급
  - 관련: G-SFR-LO-009
  - AC: AC-007
  - 선행: TASK-014
  - 예상: 2시간

### Phase 3: Backend 회원관리 (M3)

- [ ] **TASK-020**: MemberMapper 구현
  - selectMemberList, selectMemberById
  - insertMember, updateMember
  - MyBatis XML 매퍼
  - 관련: G-SFR-MM-001
  - AC: AC-008
  - 선행: TASK-003
  - 예상: 4시간

- [ ] **TASK-021**: MemberService 구현
  - 회원 CRUD 로직
  - 검색/필터/페이징
  - 단위 테스트 작성
  - 관련: G-SFR-MM-001~004
  - AC: AC-009
  - 선행: TASK-020
  - 예상: 6시간

- [ ] **TASK-022**: MemberController 구현
  - 회원 CRUD API 엔드포인트
  - 입력 검증 (Validation)
  - 관련: G-INR-002
  - AC: AC-009
  - 선행: TASK-021
  - 예상: 4시간

- [ ] **TASK-023**: 회원 승인/반려 로직
  - approveMember, rejectMember
  - 상태 변경 및 이력 기록
  - 이메일 알림 (선택)
  - 관련: G-SFR-MM-005
  - AC: AC-010
  - 선행: TASK-021
  - 예상: 3시간

- [ ] **TASK-024**: 비밀번호 초기화 구현
  - 임시 비밀번호 생성 (8자 랜덤)
  - 변경 강제 플래그 설정
  - 관련: G-SFR-MM-006
  - AC: AC-011
  - 선행: TASK-021
  - 예상: 2시간

- [ ] **TASK-025**: 계정 잠금해제 구현
  - LOGIN_FAIL_CNT 초기화
  - MBER_STTUS → 'A'
  - 관련: G-SFR-MM-007
  - AC: AC-012
  - 선행: TASK-021
  - 예상: 1시간

### Phase 4: Backend 권한관리 (M4)

- [ ] **TASK-030**: AuthorityMapper 구현
  - 권한 CRUD 매퍼
  - 회원-권한 매핑 매퍼
  - 관련: G-SFR-AU-001
  - AC: AC-013
  - 선행: TASK-003
  - 예상: 3시간

- [ ] **TASK-031**: AuthorityService 구현
  - 권한 CRUD 로직
  - 삭제 시 매핑 여부 검증
  - 관련: G-SFR-AU-001~003
  - AC: AC-014
  - 선행: TASK-030
  - 예상: 4시간

- [ ] **TASK-032**: AuthorityController 구현
  - 권한 CRUD API 엔드포인트
  - 관련: G-INR-003
  - AC: AC-014
  - 선행: TASK-031
  - 예상: 3시간

- [ ] **TASK-033**: 회원-권한 매핑 로직
  - grantAuthority, revokeAuthority
  - 자기 자신 권한 수정 방지
  - 관련: G-SFR-AU-004
  - AC: AC-015
  - 선행: TASK-031
  - 예상: 2시간

### Phase 5: Frontend 인증 (M5)

- [ ] **TASK-040**: API Client 설정
  - Fetch wrapper 구현
  - 토큰 인터셉터 (자동 갱신)
  - 에러 핸들링
  - 선행: TASK-002
  - 예상: 3시간

- [ ] **TASK-041**: authStore 구현
  - Zustand store
  - accessToken, user, isAuthenticated
  - persist (localStorage)
  - 선행: TASK-040
  - 예상: 2시간

- [ ] **TASK-042**: useAuth 훅 구현
  - login, logout, refreshToken
  - hasRole, hasPermission
  - 선행: TASK-041
  - 예상: 2시간

- [ ] **TASK-043**: LoginPage 구현
  - 로그인 폼 UI
  - 아이디 저장 옵션
  - 에러 메시지 표시
  - 관련: G-SFR-LO-001, G-INR-004
  - AC: AC-016
  - 선행: TASK-042
  - 예상: 4시간

- [ ] **TASK-044**: FindIdPage 구현
  - 이름 + 이메일로 아이디 찾기
  - 마스킹된 아이디 표시
  - 관련: G-SFR-LO-006
  - AC: AC-017
  - 선행: TASK-042
  - 예상: 3시간

- [ ] **TASK-045**: FindPwPage 구현
  - 비밀번호 재설정 링크 요청
  - 재설정 페이지
  - 관련: G-SFR-LO-007
  - AC: AC-018
  - 선행: TASK-042
  - 예상: 3시간

- [ ] **TASK-046**: 비밀번호 변경 모달
  - 현재 비밀번호 확인
  - 새 비밀번호 입력 + 확인
  - 비밀번호 정책 검증
  - 관련: G-SFR-LO-008
  - AC: AC-019
  - 선행: TASK-042
  - 예상: 2시간

### Phase 6: Frontend 회원관리 (M6)

- [ ] **TASK-050**: Admin 레이아웃 구현
  - 사이드바 네비게이션
  - 헤더 (사용자 정보, 로그아웃)
  - 반응형 디자인
  - 선행: TASK-042
  - 예상: 4시간

- [ ] **TASK-051**: MemberListPage 구현
  - 테이블 (페이징, 정렬)
  - 검색/필터 폼
  - 승인/반려/잠금해제 버튼
  - 관련: G-INR-005
  - AC: AC-020
  - 선행: TASK-050
  - 예상: 6시간

- [ ] **TASK-052**: MemberDetailPage 구현
  - 회원 상세 정보
  - 권한 목록 및 관리
  - 로그인 이력
  - 관련: G-INR-005
  - AC: AC-020
  - 선행: TASK-050
  - 예상: 4시간

- [ ] **TASK-053**: MemberFormPage 구현
  - 등록/수정 폼
  - 입력 검증
  - 중복 확인 (아이디, 이메일)
  - 관련: G-INR-005
  - AC: AC-020
  - 선행: TASK-050
  - 예상: 4시간

- [ ] **TASK-054**: AuthorityListPage 구현
  - 권한 목록 테이블
  - 권한 등록/수정/삭제
  - 권한별 회원 목록
  - AC: AC-021
  - 선행: TASK-050
  - 예상: 4시간

### Phase 7: 통합 테스트 (M7)

- [ ] **TASK-060**: Backend 통합 테스트
  - 로그인 → API 호출 → 로그아웃 시나리오
  - 권한별 접근 제어 테스트
  - 관련: G-COR-CONST-001
  - AC: AC-022
  - 선행: TASK-032, TASK-054
  - 예상: 8시간

- [ ] **TASK-061**: E2E 테스트 (Playwright)
  - 로그인 시나리오
  - 회원 CRUD 시나리오
  - 권한 관리 시나리오
  - AC: AC-023
  - 선행: TASK-054
  - 예상: 8시간

- [ ] **TASK-062**: 부하 테스트 (JMeter)
  - 동시 로그인 1,000명
  - API 응답 시간 측정
  - 병목 지점 분석
  - 선행: TASK-060, TASK-061
  - 예상: 4시간

---

## 6. Risk Management (리스크 관리)

### 6.1 기술적 리스크

| ID | 리스크 | 확률 | 영향 | 완화 전략 |
|----|--------|------|------|-----------|
| RISK-001 | 레거시 비밀번호 호환성 | Medium | High | Salt+SHA256 유지, bcrypt 병행 지원 |
| RISK-002 | Tibero 호환성 이슈 | Low | Medium | PostgreSQL 우선 개발, Tibero 테스트 병행 |
| RISK-003 | JWT 토큰 탈취 | Low | High | 짧은 만료 시간, Refresh Token 회전 |
| RISK-004 | 성능 병목 | Medium | Medium | 인덱스 최적화, Redis 캐시 도입 |

### 6.2 일정 리스크

| 마일스톤 | 버퍼 | 대응 방안 |
|----------|------|-----------|
| M2 (Backend 인증) | 1일 | 최우선 순위로 진행 |
| M6 (Frontend 회원관리) | 2일 | 필수 기능만 우선 구현 |
| M7 (통합 테스트) | 유동적 | Core 기능 테스트만 필수 |

---

## 7. Traceability (추적성)

| Milestone | Tasks | Requirements | AC |
|-----------|-------|--------------|-----|
| M1 | TASK-001~003 | G-DAR-001~004 | - |
| M2 | TASK-010~017 | G-SFR-LO-*, G-SER-001~004, G-INR-001 | AC-001~007 |
| M3 | TASK-020~025 | G-SFR-MM-*, G-INR-002 | AC-008~012 |
| M4 | TASK-030~033 | G-SFR-AU-*, G-INR-003 | AC-013~015 |
| M5 | TASK-040~046 | G-SFR-LO-001,006~008, G-INR-004 | AC-016~019 |
| M6 | TASK-050~054 | G-INR-005 | AC-020~021 |
| M7 | TASK-060~062 | G-COR-CONST-001 | AC-022~023 |

---

## 8. TDD Workflow (테스트 주도 개발)

### 8.1 TDD 사이클

```
┌─────────────────────────────────────────────────────────┐
│                    1. RED                              │
│  실패하는 테스트 작성 (G-SFR-XXX → test_...)            │
└─────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                   2. GREEN                             │
│  테스트 통과하는 최소한의 코드 구현                     │
└─────────────────────────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────┐
│                   3. REFACTOR                          │
│  코드 리팩터링 (테스트 통과 유지)                       │
└─────────────────────────────────────────────────────────┘
```

### 8.2 테스트 작성 가이드

#### 단위 테스트 작성 순서

1. **요구사항 확인**: `requirements.md`에서 G-SFR-XXX 확인
2. **인수 조건 확인**: `acceptance.md`에서 AC-XXX 확인
3. **테스트 작성**: 실패하는 테스트 작성 (RED)
4. **코드 구현**: 테스트 통과하는 최소한 구현 (GREEN)
5. **리팩터링**: 코드 개선 (REFACTOR)

#### 테스트 파일 구조

```rust
// tests/edu-homepage-platform/phase-1-auth/service_test.rs
#[cfg(test)]
mod tests {
    use super::*;

    // G-SFR-LO-002: WHEN ID/PW 로그인 THE SYSTEM SHALL 인증 처리 (MUST)
    #[test]
    fn test_g_sfr_lo_002_when_idpw_login_system_shall_authenticate() {
        // Given: 등록된 회원 "testuser" 비밀번호 "Password123!"
        // When: ID/PW로 로그인하면
        // Then: JWT 토큰이 발급되어야 한다
    }

    // G-SFR-LO-004: WHEN 실패 5회 THE SYSTEM SHALL 계정 잠금 (MUST)
    #[test]
    fn test_g_sfr_lo_004_when_fail_5_system_shall_lock_account() {
        // Given: 정상 회원 (실패 횟수 0)
        // When: 5회 실패시키면
        // Then: MBER_STTUS가 'L'(잠금)이 되어야 한다
    }

    // G-SER-002: JWT 보안 THE SYSTEM MUST 토큰 보안 (MUST)
    #[test]
    fn test_g_ser_002_jwt_token_security() {
        // Given: JWT Provider 설정
        // When: 토큰 생성/검증하면
        // Then: 15분 만료, HttpOnly Cookie
    }
}
```

### 8.3 TDD 체크리스트

**RED Phase (테스트 작성)**
- [ ] 요구사항 ID (G-SFR-XXX)를 테스트 파일명에 포함
- [ ] 인수 조건 (AC-XXX)를 테스트 설명에 명시
- [ ] GIVEN-WHEN-THEN 구조 사용
- [ ] 실패하는 것을 확인 (테스트 실행 → 실패)

**GREEN Phase (최소 구현)**
- [ ] 테스트를 통과하는 최소한 코드만 작성
- [ ] 과도한 구현 피하기
- [ ] 모든 테스트가 통과하는 것을 확인

**REFACTOR Phase (리팩터링)**
- [ ] 코드 중복 제거
- [ ] 의미 있는 이름 사용
- [ ] 함수/메서드 분리
- [ ] 테스트가 여전히 통과하는 것을 확인

### 8.4 테스트 커버리지 목표

| 항목 | 목표 | 측정 방법 |
|------|------|-----------|
| 라인 커버리지 | 80%+ | `mvn jacoco:report` |
| 분기 커버리지 | 70%+ | `mvn jacoco --condition-coverage` |
| 크리티컬 섹션 | 100% | Code Review |

### 8.5 테스트 예시

```java
// AuthServiceTest.java
@Test
@DisplayName("G-SFR-LO-002: WHEN ID/PW 로그인 THE SYSTEM SHALL JWT 토큰 발급 (MUST)")
void testG_Sfr_Lo_002_WhenIdPwLogin_SystemShallIssueToken() {
    // Given: 정상 회원 "testuser" 비밀번호 "Password123!"
    MemberVO member = new MemberVO();
    member.setMberId("testuser");
    member.setPassword("$2a$10$..."); // 이미 암호화된 비밀번호

    when(memberMapper.selectMemberById("testuser")).thenReturn(member);
    when(passwordEncoder.matches(anyString(), anyString())).thenReturn(true);

    // When: 로그인 요청
    LoginRequest request = new LoginRequest();
    request.setMberId("testuser");
    request.setPassword("Password123!");
    TokenVO result = authService.authenticate(request);

    // Then: JWT 토큰 발급
    assertNotNull(result.getAccessToken());
    assertNotNull(result.getRefreshToken());
    assertEquals("Bearer", result.getTokenType());
    assertEquals(900, result.getExpiresIn());
}
```

---

## 9. 변경 이력

| 버전 | 날짜 | 변경 내용 | 작성자 |
|------|------|----------|--------|
| 1.0.0 | 2026-01-27 | 초안 작성 | GIDO |
