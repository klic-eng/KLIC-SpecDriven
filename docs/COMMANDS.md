# GIDO 커맨드 인덱스

GIDO 커맨드는 14개 namespace로 구성됩니다. 각 namespace는 명확한 역할 영역을 가지며,
Claude Code 플러그인 커맨드(`/gido:*`)와 CLI 서브커맨드(`gido *`)로 동시에 제공됩니다 (Copula 제외 — CLI 전용).

> **워크플로우**(표준 9단계, 도메인별 흐름, MVP 트랙)는 [../README.md](../README.md) 참조.
> **웹 대시보드**(라우트, API, 캐시, 운영 절차)는 [WEB_DASHBOARD.md](WEB_DASHBOARD.md) 참조.
> **자동 생성**: 13개 namespace README는 `python3 GIDO/scripts/gen-namespace-docs.py`로 command frontmatter + body Overview에서 생성됩니다 (인자/예시/관련 커맨드/워크플로우 포함).

## Namespace 인덱스

| Namespace | 역할 | 커맨드 수 | 주 사용 |
|-----------|------|:---:|---------|
| [`spec`](spec/README.md) | 스펙 CRUD·검증·인터뷰 | 9 | 모든 도메인 |
| [`code`](code/README.md) | TDD·디버깅·리뷰·출하 | 8 | 모든 도메인 |
| [`check`](check/README.md) | 품질·보안·규제·합리화 검사 | 6 | 모든 도메인 |
| [`analyze`](analyze/README.md) | 갭·영향·매핑·리뷰 분석 | 8 | 모든 도메인 |
| [`project`](project/README.md) | 초기화·상태·진행률·워크트리 | 6 | 모든 도메인 |
| [`harness`](harness/README.md) | 자연어 요청 → 트랙 자동 라우팅 | 7 | 자동화 진입 |
| [`fde`](fde/README.md) | UI 프로토타입 생성·검증 | 6 | 디자인 단계 |
| [`sponte`](sponte/README.md) | 가설→실험→판정 자율 루프 | 7 | R&D, 최적화 |
| [`muse`](muse/README.md) | 코드 패턴 학습·스킬 자동 생성 | 10 | 메타 학습 |
| [`copula`](copula/README.md) | 지식 그래프 검색·분석 (CLI 전용) | 9 | 지식 축적 |
| [`hooks`](hooks/README.md) | 이벤트 훅 등록·실행 | 4 | 자동화 |
| [`util`](util/README.md) | 검색·목록·내보내기 | 3 | 보조 |
| [`quality`](quality/README.md) | 통합 품질 리포트 | 1 | 거버넌스 |
| [`tools`](tools/README.md) | 사용 가능 도구·스킬 목록 | 1 | 탐색 |

---

## 단독 스킬 (namespace 없음)

namespace에 속하지 않는 진입점·교차 영역 스킬. `gido:init`만 루트 스킬로 유지되며 나머지는 커맨드 파일만 존재.

| 커맨드 | 설명 |
|--------|------|
| `/gido` | GIDO 루트 인덱스 (전체 카탈로그) |
| `/gido:init` | 새 스펙/프로젝트 생성 진입점 |
| `/gido:brainstorm <topic>` | 브레인스토밍 — 아이디어 → 설계 문서 (모든 도메인 공통) |
| `/gido:help` | 도움말 |
| `/gido:harness <request>` | 자연어 요청 진입점 → [harness namespace](harness/README.md) 자동 라우팅 |

---

## CLI 전용 운영 커맨드

아래 항목은 Claude Code slash namespace 문서와 별개로 CLI에서 직접 사용하는 운영 커맨드입니다.

| 커맨드 | 설명 | 예시 |
|--------|------|------|
| `gido web` | Axum + React 웹 대시보드 서버 | `gido web start --background`, `gido web status`, `gido web stop` |
| `gido auth` | OAuth 로그인/로그아웃/상태 관리 | `gido auth status` |
| `gido lex` | Lex enforcement 명령 | `gido lex --help` |
| `gido markdown` | MUSE SOUL/MEMORY/HEARTBEAT Markdown 저장소 관리 | `gido markdown --help` |

`gido web`의 현재 화면 구조는 `Dashboard`, `Spec`, `Workflow`, `Web`, `Quality`, `Gate`, `AI Engines`, `Projects`, `Settings` 중심입니다. `컴플라이언스`, `보안`, `갭 분석`, `영향 분석`, `동기화`는 사이드바 메뉴가 아니라 `/quality` 내부 탭입니다.

---

## 마이그레이션 노트 (구 → 신)

**namespace로 이동된 항목**:
- `/gido:tdd` → `/gido:code:tdd`
- `/gido:debug` → `/gido:code:debug`
- `/gido:progress` → `/gido:project:progress`
- `/gido:red-flags` → `/gido:check:red-flags`

**루트 스킬 정리 (명령은 유지, AI 루트 스킬만 제거)**:
- `/gido:spec` → `spec` namespace 사용 (`/gido:spec:new` 등)
- `/gido:sponte` → `sponte` namespace 사용
- `/gido:fix` → `/gido:code:fix`
- `/gido:quality` → `/gido:check:quality` 또는 `/gido:quality:report`
- `/gido:verify` → `/gido:check:gate` 또는 `/gido:analyze:gap`
- `/gido:auto` / `/gido:flow` → `/gido:harness` (자연어 라우팅으로 통합)
- `/gido:index` / `/gido:guide` → 제거 (내용은 `/gido` 루트 인덱스로 통합)
