---
id: context-engineering-steering
title: "context-engineering Steering Document"
version: "1.0.0"
type: steering
status: draft
created: 2026-02-15
updated: 2026-02-15
spec_id: context-engineering
depends: []
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  axes: [product, tech, structure]
  fill_before: requirements
tags: [steering, product, tech, structure, context-engineering]
---

---
id: "context-engineering-steering"
title: "Context Engineering 조종(Steering) 문서"
version: "1.0.0"
type: steering
status: draft
created: "2026-02-15"
updated: "2026-02-15"
spec_id: "context-engineering"
platforms:
  claude: { enabled: true, model: sonnet }
  gemini: { enabled: true, model: auto }
  codex: { enabled: true, model: codex }
instructions:
  language: ko
  phase: planning

context_files:
  required:
    - path: "./CLAUDE.md"
      when: "always"
      purpose: "프로젝트 구조, 빌드 명령어, 코딩 규칙"
    - path: "./AGENTS.md"
      when: "if_exists"
      purpose: "에이전트별 역할과 협업 규칙"
  recommended:
    - path: "./.gido/config/constitution.toml"
      when: "before_planning"
      purpose: "헌법 규칙 확인"

ai_instructions: |
  1. 방향 설정: 제품/기술/구조 3축을 명확히 정의
  2. 합의 도출: 팀이 동의할 수 있는 단일 기준 수립
  3. 범위 제한: MVP/Core/Product/RFP 티어로 우선순위 지정
  4. 의사결정: 모호한 상황에서 참조할 가이드라인 제공

tags: [steering, planning, "context-engineering"]
---

# Context Engineering 조종(Steering) 문서

> 스펙: context-engineering
> 버전: 1.0.0
> 작성일: 2026-02-15
> 상태: 초안(Draft)

이 문서는 **스펙 작성 전** 프로젝트 방향을 확정하는 조종(Steering) 문서입니다.
제품(Product/업무) · 기술(Tech/표준) · 구조(Structure/레포 운영) 3축을 정의합니다.

---

## A. 제품(Product) 축

> 무엇을 왜 만드는가 — 팀이 합의한 단 하나의 기준

### A-1. 제품 목적 (문제 → 결과)

| 항목 | 내용 |
|------|------|
| **문제(Problem)** | [해결하려는 문제 한 문장] |
| **결과(Outcome)** | [기대하는 결과 한 문장] |
| **한 줄 목적** | "우리는 [누구]가 [문제]를 해결하도록 [어떻게] 돕는다" |

### A-2. 타깃 사용자 / 이해관계자

| 우선순위 | 역할 | 설명 | 핵심 니즈 |
|----------|------|------|----------|
| P0 (주 사용자) | | | |
| P1 (보조 사용자) | | | |
| P2 (이해관계자) | | | |

> **우선순위 기준**: P0은 이 제품이 없으면 목표 달성 불가능한 사용자

### A-3. 핵심 사용자 여정 (User Journey)

> 최대 3개. "입력 → 처리 → 결과" 흐름으로 요약

**여정 1: [이름]**

```
[입력/트리거]
    ↓
[핵심 처리 단계 1]
    ↓
[핵심 처리 단계 2]
    ↓
[결과/아웃풋]
```

**여정 2: [이름]** _(선택)_

```
[입력/트리거]
    ↓
[핵심 처리 단계]
    ↓
[결과/아웃풋]
```

**여정 3: [이름]** _(선택)_

```
[입력/트리거]
    ↓
[핵심 처리 단계]
    ↓
[결과/아웃풋]
```

### A-4. 범위 정의 (포함 / 제외)

**포함 범위(In-Scope)** (이번 스펙에서 다루는 것):

- [ ] [기능 1]
- [ ] [기능 2]
- [ ] [기능 3]

**제외 범위(Out-of-Scope)** (이번 스펙에서 다루지 않는 것, 최소 5개):

| # | 항목 | 제외 이유 | 추후 검토 |
|---|------|----------|----------|
| 1 | [항목] | [이유] | ☐ |
| 2 | [항목] | [이유] | ☐ |
| 3 | [항목] | [이유] | ☐ |
| 4 | [항목] | [이유] | ☐ |
| 5 | [항목] | [이유] | ☐ |

### A-5. 성공 지표 (KPI)

> 측정 방법과 주기를 반드시 포함. 최대 3개.

| # | KPI | 목표값 | 측정 방법 | 측정 주기 | 담당 |
|---|-----|--------|----------|----------|------|
| 1 | [지표명] | [수치] | [방법] | [주기] | |
| 2 | [지표명] | [수치] | [방법] | [주기] | |
| 3 | [지표명] | [수치] | [방법] | [주기] | |

### A-6. 비즈니스 규칙 초안

> 권한, 요금, 정책, 승인 흐름 등 도메인 규칙

🟢 **[BIZ-001]** MVP
When [조건], 시스템은 **SHALL** [처리]해야 한다.
- **근거**: [비즈니스 근거]

🟢 **[BIZ-002]** MVP
When [조건], 시스템은 **SHALL NOT** [금지 행위]해야 한다.
- **근거**: [비즈니스 근거]

🔵 **[BIZ-003]** Core
When [조건], 시스템은 **SHALL** [처리]해야 한다.
- **근거**: [비즈니스 근거]

> 추가 규칙은 requirements.md의 `G-BIZ` 카테고리로 이동

### A-7. 리스크 / 가정 / 의존성

**리스크(Risk)**

| 리스크 | 발생 가능성 | 영향도 | 대응 방안 | 담당 |
|--------|-----------|--------|----------|------|
| [리스크 설명] | 상/중/하 | 상/중/하 | [대응] | |

**가정(Assumption)**

| # | 가정 사항 | 미충족 시 영향 | 검증 방법 |
|---|----------|--------------|----------|
| 1 | [가정] | [영향] | [방법] |

**외부 의존성(Dependency)**

| 의존 대상 | 유형 | 담당팀/서비스 | 준비 기한 | 상태 |
|----------|------|-------------|---------|------|
| [외부 API] | API | [팀명] | [기한] | ⏸️ 대기 |
| [타 팀 작업] | 팀간 | [팀명] | [기한] | ⏸️ 대기 |

---

## B. 기술(Tech) 축

> 어떻게 만드는가 — 팀이 따르는 기술 기준

### B-1. 표준 기술 스택

| 레이어 | 기술 | 버전 | 선택 근거 |
|--------|------|------|----------|
| 언어(Language) | [언어] | [버전] | |
| 프레임워크(Framework) | [프레임워크] | [버전] | |
| 런타임(Runtime) | [런타임] | [버전] | |
| 데이터베이스(Database) | [DB] | [버전] | |
| 캐시(Cache) | [캐시] | [버전] | |
| 메시지 큐(Message Queue) | [MQ] | [버전] | |
| 컨테이너(Container) | [컨테이너] | [버전] | |

### B-2. 금지 / 제한 사항

| 분류 | 금지/제한 항목 | 이유 | 대안 |
|------|--------------|------|------|
| ORM/쿼리 | [예: 원시 SQL 직접 사용 금지] | [이유] | [대안] |
| 동시성 | [예: 동기 블로킹 호출 제한] | [이유] | [대안] |
| 외부 의존 | [예: X 라이브러리 사용 금지] | [이유] | [대안] |
| 패턴 | [예: 신의 객체(God Object) 패턴 금지] | [이유] | [대안] |

### B-3. 품질 기준

| 기준 | 목표값 | 측정 도구 | 미달 시 조치 |
|------|--------|----------|------------|
| 단위 테스트 커버리지 | ≥ 80% | [도구] | PR 블록 |
| 통합 테스트 커버리지 | ≥ 60% | [도구] | PR 블록 |
| 타입 검사 통과율 | 100% | [도구] | PR 블록 |
| 순환 복잡도 | ≤ 10 | [도구] | 경고 |
| 함수 최대 라인 수 | ≤ 50줄 | [도구] | 경고 |
| 파일 최대 라인 수 | ≤ 800줄 | [도구] | 경고 |

### B-4. 정적 분석 / 포맷터 / 린터 / 타입체크

| 도구 유형 | 도구명 | 설정 파일 | 실행 시점 | 강제 여부 |
|----------|--------|----------|----------|----------|
| 포맷터(Formatter) | [예: prettier, rustfmt] | [경로] | 제출 전(pre-commit) | 필수 |
| 린터(Linter) | [예: eslint, clippy] | [경로] | 제출 전(pre-commit) | 필수 |
| 타입체크(Type Check) | [예: tsc, mypy] | [경로] | CI | 필수 |
| 정적분석(Static Analysis) | [예: cargo audit] | [경로] | CI | 권장 |

```bash
# 로컬 품질 검사 실행 명령
[검사 명령 예시]
```

### B-5. 보안 기본 원칙

🟢 **[SEC-STD-001]** MVP
When 비밀(API 키, 토큰, 비밀번호)을 관리하면, 시스템은 **SHALL** 환경변수 또는 비밀 관리자(Secrets Manager)를 사용해야 한다.
- **금지**: 코드/설정파일에 평문 하드코딩
- **도구**: [Vault / AWS Secrets Manager / .env + gitignore]

🟢 **[SEC-STD-002]** MVP
When 사용자 입력을 처리하면, 시스템은 **SHALL** 검증(Validation) 후 사용해야 한다.
- **방식**: [스키마 검증 라이브러리]
- **적용**: API 경계, CLI 인자, 파일 읽기

🟢 **[SEC-STD-003]** MVP
When 데이터를 전송하면, 시스템은 **SHALL** TLS 1.2 이상으로 암호화해야 한다.

🔵 **[SEC-STD-004]** Core
When 접근 제어가 필요하면, 시스템은 **SHALL** 최소 권한 원칙을 적용해야 한다.
- **방식**: [역할 기반 접근 제어(RBAC) / 속성 기반 접근 제어(ABAC) / 정책 기반]

| 항목 | 원칙 | 도구/방법 |
|------|------|----------|
| 비밀 관리 | 환경변수 / 비밀 관리자 | [도구명] |
| 키/토큰 | 만료 기한 설정, 주기적 로테이션 | [도구명] |
| 암호화 | AES-256 저장, TLS 전송 | [방법] |
| 접근통제 | 최소 권한 원칙, 역할 기반 접근 제어(RBAC) | [방법] |
| 의존성 취약점 | 주기적 CVE 스캔 | [도구명] |

### B-6. 배포 원칙 (CI/CD)

**브랜치 전략**:

```
main ──────────────────────────────────────→ (프로덕션)
  ↑
  └── develop ────────────────────────────→ (스테이징)
        ↑
        └── feature/[spec-name]-[task] ──→ (개발)
```

**CI/CD 파이프라인 단계**:

| 단계 | 트리거 | 작업 | 통과 기준 |
|------|--------|------|----------|
| 1. 린트 및 포맷(Lint & Format) | PR 생성 | 린터, 포맷터 | 경고 0개 |
| 2. 테스트(Test) | PR 생성 | 단위/통합 테스트 | 커버리지 ≥ 80% |
| 3. 보안 스캔(Security Scan) | PR 생성 | CVE, SAST | 치명적(Critical) 0개 |
| 4. 빌드(Build) | main 머지 | 컨테이너 빌드 | 빌드 성공 |
| 5. 스테이징 배포(Deploy Staging) | main 머지 | 스테이징 배포 | 헬스체크 통과 |
| 6. 프로덕션 배포(Deploy Prod) | 태그/수동 승인 | 프로덕션 배포 | 롤백 준비 |

**릴리즈 방식**: [예: 시맨틱 버전닝(Semantic Versioning) / 날짜 기반 / 기능 플래그(Feature Flag)]

### B-7. 관측성 표준 (Observability)

| 항목 | 표준 | 도구 | 알람 기준 |
|------|------|------|----------|
| **로그(Logs)** | JSON 구조화 로그, 레벨(디버그/정보/경고/에러) | [도구] | 에러 발생 즉시 |
| **메트릭(Metrics)** | 요청수, 레이턴시 p50/p95/p99, 에러율 | [도구] | 에러율 > 1% |
| **트레이싱(Tracing)** | 분산 트레이싱, 상관 ID 전파 | [도구] | 레이턴시 > SLO |
| **알람(Alerting)** | 페이지/슬랙/이메일 채널 구분 | [도구] | [기준] |

```
# 필수 로그 필드
{
  "timestamp": "ISO8601",
  "level": "정보|경고|에러",
  "service": "context-engineering",
  "trace_id": "UUID",
  "message": "...",
  "context": {}
}
```

### B-8. 성능 / 가용성 SLO

| 지표 | SLO 목표 | 측정 방법 | 미달 대응 |
|------|---------|----------|---------|
| 가용성 | ≥ 99.9% | 업타임 모니터링 | 자동 재시작 |
| 응답시간 p95 | < [Xms] | APM | 알람 + 조사 |
| 응답시간 p99 | < [Xms] | APM | 알람 + 스케일링 |
| 처리량 | ≥ [X] RPS | 부하 테스트 | 캐싱/최적화 |
| 에러율 | < 1% | 메트릭 | 즉시 알람 |

**장애 대응 원칙**:

- [ ] 장애 감지 → [X분] 이내 알람 발송
- [ ] 롤백 절차 문서화 및 자동화
- [ ] 사후 회고(Post-mortem) 작성 의무화

---

## C. 구조(Structure) 축

> 어디에 무엇을 두는가 — 팀이 따르는 구조 기준

### C-1. 레포 폴더 구조

```
context-engineering/
├── src/
│   ├── [domain]/          # 도메인 로직 (의존성 없음)
│   ├── [application]/     # 유스케이스 (domain에만 의존)
│   ├── [infrastructure]/  # DB/API/외부 연동 (application에 의존)
│   └── [interface]/       # HTTP/CLI/gRPC (application에 의존)
├── tests/
│   ├── unit/              # 단위 테스트
│   ├── integration/       # 통합 테스트
│   └── e2e/               # E2E 테스트
├── docs/
│   ├── adr/               # 아키텍처 결정 기록
│   ├── runbook/           # 운영 매뉴얼
│   └── api/               # API 레퍼런스
└── .gido/
    └── specs/context-engineering/
        ├── requirements.md
        ├── design.md
        ├── tasks.md
        ├── acceptance.md
        └── steering.md    # 이 문서
```

> 새 기능 추가 시: `src/[domain]/` 또는 `src/[application]/`에 추가

### C-2. 모듈 경계 / 의존 방향 규칙

```mermaid
graph TD
    Interface["인터페이스 계층\n(HTTP/CLI/gRPC)"]
    Application["응용 계층\n(유스케이스)"]
    Domain["도메인 계층\n(비즈니스 로직)"]
    Infrastructure["인프라 계층\n(DB/API/큐)"]

    Interface --> Application
    Application --> Domain
    Infrastructure --> Application

    style Domain fill:#4CAF50,color:#fff
    style Application fill:#2196F3,color:#fff
    style Interface fill:#9C27B0,color:#fff
    style Infrastructure fill:#FF9800,color:#fff
```

**의존 방향 규칙**:

| 계층 | 의존 가능 | 의존 금지 |
|--------|----------|----------|
| 도메인(Domain) | 없음 (순수 로직) | 응용, 인프라, 인터페이스 |
| 응용(Application) | 도메인 | 인프라, 인터페이스 |
| 인프라(Infrastructure) | 응용, 도메인 | 인터페이스 |
| 인터페이스(Interface) | 응용 | 도메인, 인프라 (직접 접근) |

**위반 감지**: [import-linter / dependency-cruiser / cargo deny]

### C-3. 네이밍 규칙

| 대상 | 규칙 | 예시 | 금지 |
|------|------|------|------|
| 패키지/모듈 | 스네이크_케이스(Rust/Python) / 케밥-케이스(TypeScript/JS) | `user_auth` / `user-auth` | 카멜케이스 |
| 파일명 | 스네이크_케이스(Rust/Python) / 카멜케이스(TypeScript/JS) | `user_service.rs` / `UserService.ts` | 공백, 특수문자 |
| 클래스/타입 | 파스칼케이스 | `UserService`, `AuthToken` | 약어 (Svc → Service) |
| 함수/메서드 | 스네이크_케이스(Rust/Python) / 카멜케이스(TypeScript/JS) | `get_user()` / `getUser()` | 동사 생략 |
| 환경변수 | 스크리밍_스네이크_케이스 | `DATABASE_URL`, `API_KEY` | 소문자 |
| 상수 | 스크리밍_스네이크_케이스 | `MAX_RETRY_COUNT` | 소문자 |
| 브랜치 | `[타입]/[spec-name]-[작업]` | `feat/user-auth-login` | 공백, 대문자 |
| 커밋 | 컨벤셔널 커밋(Conventional Commits) | `feat: add login endpoint` | 자유 형식 |

### C-4. 코드 오너십 규칙

| 컴포넌트 | 소유자 | 리뷰 책임 | 필수 승인자 수 | 승인 기준 |
|----------|--------|----------|--------------|----------|
| 도메인 계층(Domain Layer) | [팀/개인] | [팀] | 2명 | 비즈니스 규칙 검증 |
| API 엔드포인트 | [팀/개인] | [팀] | 1명 | API 계약 검증 |
| DB 스키마 변경 | [팀/개인] | [팀] | 2명 | 마이그레이션 검토 |
| 보안 관련 코드 | 보안 리드(Security Lead) | 전체 | 2명 | 보안 검토 필수 |
| 설정/인프라 | DevOps | DevOps | 1명 | 배포 영향 검토 |

**코드 소유자(CODEOWNERS) 예시** (`.github/CODEOWNERS`):

```
# 도메인 로직 — 시니어 리뷰 필수
src/[domain]/       @[owner1] @[owner2]

# 보안 코드 — 보안 리드 리뷰 필수
src/*/auth/         @[security-lead]

# 인프라/배포 설정
*.yml               @[devops-team]
Dockerfile          @[devops-team]
```

### C-5. 문서 배치 규칙

| 문서 유형 | 위치 | 형식 | 업데이트 주기 |
|----------|------|------|-------------|
| 스펙 (요구사항) | `.gido/specs/[name]/requirements.md` | 마크다운(EARS) | 기능 변경 시 |
| 설계 문서 | `.gido/specs/[name]/design.md` | 마크다운(Mermaid) | 아키텍처 변경 시 |
| API 레퍼런스 | `docs/api/` | OpenAPI 3.0 | 엔드포인트 변경 시 |
| ADR (아키텍처 결정) | `docs/adr/ADR-XXX-[제목].md` | 마크다운 | 결정 시 즉시 |
| 런북(운영 매뉴얼) | `docs/runbook/` | 마크다운 | 운영 절차 변경 시 |
| 변경로그(CHANGELOG) | `CHANGELOG.md` | Keep a Changelog | 릴리즈 시 |
| 조종(Steering) 문서 | `.gido/specs/[name]/steering.md` | 이 형식 | 방향 전환 시 |

**ADR 작성 기준**: 아래 상황에서 반드시 ADR 작성

- [ ] 기술 스택 변경 또는 추가
- [ ] 아키텍처 패턴 변경
- [ ] 외부 서비스 교체
- [ ] 성능 트레이드오프 결정

### C-6. 변경 정책

**대규모 리팩토링 절차**:

1. **제안**: steering.md에 변경 배경/범위/리스크 기록
2. **ADR 작성**: `docs/adr/ADR-XXX-refactor-[이름].md` 작성
3. **팀 리뷰**: 관련 코드 소유자 전원 승인
4. **단계적 실행**: 기능 단위로 분리하여 점진적 머지
5. **검증**: 각 단계 후 전체 테스트 스위트 통과 확인

**DB 마이그레이션 절차**:

🟢 **[STRUCT-001]** MVP
When DB 스키마를 변경하면, 시스템은 **SHALL** 마이그레이션 파일을 버전 관리해야 한다.

🟢 **[STRUCT-002]** MVP
When 마이그레이션을 실행하면, 시스템은 **SHALL** 롤백 스크립트를 함께 제공해야 한다.

**API 변경 정책**:

| 변경 유형 | 버전 범프 | 지원 기간 | 공지 방법 |
|----------|----------|---------|---------|
| 하위호환 추가 (필드 추가) | 마이너(Minor) | - | 변경로그 |
| 하위호환 제거 (Breaking) | 메이저(Major) | 최소 3개월 | 공지 + 폐기(Deprecation) 헤더 |
| 보안 패치 | 패치(Patch) | - | 즉시 |

---

## 조종(Steering) 승인 체크리스트

스펙 작성 전 아래 항목을 모두 확인하세요:

### 제품(Product) 축
- [ ] A-1. 제품 목적 (문제 → 결과) 작성 완료
- [ ] A-2. 타깃 사용자/이해관계자 우선순위 확정
- [ ] A-3. 핵심 사용자 여정 1개 이상 작성
- [ ] A-4. 제외 범위(Out-of-Scope) 5개 이상 정의
- [ ] A-5. KPI 1개 이상 (측정방법 포함)
- [ ] A-6. 핵심 비즈니스 규칙 초안 작성
- [ ] A-7. 외부 의존성 및 리스크 등록

### 기술(Tech) 축
- [ ] B-1. 기술 스택 및 버전 확정
- [ ] B-2. 금지/제한 사항 정의
- [ ] B-3. 품질 기준 수치화
- [ ] B-4. 정적 분석 도구 선택 및 설정
- [ ] B-5. 보안 원칙 정의
- [ ] B-6. CI/CD 파이프라인 단계 정의
- [ ] B-7. 관측성 표준 정의
- [ ] B-8. SLO 목표값 설정

### 구조(Structure) 축
- [ ] C-1. 레포 폴더 구조 확정
- [ ] C-2. 모듈 의존 방향 규칙 확정
- [ ] C-3. 네이밍 규칙 최소 세트 확정
- [ ] C-4. 코드 오너십 정의
- [ ] C-5. 문서 배치 규칙 확정
- [ ] C-6. 변경 정책 정의

---

## 승인

| 역할 | 이름 | 승인 일자 | 상태 |
|------|------|---------|------|
| 제품 책임자(Product Owner) | | | ⏸️ 대기 |
| 기술 리드(Tech Lead) | | | ⏸️ 대기 |
| 아키텍처 리드(Architecture Lead) | | | ⏸️ 대기 |

---

## 수정 기록(Revision History)

| 버전 | 날짜 | 작성자 | 변경 내용 |
|---------|------|--------|---------|
| 1.0.0 | 2026-02-15 | | 초기 조종(Steering) 문서 |