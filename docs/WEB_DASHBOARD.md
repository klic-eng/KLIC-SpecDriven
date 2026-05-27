# GIDO Web Dashboard

이 문서는 GitHub 메인 README의 웹 대시보드 섹션을 보완하는 운영 문서입니다. 기준일은 2026-05-26입니다.

## 목적

GIDO Web Dashboard는 현재 프로젝트의 `.gido/` 상태를 읽어 스펙, 워크플로우, 품질, 웹 분석, AI 엔진, 프로젝트 포트폴리오를 한 화면 체계로 묶어 보여주는 로컬 콘솔입니다.

핵심 원칙:

- CLI가 진짜 실행 주체이고, 웹은 프로젝트 상태를 관찰하고 트리거하는 콘솔입니다.
- 스펙과 요구사항은 Markdown 기반 `.gido/specs/`가 원천입니다.
- 품질/컴플라이언스/보안/갭/영향/동기화는 모두 `/quality` 내부 탭으로 관리합니다.
- 서버는 Axum, 클라이언트는 React SPA이며, 정적 번들은 Rust 바이너리에 포함됩니다.

## 실행

```bash
cd GIDO
cargo build
./target/debug/gido web start --port 5555 --host 127.0.0.1 --background
```

운영 명령:

| 명령 | 설명 |
|------|------|
| `gido web start` | 포그라운드 실행 |
| `gido web start --background` | 백그라운드 실행 |
| `gido web start --port 3000 --open` | 포트 지정 후 브라우저 열기 |
| `gido web status` | PID와 서버 상태 확인 |
| `gido web stop` | 백그라운드 서버 중지 |

로그는 `.gido/web.log`에 기록됩니다.

## 현재 정보 구조

| 영역 | 사이드바 항목 | 경로 | 설명 |
|------|---------------|------|------|
| Dashboard | Dashboard | `/` | 전체 KPI와 현재 작업 흐름 |
| Core Workflow | Spec | `/specs` | 스펙 목록과 상세 |
| Core Workflow | Workflow | `/workflow` | 9단계 파이프라인 |
| Core Workflow | Code | `/workflow/code-create` | 코드 생성 단계 |
| Core Workflow | Review | `/workflow/code-review` | 코드 리뷰 단계 |
| Analysis & Check | Web | `/web-analysis` | 웹 IA/WCAG/디자인/이슈 분석 |
| Analysis & Check | Quality | `/quality` | 품질 내부 탭 |
| Analysis & Check | Gate | `/workflow/gate-check` | 품질 게이트 |
| AI Engines | Sponte | `/engines/sponte` | 자율 실험 루프 |
| AI Engines | MUSE | `/engines/muse` | 패턴 학습/기억 |
| AI Engines | Copula | `/engines/copula` | 지식 그래프 |
| AI Engines | FDE UI/UX | `/engines/fde` | UI/UX 프로토타이핑 |
| Management | Projects | `/projects` | 프로젝트 포트폴리오 |
| Management | Settings | `/settings` | 환경 설정 |
| Management | System Status | `/settings?panel=system` | 시스템 상태 |
| Management | Docs | `/projects?tab=guide` | 가이드 문서 |

## Quality 탭 구조

`/quality`는 하나의 사이드바 메뉴이며 내부 탭으로 세부 기능을 제공합니다.

| 탭 | URL | 설명 |
|----|-----|------|
| 품질 | `/quality` | 요구사항, 테스트, 컴플라이언스, 게이트 KPI |
| 컴플라이언스 | `/quality?tab=compliance` | K-LAW/PII/정책 준수 현황 |
| 보안 | `/quality?tab=security` | 결함률, 위험 항목, 보안 요약 |
| 갭 분석 | `/quality?tab=gap-analysis` | 스펙 대비 구현 누락 |
| 영향 분석 | `/quality?tab=impact` | 스펙 변경 영향 파일/의존성/다이어그램 |
| 동기화 | `/quality?tab=sync-status` | 스펙-코드 동기화 상태 |

사이드바에는 위 탭들이 별도 메뉴로 나오지 않습니다. 탭 URL로 직접 접근해도 사이드바 active 상태는 `Quality`에만 표시됩니다.

## API 개요

### 핵심 API

| API | 용도 |
|-----|------|
| `/api/dashboard` | 대시보드 기본 데이터 |
| `/api/kpi` | KPI 집계 |
| `/api/specs` | 스펙 목록 |
| `/api/specs/metrics` | 스펙 카운트, 티어, 상태 |
| `/api/workflow/pipeline` | 9단계 파이프라인 상태 |
| `/api/workflow/trigger` | 워크플로우 단계 실행 트리거 |
| `/api/quality/dashboard` | 품질 KPI |
| `/api/quality/by-category` | 품질 카테고리 점수 |
| `/api/quality/sync` | 품질 캐시 수동 갱신 |
| `/api/gap` | 갭 분석 |
| `/api/impact/{id}` | 영향 분석 |
| `/api/sync` | 동기화 상태 |
| `/api/web-analysis/status` | 웹 분석 상태 |
| `/api/engines/status` | 엔진 실행 상태 |
| `/api/copula/graph` | Copula 그래프 투영 |
| `/api/projects/metrics` | 프로젝트 KPI |

### 캐시 정책

| 데이터 | 정책 |
|--------|------|
| Quality Dashboard | 서버 캐시 사용, `/api/quality/sync`로 갱신 |
| Quality by Category | 서버 캐시 사용, `/api/quality/sync`로 갱신 |
| Impact | 스펙 ID별 서버 캐시 사용 |
| React Query | 주요 품질/영향도 쿼리는 불필요한 mount/focus 재조회 억제 |

## 현재 대시보드 스냅샷

2026-05-26 로컬 API 기준:

| 지표 | 값 |
|------|----|
| 스펙 | 10개 |
| 스펙 상태 | draft 10, approved 0 |
| 요구사항 | 583개 |
| 품질 점수 | 67.4% |
| 테스트 통과율 | 94.2% |
| 컴플라이언스 | 67.5% |
| 프로젝트 | 10개 |
| 엔진 상태 | MUSE/Copula/FDE running, Sponte idle |

## 빌드와 배포 반영

웹 변경 반영 순서:

```bash
cd GIDO/web
bun run build
cd ..
cargo build
./target/debug/gido web stop
./target/debug/gido web start --port 5555 --host 127.0.0.1 --background
```

이 순서를 지키는 이유는 Rust 서버가 `web/dist`를 런타임에 파일시스템에서 읽지 않고 컴파일 시점에 포함하기 때문입니다.

## 검증 체크리스트

문서나 UI를 수정한 뒤 최소 확인:

```bash
cd GIDO/web
bunx tsc --noEmit
bun run test:run src/components/layout/Sidebar.test.tsx
bun run test:run src/pages/QualityCompliance.test.tsx
bun run build
cd ..
cargo build
```

브라우저 확인:

- `/quality?tab=impact`에서 영향 분석 데이터가 보인다.
- 사이드바에 `Security`, `Compliance`, `Gap`, `Impact`, `Sync`가 별도 링크로 나오지 않는다.
- `/quality?tab=impact`에서도 사이드바 active는 `Quality`다.
- 콘솔 에러가 없다.

## 관련 문서

- [README.md](../README.md)
- [GIDO/web/README.md](../GIDO/web/README.md)
- [route-migration.md](route-migration.md)
- [COMMANDS.md](COMMANDS.md)
