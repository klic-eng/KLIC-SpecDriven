# 12. Bootstrap 상세 기능

## 20. 프로젝트 스캐폴딩 (Bootstrap)

### 20.1 개요

`/klic-bootstrap` 또는 `/gido-bootstrap`은 프로젝트 환경을 자동으로 구성한다.

- 에이전트 팀 생성 (`.claude/agents/`)
- 백엔드/프론트엔드 스캐폴딩
- Docker Compose 설정
- MCP 서버 설정

### 20.2 워크플로우

```
/klic-bootstrap (또는 /gido-bootstrap)
    │
    ├── [1] 기술 스택 확인
    │   ├── Case A: 명시됨 → 2단계로
    │   └── Case B: 미명시 → *-plan 자동 발동
    │
    ├── [2] 하위 기술 스택 선택 (AskUserQuestion)
    │   ├── Q1: 데이터베이스 선택
    │   ├── Q2: 인증 포함 여부
    │   └── Q3: 추가 기능 (벡터 DB, Redis, 3D 등)
    │
    ├── [3] 프로젝트 셋업 확인
    │   ├── "예" → 풀스택 환경 생성
    │   └── "에이전트 팀만" → .claude/ 폴더만 생성
    │
    ├── [4] 프로젝트 생성
    │   ├── 에이전트 팀 생성 (항상)
    │   ├── Docker Compose 생성
    │   ├── 백엔드 생성
    │   ├── 프론트엔드 생성
    │   └── Git 초기화
    │
    └── [5] 의존성 설치 확인
        ├── "예" → Docker + npm/pip install + 마이그레이션
        └── "아니오" → 나중에 수동 진행
```

### 20.3 기술 스택 미지정 시 처리

**Case B: 기술 스택 없이 요청**

| 사용자 유형 | 처리 방식 |
|------------|----------|
| **비개발자** | `/klic-plan` 발동 → 21개 질문으로 기술 스택 결정 |
| **개발자** | 기술 스택 직접 질문 (AskUserQuestion) |

**비개발자 경로:**
```
User: /klic-bootstrap

Claude: 기술 스택이 지정되지 않았습니다.
        먼저 /klic-plan으로 프로젝트 기획을 진행하겠습니다.
        21개 질문을 통해 요구사항을 정리하고,
        적합한 기술 스택을 추천해 드립니다.

        [/klic-plan 자동 발동]
```

**개발자 경로:**
```
User: /klic-bootstrap

Claude: 기술 스택을 선택해주세요.

        [Q1] 백엔드 프레임워크는?
        1. FastAPI (Python)
        2. Express (Node.js)
        3. Rails (Ruby)
        4. Django (Python)

        ... (이하 2단계 질문 진행)
```

> **Note:** 21개 질문(Socrates)은 비개발자 전용입니다. 개발자는 기술 스택만 직접 선택합니다.

### 20.4 에이전트 팀 생성

```
.claude/
├── agents/
│   ├── backend-specialist.md      # 백엔드 전문가
│   ├── frontend-specialist.md     # 프론트엔드 전문가
│   ├── database-specialist.md     # 데이터베이스 전문가
│   ├── test-specialist.md         # 테스트 전문가
│   └── 3d-engine-specialist.md    # 3D 선택 시
│
└── commands/
    ├── orchestrate.md             # 오케스트레이터 (Task 도구 사용)
    ├── integration-validator.md   # 통합 검증
    └── agent-lifecycle.md         # 에이전트 생명주기
```

**에이전트 역할:**

| 에이전트 | 역할 |
|----------|------|
| `backend-specialist` | API 개발, 서버 로직, DB 연동 |
| `frontend-specialist` | React 컴포넌트, UI 구현 |
| `database-specialist` | 스키마 설계, 마이그레이션 |
| `test-specialist` | 테스트 작성, 커버리지 관리 |
| `orchestrate` | 서브에이전트 조율 (Task 도구) |

### 20.5 지원 기술 스택

#### 백엔드

| 프레임워크 | 언어 | 인증 | 설명 |
|-----------|------|------|------|
| **FastAPI** | Python | ✅ | SQLAlchemy + JWT + Alembic. AI/데이터 확장성 우수 |
| **NestJS** | TypeScript | ✅ | 구조화된 아키텍처, DI 기반 |
| **Express** | TypeScript | ✅ | 빠른 프로토타이핑, 유연한 구조 |
| **Rails** | Ruby | ✅ | Rails 8 + Hotwire. JS 최소화, SPA 같은 UX |
| **Django** | Python | ✅ | DRF + JWT. 관리자 패널 내장 |
| **Spring Boot** | Java | ✅ | Spring Boot 3. 기업용 표준, 대규모 시스템 |
| **Gin** | Go | ✅ | 고성능 마이크로서비스, 빠른 생산성 |
| **Echo** | Go | ✅ | 미니멀 API, 고성능 |
| **Fiber** | Go | ✅ | Express 영감, 최고 성능, 낮은 메모리 |
| **Axum** | Rust | ✅ | Tokio 기반 고성능, 타입 안전성 |
| **Actix-web** | Rust | ✅ | 최고 성능, Actor 모델 |

#### 프론트엔드

| 프레임워크 | 렌더링 | 인증 UI | 설명 |
|-----------|--------|---------|------|
| **React+Vite** | CSR | ✅ | React 19 + Zustand + TailwindCSS |
| **Next.js** | SSR/ISR/CSR | ✅ | App Router. SEO 중요 서비스 필수 |
| **SvelteKit** | CSR/SSR | ✅ | Svelte 5 Runes. 직관적 상태 관리, 가벼운 번들 |
| **Remix** | SSR | ✅ | Loader/Action 패턴. 서버 중심 |
| **Hotwire (Rails)** | SSR | ✅ | Turbo + Stimulus. JS 최소화 |
| **Vue + Nuxt** | SSR/CSR | ✅ | Vue 3 + Pinia. Composition API |
| **Angular** | CSR/SSR | ❌ | Angular 18+. 대규모 엔터프라이즈 |
| **Thymeleaf** | SSR | ❌ | Java 전용. 전통적 서버 렌더링 |

**렌더링 전략:**
| 전략 | 설명 | 추천 |
|------|------|------|
| CSR | 클라이언트 사이드 렌더링 | 대시보드, 관리자 |
| SSR | 서버 사이드 렌더링 | SEO 필요, 콘텐츠 사이트 |
| ISR | Incremental Static Regeneration | 블로그, 이커머스 |
| SSG | Static Site Generation | 문서, 랜딩 페이지 |

#### 데이터베이스

| DB | Docker | 유형 | 비고 |
|----|--------|------|------|
| **PostgreSQL** | ✅ | RDBMS | 범용. 확장성, JSON 지원 |
| **PostgreSQL + PGVector** | ✅ | Vector DB | AI/RAG/임베딩 검색 |
| **PostgreSQL + Redis** | ✅ | RDBMS + Cache | 세션/캐시 고속 처리 |
| **MariaDB** | ✅ | RDBMS | MySQL 호환, 오픈소스 |
| **MySQL** | ✅ | RDBMS | 범용, 레거시 호환 |
| **MongoDB** | ✅ | NoSQL | 문서 DB, 스키마리스 |
| **SQLite** | ✅ | RDBMS | 로컬 개발, Rails 8 WAL 지원 |
| **Supabase** | - | BaaS | PostgreSQL 기반, 실시간 구독 |
| **Firebase** | - | BaaS | NoSQL, 실시간 동기화 |
| **PocketBase** | ✅ | BaaS | Go 기반, SQLite 내장, 단일 바이너리 |
| **Neon** | - | Serverless | PostgreSQL 서버리스 |

#### 추가 기능

| 기능 | 설명 |
|------|------|
| **PGVector** | AI/RAG용 벡터 임베딩 저장 및 유사도 검색 |
| **Redis** | 세션, 캐시, 큐, Pub/Sub |
| **Three.js** | 3D 시각화, WebGL |
| **Elasticsearch** | 전문 검색, 로그 분석 |
| **RabbitMQ** | 메시지 큐, 비동기 처리 |
| **Kafka** | 대용량 스트리밍, 이벤트 드리븐 |

### 20.6 인증 UI 페이지

`--with-auth` 옵션 시 생성:

| 경로 | 기능 |
|------|------|
| `/login` | 로그인 |
| `/register` | 회원가입 |
| `/profile` | 프로필 (비밀번호 변경, 로그아웃, 계정 삭제) |

### 20.7 예시 시나리오

```
User: FastAPI + React로 에이전트 팀 만들어줘

Claude: 프로젝트 설정을 위해 몇 가지 질문 드리겠습니다.

        [Q1] 어떤 데이터베이스를 사용하시겠습니까?
        1. PostgreSQL (권장)
        2. MySQL
        3. SQLite
        4. MongoDB

User: 1

Claude: [Q2] 인증 기능을 포함할까요?
        1. 예 (권장) - JWT + 로그인/회원가입/프로필
        2. 아니오

User: 1

Claude: [Q3] 추가 기능이 필요하신가요?
        1. 벡터 DB (PGVector)
        2. Redis 캐시
        3. 3D 엔진 (Three.js)
        4. 없음

User: 4

Claude: [Q4] 프로젝트 환경을 셋업할까요?
        1. 예 (권장) - 에이전트 팀 + 백엔드 + 프론트엔드 + Docker
        2. 에이전트 팀만

User: 1

Claude: 프로젝트를 생성합니다...
        [에이전트 팀 생성 중...]
        [Docker Compose 생성 중...]
        [백엔드 생성 중...]
        [프론트엔드 생성 중...]
        [Git 초기화 중...]

        ✅ 프로젝트 셋업이 완료되었습니다!

        의존성 설치와 DB 마이그레이션을 진행할까요?
        1. 예
        2. 아니오

User: 1

Claude: [Docker 시작 중...]
        [백엔드 의존성 설치 중...]
        [프론트엔드 의존성 설치 중...]

        ✅ 완료! 이제 /klic-plan으로 기획을 시작하거나,
        /klic-run으로 개발을 시작할 수 있습니다.
```

---

[← 설치](./11-installation.md) | [목차](../SKILL-DESIGN.md)
