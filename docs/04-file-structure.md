# 4. 파일 구조 & EARS 표기법

## 4.1 전체 구조

```
프로젝트/
│
├── .specs/                          # 스펙 파일 (Kiro 스타일)
│   └── {feature}/
│       ├── requirements.md          # EARS 형식 요구사항
│       ├── design.md                # 아키텍처, 다이어그램
│       └── tasks.md                 # 체크리스트 + Requirements 연결
│
├── .klic/ (또는 .gido/)             # 테마별 설정
│   ├── preferences.toml             # 사용자 설정
│   ├── constitution.toml            # 헌법 (절대 규칙)
│   ├── guidelines/                  # 코드 가이드라인
│   └── reverse/                     # 역공학 데이터
│       ├── meta.json                # 스캔 메타데이터
│       ├── drafts/                  # 스펙 초안
│       │   └── {domain}/
│       │       └── {spec}.json
│       └── domains/                 # 도메인 정의
│           └── {domain}.toml
│
├── .hooks/                          # Agent Hooks (Kiro 스타일)
│   ├── on_save.yaml                 # 파일 저장 시
│   ├── on_task_complete.yaml        # 태스크 완료 시
│   └── on_commit.yaml               # 커밋 시
│
├── .trust/                          # TRUST 5 검증
│   ├── config.toml                  # 임계값 설정
│   └── reports/                     # 검증 리포트
│       └── {date}-report.json
│
└── .claude/                         # Claude Code 설정
    ├── settings.json
    ├── agents/                      # 에이전트 정의
    └── commands/                    # 커맨드 정의
```

## 4.2 requirements.md 형식

```markdown
# {Feature Name} - Requirements

## 개요
{기능에 대한 간단한 설명}

---

## 1. {User Story 1}

**As a** {역할}, **I want** {기능}, **so that** {이점}.

### Acceptance Criteria:

1.1 WHEN {조건/이벤트}
    THE SYSTEM SHALL {예상 동작}

1.2 WHEN {조건/이벤트}
    THE SYSTEM SHALL {예상 동작}

1.3 WHEN {조건/이벤트}
    THE SYSTEM SHALL {예상 동작}

---

## 2. {User Story 2}

**As a** {역할}, **I want** {기능}, **so that** {이점}.

### Acceptance Criteria:

2.1 WHEN {조건/이벤트}
    THE SYSTEM SHALL {예상 동작}

2.2 WHEN {조건/이벤트}
    THE SYSTEM SHALL {예상 동작}

---

## 비기능 요구사항

### 성능
- WHEN 동시 사용자가 1000명일 때 THE SYSTEM SHALL 응답 시간 2초 이내

### 보안
- WHEN 인증되지 않은 사용자가 접근할 때 THE SYSTEM SHALL 401 에러 반환
```

## 4.3 design.md 형식

```markdown
# {Feature Name} - Design

## 개요
{기술적 접근 방식 요약}

---

## 아키텍처

### 컴포넌트 다이어그램
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│   Client    │────▶│   API       │────▶│  Database   │
│  (React)    │     │  (FastAPI)  │     │ (PostgreSQL)│
└─────────────┘     └─────────────┘     └─────────────┘

### 시퀀스 다이어그램
Client          API             Database
  │              │                 │
  │─── POST ────▶│                 │
  │              │─── INSERT ─────▶│
  │              │◀── OK ──────────│
  │◀── 201 ─────│                 │

---

## 데이터 모델

### User
interface User {
  id: string;
  email: string;
  password_hash: string;
  created_at: Date;
  updated_at: Date;
}

---

## API 엔드포인트

| Method | Path | Description | Request | Response |
|--------|------|-------------|---------|----------|
| POST | /api/auth/login | 로그인 | `{email, password}` | `{token}` |
| POST | /api/auth/register | 회원가입 | `{email, password}` | `{user}` |

---

## 보안 고려사항

- 비밀번호: bcrypt 해싱
- 인증: JWT 토큰
- HTTPS 필수
```

## 4.4 tasks.md 형식

```markdown
# {Feature Name} - Implementation Plan

## 개요
총 {N}개 태스크, 예상 소요: {Phase 수}개 Phase

---

## Phase 1: 기반 구조

- [ ] 1.1 데이터베이스 스키마 생성
  - User 테이블 마이그레이션
  - 인덱스 추가
  - _Requirements: 1.1, 1.2_

- [ ] 1.2 API 기본 구조 설정
  - FastAPI 프로젝트 초기화
  - 라우터 구조 설정
  - _Requirements: 1.1_

---

## Phase 2: 핵심 기능

- [ ] 2.1 로그인 API 구현
  - POST /api/auth/login 엔드포인트
  - JWT 토큰 생성
  - 테스트 작성
  - _Requirements: 1.1, 1.2, 1.3_

- [ ] 2.2 회원가입 API 구현
  - POST /api/auth/register 엔드포인트
  - 이메일 중복 검사
  - 비밀번호 해싱
  - _Requirements: 2.1, 2.2_

---

## 완료 기준

- [ ] 모든 테스트 통과
- [ ] TRUST 5 검증 통과
- [ ] 코드 리뷰 완료
```

---

## 5. EARS 표기법

### 5.1 기본 문법

```
WHEN [조건/이벤트]
THE SYSTEM SHALL [예상 동작]
```

### 5.2 확장 문법

| 패턴 | 형식 | 예시 |
|------|------|------|
| 이벤트 기반 | WHEN {event} THE SYSTEM SHALL {action} | WHEN 사용자가 로그인 버튼을 클릭하면 THE SYSTEM SHALL 인증을 수행해야 한다 |
| 조건부 | IF {condition} WHEN {event} THE SYSTEM SHALL {action} | IF 비밀번호가 틀리면 WHEN 로그인 시도 시 THE SYSTEM SHALL 에러를 표시해야 한다 |
| 상태 기반 | WHILE {state} THE SYSTEM SHALL {action} | WHILE 사용자가 로그인 상태일 때 THE SYSTEM SHALL 세션을 유지해야 한다 |
| 선택적 | WHERE {feature} THE SYSTEM SHALL {action} | WHERE 2FA가 활성화된 경우 THE SYSTEM SHALL 추가 인증을 요구해야 한다 |

### 5.3 예시

```markdown
## 1. 사용자 인증

**As a** 사용자, **I want** 이메일로 로그인하고 싶다, **so that** 내 계정에 접근할 수 있다.

### Acceptance Criteria:

1.1 WHEN 사용자가 유효한 이메일과 비밀번호를 입력하면
    THE SYSTEM SHALL 인증하고 대시보드로 리다이렉트해야 한다

1.2 WHEN 사용자가 잘못된 비밀번호를 입력하면
    THE SYSTEM SHALL "비밀번호가 올바르지 않습니다" 에러를 표시해야 한다

1.3 WHEN 사용자가 5회 연속 로그인에 실패하면
    THE SYSTEM SHALL 계정을 30분간 잠금해야 한다

1.4 IF 2FA가 활성화되어 있으면 WHEN 사용자가 로그인하면
    THE SYSTEM SHALL 인증 코드 입력을 요구해야 한다
```

---

[← 워크플로우](./03-workflow.md) | [목차](../SKILL-DESIGN.md) | [Hooks & TRUST →](./05-hooks-trust.md)
