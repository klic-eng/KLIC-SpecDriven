---
template: gido/tech-stack-catalog
version: 1.0.0
format: reference
description: 기술 스택 선택지 카탈로그 — 안정화/최신 버전 및 비고
last_updated: 2026-05
---

# 기술 스택 카탈로그 (Tech Stack Catalog)

> 스펙 생성 시 steering.md B-1 기술 스택 선택에 참조.
> **주기적 업데이트 필요** — 분기별로 버전을 확인하세요.

---

## 1. 프론트엔드 프레임워크

| 기술 | 안정화 버전 (LTS) | 최신 버전 | 비고 |
|------|-------------------|-----------|------|
| React | 18.3.x (LTS) | 19.2.x | 서버 컴포넌트(RSC) 안정화 |
| Vue | 3.4.x | 3.5.x | Composition API 기본 |
| Svelte | 4.x | 5.x | 룬(Runes) 리액티비티 |
| Angular | 18.x (LTS) | 19.x | 독립형 컴포넌트 기본 |
| Solid | 1.8.x | 1.9.x | 세밀 리액티비티, 가상 DOM 없음 |
| Preact | 10.x | 10.x | React 호환, 3KB |
| HTMX | 1.9.x | 2.x | 하이퍼미디어 접근 |
| Lit | 3.x | 3.x | Web Components |

## 2. 메타 프레임워크 (SSR/SSG)

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Next.js | 14.x | 15.x | App Router 기본, Turbopack |
| Nuxt | 3.x | 3.x | Nitro 서버 엔진 |
| SvelteKit | 2.x | 2.x | Svelte 5 호환 |
| Remix | 2.x | 2.x | 웹 표준 기반 |
| Astro | 4.x | 5.x | 콘텐츠 사이트 특화, 아일랜드 |
| Analog | 1.x | 1.x | Angular 메타 프레임워크 |
| SolidStart | 0.x | 1.x | Solid SSR 프레임워크 |
| Gatsby | 5.x | 5.x | GraphQL 기반 정적 사이트 |

## 3. 백엔드 런타임

| 기술 | 안정화 버전 (LTS) | 최신 버전 | 비고 |
|------|-------------------|-----------|------|
| Node.js | 22 LTS / 24.x LTS | 25.x | ESM 기본, 내장 테스트 러너 |
| Deno | 2.x | 2.x | TypeScript 네이티브, 보안 샌드박스 |
| Bun | 1.1.x | 1.2.x | Node.js 호환, 고속 번들러 |
| Cloudflare Workers | — | — | Edge 런타임 (V8 isolate) |

## 4. 백엔드 프레임워크

### Rust

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Axum | 0.7.x | 0.8.x | Tokio 생태계 |
| Actix-web | 4.x | 4.x | 액터 기반, 고성능 |
| Rocket | 0.5.x | 0.5.x | 타입 안전 라우팅 |
| Salvo | 0.75.x | 0.77.x | 풀 스택 Rust 웹 |

### Node.js / TypeScript

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Express | 4.x | 5.x | 가장 널리 사용됨 |
| NestJS | 10.x | 11.x | 엔터프라이즈급, 데코레이터 |
| Fastify | 5.x | 5.x | 고속, 플러그인 생태계 |
| Hono | 4.x | 4.x | Edge/Runtime 호환 |
| Elysia | 1.x | 1.x | Bun 네이티브 |

### Python

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| FastAPI | 0.115.x | 0.115.x | 비동기, 자동 OpenAPI |
| Django | 5.1.x | 5.2.x | 풀 스택, ORM 내장 |
| Flask | 3.x | 3.x | 마이크로 프레임워크 |

### Java / JVM

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Spring Boot | 3.3.x | 3.5.x | 전자정부 프레임워크 v5 기반 |
| Quarkus | 3.x | 3.x | GraalVM 네이티브 이미지 |
| Kotlin + Ktor | 3.x | 3.x | 코루틴 기반 |

### Go

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Gin | 1.10.x | 1.10.x | 고속 HTTP |
| Echo | 4.x | 4.x | 미니멀, 미들웨어 |
| Fiber | 3.x | 3.x | Express 스타일 |
| Chi | 5.x | 5.x | 표준 라이브러리 호환 |

## 5. 데이터베이스

### 관계형 (RDBMS)

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| PostgreSQL | 16.x | 18.x | JSONB, pgvector 확장 |
| MySQL | 8.4 LTS | 9.6.x | HeatWave, JSON 테이블 |
| MariaDB | 11.4 LTS | 11.8.x | MySQL 호환 |
| SQLite | 3.47.x | 3.47.x | 임베디드, 서버리스 |
| CockroachDB | 24.x | 24.x | 분산 SQL |
| TiDB | 8.x | 8.x | MySQL 호환 분산 DB |

### NoSQL / 문서

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| MongoDB | 7.0.x | 8.0.x | 문서 DB, Atlas |
| Redis | 7.4.x | 8.x | 인메모리, 스트림 |
| Valkey | 8.x | 8.x | Redis 포크, 오픈소스 |
| KeyDB | 6.x | 6.x | 멀티스레드 Redis 호환 |

### 벡터 / 특수

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Qdrant | 1.x | 1.x | 벡터 검색 |
| Milvus | 2.x | 2.x | 대규모 벡터 DB |
| Meilisearch | 1.x | 1.x | 풀텍스트 검색 |
| OpenSearch | 2.x | 2.x | Elasticsearch 포크 |

### BaaS (Backend as a Service)

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Supabase | — | — | PostgreSQL 기반, 실시간 |
| Firebase | — | — | Firestore, Google 생태계 |
| Appwrite | 1.x | 1.x | 오픈소스 BaaS |

## 6. CSS / UI 프레임워크

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Tailwind CSS | 3.x | 4.x | 유틸리티 퍼스트, JIT |
| Bootstrap | 5.3.x | 5.3.x | 컴포넌트 기반 |
| Panda CSS | 0.x | 0.x | 타입 안전 CSS-in-JS |
| Vanilla Extract | 1.x | 1.x | zero-runtime CSS-in-JS |
| Open Props | 1.x | 1.x | CSS 커스텀 프로퍼티 셋 |
| shadcn/ui | — | — | Radix + Tailwind 컴포넌트 |
| Radix UI | 1.x | 1.x | 비스타일드 접근성 프리미티브 |
| MUI | 5.x | 6.x | Material Design |

## 7. 빌드 도구

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Vite | 5.x | 6.x | Rollup 기반, 빠른 HMR |
| Webpack | 5.x | 5.x | 가장 성숙한 번들러 |
| Turbopack | — | — | Next.js 전용, Rust 기반 |
| Rspack | 1.x | 1.x | Webpack 호환, Rust 기반 |
| esbuild | 0.24.x | 0.25.x | Go 기반 초고속 번들러 |
| Rollup | 4.x | 4.x | ESM 네이티브, 라이브러리 빌드 |
| tsup | 8.x | 8.x | esbuild 기반 라이브러리 빌드 |
| cargo | 1.83.x | 1.93.x | Rust 패키지 매니저/빌드 |

## 8. ORM / 쿼리 빌더

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Prisma | 5.x | 6.x | 스키마 퍼스트, 멀티 DB |
| Drizzle ORM | 0.x | 0.x | SQL-like 타입 안전 |
| TypeORM | 0.3.x | 0.3.x | 데코레이터 기반 |
| Kysely | 0.x | 0.x | 타입 안전 SQL 빌더 |
| sqlx (Rust) | 0.7.x | 0.8.x | 컴파일 타임 쿼리 체크 |
| SQLAlchemy | 2.x | 2.x | Python ORM 표준 |
| Django ORM | 5.x | 5.x | Django 내장 |
| GORM (Go) | 2.x | 2.x | Go ORM |
| sea-orm (Rust) | 1.x | 1.x | 비동기, Dynog |

## 9. 언어

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| TypeScript | 5.5.x | 5.8.x | 타입 안전 JavaScript |
| Python | 3.12.x | 3.14.x | GIL-free 모드 실험 |
| Rust | 1.83.x | 1.93.x | 메모리 안전, zero-cost |
| Go | 1.24.x | 1.26.x | 간결, 고성능 |
| Java | 21 LTS | 24.x | 가상 스레드(ZGC) |
| Kotlin | 2.0.x | 2.1.x | JVM, 멀티플랫폼 |
| C# | 12 (.NET 8) | 13 (.NET 9) | Unity, ASP.NET Core |
| Swift | 5.x | 6.x | iOS/macOS 서버 |

## 10. 테스트

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Vitest | 2.x | 3.x | Vite 네이티브 |
| Jest | 29.x | 30.x | JavaScript 표준 |
| Playwright | 1.48.x | 1.52.x | 멀티 브라우저 E2E |
| Cypress | 13.x | 14.x | E2E, 컴포넌트 테스트 |
| Testing Library | 16.x | 16.x | DOM 테스트 유틸리티 |
| Storybook | 8.x | 9.x | 컴포넌트 문서화 |
| pytest | 8.x | 8.x | Python 표준 |
| cargo test | (Rust) | — | Rust 내장 |
| Go testing | (Go) | — | Go 내장 |

## 11. 컨테이너 / 인프라

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Docker | 27.x | 28.x | 컨테이너 런타임 |
| Kubernetes | 1.31.x | 1.32.x | 컨테이너 오케스트레이션 |
| Terraform | 1.9.x | 1.11.x | IaC |
| Pulumi | 3.x | 3.x | IaC (TypeScript/Python/Go) |
| Nix | 2.x | 2.x | 결정론적 빌드 |

## 12. 호스팅 / 플랫폼

| 기술 | 안정화 버전 | 최신 버전 | 비고 |
|------|------------|-----------|------|
| Vercel | — | — | Next.js 최적화, Edge |
| Cloudflare Workers | — | — | 글로벌 엣지 |
| AWS (Lambda) | — | — | 서버리스, 대규모 |
| Fly.io | — | — | 글로벌 앱 런타임 |
| Railway | — | — | 간편 배포 |
| Netlify | — | — | 정적 사이트 + 서버리스 |

---

## 공공 표준 — 전자정부 프레임워크 v5 세트 (한국)

> 공공사업(조달·행정·국방 등)에서 필수 또는 권장하는 기술 스택 묶음.
> **v5 기준**: Spring Boot 3.3.x + JDK 17 LTS.

### 언어 · 런타임

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| JDK | 17 LTS | v5 표준 (virtual thread preview) |
| JDK (선택) | 21 LTS | Spring Boot 3.3 호환, 가상 스레드 정식 |

### 백엔드 프레임워크

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| Spring Boot | 3.3.x | 전자정부 v5 핵심 |
| Spring Framework | 6.1.x | Boot 3.3 기반 |
| Spring Security | 6.2.x | 인증·인가 (JWT/세션) |
| Spring Data JPA | 3.3.x | ORM |
| MyBatis | 3.5.x | SQL 매퍼 (공공 표준) |
| egovframe-common-components | 5.x | 공통컴포넌트 253종 |

### 빌드 · 의존성

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| Gradle | 8.x | 권장 (v5 신규) |
| Maven | 3.9.x | 기존 v4 호환 |

### 데이터베이스

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| PostgreSQL | 16.x | 공공 표준 1순위 |
| MySQL | 8.4 LTS | 공공 대체 DB |
| Oracle | 19c / 23ai | 대형 공공기관 |
| Tibero | 6.x | 국산 DB (공공 대체) |
| Altibase | 7.x | 국산 DB (실시간) |

### WAS · 웹서버

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| Apache Tomcat | 10.1.x | Spring Boot 내장 |
| JEUS | 8.x | 국산 WAS (대형 공공) |
| WebtoB | 5.x | 국산 웹서버 |

### API 문서

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| SpringDoc OpenAPI | 2.x (Swagger 3) | v5 표준 |
| Swagger UI | 5.x | API 테스트 UI |

### 프론트엔드

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| React | 18.3.x (LTS) | v5 프론트엔드 템플릿 |
| JSP / HTML | — | 기존 v4 호환 |
| 전자정부 공통 UI | 5.x | 공통 컴포넌트 UI |

### CSS · UI

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| Bootstrap | 5.3.x | 공공 표준 (반응형) |
| Tailwind CSS | 3.x | 신규 프로젝트 선택지 |
| 전자정부 표준 CSS | 5.x | 공통 스타일 가이드 |

### 캐시 · 메시지

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| Redis | 7.4.x | 세션/캐시 |
| EHCache | 3.x | 로컬 캐시 |
| Apache Kafka | 3.7.x | MSA 이벤트 스트림 (선택) |

### 테스트

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| JUnit | 5.10.x | 단위 테스트 |
| Mockito | 5.x | 모킹 |
| Spring REST Docs | 3.x | API 통합 테스트 |

### CI/CD · 형상관리

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| Jenkins | 2.x | 공공 표준 CI/CD |
| SonarQube | 10.x | 정적 분석 |
| Nexus | 3.x | 아티팩트 저장소 |
| SVN | 1.14.x | 기존 공공 표준 |
| Git | 2.x | v5 권장 |

### IDE · 개발도구

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| Eclipse eGovFrame | 5.x | 전자정부 전용 IDE |
| VS Code + eGovFrame Extension | — | 경량 대안 |
| egovframe-vscode-initializr | — | 프로젝트 생성기 |

### MSA 옵션 (egovframe-msa-edu)

| 기술 | 안정화 버전 | 비고 |
|------|------------|------|
| Spring Cloud | 2023.x | 서비스 디스커버리 |
| Netflix Eureka | — | 레지스트리 |
| Spring Cloud Gateway | 4.1.x | API 게이트웨이 |
| Config Server | 4.1.x | 중앙 설정 |
| Docker | 27.x | 컨테이너 |
| Kubernetes | 1.31.x | 오케스트레이션 |

---

## 사용자 선호 세트 1 — 간단한 구현 (Prototype)

> 빠른 프로토타입 · 스크립트 · CLI 도구. DB 없이 JSON 파일로 충당.

### 전체 스택

| 레이어 | 기술 | 안정화 버전 | 비고 |
|--------|------|------------|------|
| 런타임 | Node.js | 22 LTS | ESM 기본 |
| 언어 | TypeScript | 5.5.x | 타입 안전 |
| 빌드 | tsx / tsup | 최신 | zero-config 실행 |
| DB | JSON 파일 | — | lowdb, fs 직접 읽기 |
| 테스트 | Vitest | 2.x | 빠른 단위 테스트 |

---

## 사용자 선호 세트 2 — 간단 서비스 (Lightweight Service)

> 소규모 웹 서비스 · API 서버. Rust 백엔드 + Tailwind 프론트엔드.

### 백엔드

| 레이어 | 기술 | 안정화 버전 | 비고 |
|--------|------|------------|------|
| 언어 | Rust | 1.83.x | 메모리 안전 |
| 프레임워크 | Axum | 0.7.x | Tokio 기반 |
| 빌드 | cargo | 1.83.x | Rust 내장 |
| DB | JSON 파일 | — | 경량 데이터 |
| 테스트 | cargo test | — | Rust 내장 |

### 프론트엔드

| 레이어 | 기술 | 안정화 버전 | 비고 |
|--------|------|------------|------|
| UI | React | 18.3.x (LTS) | 선택 |
| UI | Svelte | 4.x | 선택 |
| CSS | Tailwind CSS | 4.x | 유틸리티 퍼스트 |
| 빌드 | Vite | 5.x | 빠른 HMR |
| 테스트 | Vitest | 2.x | 단위 테스트 |

---

## 사용자 선호 세트 3 — 제품 수준 (Production)

> 운영 환경 서비스. PostgreSQL + shadcn/ui 풀스택.

### 백엔드

| 레이어 | 기술 | 안정화 버전 | 비고 |
|--------|------|------------|------|
| 언어 | Rust | 1.83.x | 고성능 마이크로서비스 |
| 언어 | Go | 1.24.x | API 서버 · 동시성 |
| 프레임워크 (Rust) | Axum | 0.7.x | Tokio 생태계 |
| 프레임워크 (Go) | Gin / Echo | 최신 | 선택 |
| ORM (Rust) | sqlx | 0.7.x | 컴파일 타임 쿼리 체크 |
| ORM (Go) | GORM | 2.x | Go 표준 ORM |
| DB | PostgreSQL | 16.x | 관계형 |
| 캐시 | Redis | 7.4.x | 세션 / 캐시 |
| 빌드 (Rust) | cargo | 1.83.x | Rust 내장 |
| 테스트 | cargo test / go test | — | 내장 |

### 프론트엔드

| 레이어 | 기술 | 안정화 버전 | 비고 |
|--------|------|------------|------|
| UI | React | 18.3.x (LTS) | 선택 |
| UI | Svelte | 4.x | 선택 |
| CSS | Tailwind CSS | 4.x | 유틸리티 퍼스트 |
| 컴포넌트 | shadcn/ui | 최신 | Radix + Tailwind |
| 빌드 | Vite | 5.x | 빠른 HMR |
| 테스트 | Vitest + Playwright | 2.x / 1.48.x | 단위 + E2E |

### 인프라

| 레이어 | 기술 | 안정화 버전 | 비고 |
|--------|------|------------|------|
| 컨테이너 | Docker | 27.x | 컨테이너화 |
| 오케스트레이션 | Kubernetes | 1.31.x | 선택 |
| CI/CD | GitHub Actions / GitLab CI | — | 자동화 |

---

> **업데이트 가이드**: 분기별로 각 기술 공식 사이트에서 버전을 확인하고 이 파일을 갱신하세요.
> 주요 소스: [node.green](https://node.green), [endoflife.date](https://endoflife.date), 각 기술 GitHub Releases
