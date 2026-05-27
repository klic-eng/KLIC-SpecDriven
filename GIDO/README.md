# GIDO CLI

```
                                        ╔█╗
   ██████╗  ██╗ ██████╗   ██████╗      ╔█ █╗
  ██╔════╝  ██║ ██╔══██╗ ██╔═══██╗    ╔██ ██╗
  ██║  ███╗ ██║ ██║  ██║ ██║   ██║   ║███ ███║
  ██║   ██║ ██║ ██║  ██║ ██║   ██║    ║██ ██║
  ╚██████╔╝ ██║ ██████╔╝ ╚██████╔╝  ╔████ ████╗
   ╚═════╝  ╚═╝ ╚═════╝   ╚═════╝   ╚═════════╝

  Spec-Driven Development CLI
```

EARS + RFC 2119 표기법 기반 스펙 주도 개발 도구입니다.
**한국 AI 기본법 (2026-01-22 시행) 준수 검사 내장**

## 설치

> **전체 설치 가이드**: [../docs/INSTALL.md](../docs/INSTALL.md)

**사전 요구사항**: Rust stable, Bun 1.0+, Git, Claude Code CLI(슬래시 커맨드 사용 시)

```bash
# 1. 소스 빌드 + 전역 설치
cd GIDO
./scripts/build-and-install.sh --release

# 2. 프로젝트 초기화 (Claude Code 플러그인 연동 포함)
cd your-project
gido project init --scope project    # 프로젝트별
# 또는
gido project init --scope global     # 사용자 전역
```

설치 후 `which gido`가 `~/.cargo/bin/gido` 또는 `~/.gido/bin/gido`를 가리키면 완료.  
Claude Code에서 `/gido:help`로 플러그인 연동을 확인합니다.

## 빠른 시작

```bash
gido web start --background     # 웹 대시보드 (http://localhost:5555)
gido web status                 # 서버 상태 확인
gido spec new <name>            # 새 스펙 생성
gido code create <spec>         # 스펙에서 코드 생성 (TDD)
gido check quality <path>       # 코드 품질 검사
```

## 빌드

```bash
cargo build --release                                      # Rust 바이너리
./scripts/build-and-install.sh --release                   # 빌드 + 전역 설치
cd web && bun run build && cd .. && cargo build --release  # 웹 변경 시 전체 빌드
```

## 웹 대시보드 현황

웹 대시보드는 `gido web start`로 실행되는 Axum + React SPA입니다. `web/dist`가 Rust 바이너리에 컴파일 시점 포함되므로, 프론트엔드 변경 후에는 `bun run build`와 `cargo build`를 모두 다시 실행해야 합니다.

현재 IA:

| 그룹 | 화면 |
|------|------|
| Dashboard | `/` |
| Core Workflow | `/specs`, `/workflow`, `/workflow/code-create`, `/workflow/code-review` |
| Analysis & Check | `/web-analysis`, `/quality`, `/workflow/gate-check` |
| AI Engines | `/engines/sponte`, `/engines/muse`, `/engines/copula`, `/engines/fde` |
| Management | `/projects`, `/settings` |

`컴플라이언스`, `보안`, `갭 분석`, `영향 분석`, `동기화`는 `/quality` 페이지 내부 탭입니다. 사이드바에는 별도 메뉴로 표시하지 않습니다.

자세한 내용은 [../docs/WEB_DASHBOARD.md](../docs/WEB_DASHBOARD.md)와 [web/README.md](web/README.md)를 참조하세요.

## 도메인별 워크플로우

GIDO는 6개 도메인(IT/Software, 건설/인프라, 공공/행정, 금융, 제조, 의료)별로 다른 규제·아키텍처·품질 기준을 적용합니다.  
`/gido:spec:new` 첫 질문(Q2)에서 도메인을 선택하면 이후 흐름이 자동 조정됩니다.

---

### 표준 9단계 흐름 (모든 도메인 공통)

모든 도메인은 아래 9단계를 기본으로 따르며, 도메인별로 추가 단계가 삽입됩니다.

```
spec:new → spec:validate → brainstorm → code:create
        → analyze:gap → code:review → check:quality → check:gate → code:ship
```

| 단계 | 커맨드 | 설명 | 모든 도메인 필수 |
|------|--------|------|:---:|
| 1. 스펙 생성 | `/gido:spec:new <name>` | 인터랙티브 Q&A → EARS 요구사항 생성 | ✅ |
| 1'. 대안: 인터뷰 | `/gido:spec:interview` | YC 스타일 질문 → 스펙 생성 | — |
| 2. 검증 | `/gido:spec:validate` | EARS + RFC 2119 문법 검사 | ✅ |
| 2'. 편집 | `/gido:spec:edit <name>` | 스펙 수정 (필요 시) | — |
| 3. 설계 | `/gido:brainstorm <topic>` | 아이디어 → 아키텍처 설계 문서 | ✅ |
| 4. 구현 | `/gido:code:create <spec>` | TDD RED-GREEN-REFACTOR | ✅ |
| 5. 갭 분석 | `/gido:analyze:gap <spec>` | 미구현 요구사항 확인 | ✅ |
| 6. 코드 리뷰 | `/gido:code:review` | 스펙 준수 기반 코드 리뷰 | ✅ |
| 7. 품질 검사 | `/gido:check:quality <path>` | 복잡도·중복·린트 | ✅ |
| 8. 품질 게이트 | `/gido:check:gate` | CI/CD 통과 기준 검사 | ✅ |
| 9. 출하 | `/gido:code:ship` | 버전범프 → CHANGELOG → PR | ✅ |

> **모든 스펙 필수 항목**: K-SPEC-004 헌법 준수 — 모든 스펙은 `G-COR-CONST` 카테고리에 헌법 준수 요구사항을 포함해야 합니다.

> **빠른 MVP 트랙은 [별도 섹션](#빠른-mvp-트랙-크로스-도메인) 참조** (모든 도메인에 적용 가능)

---

### IT/Software (일반)

**적용**: 스타트업, SaaS, 내부 도구, API 서비스

**표준 9단계 + 추가**:
```
표준 9단계
  → check:security  (단계 7과 8 사이, 권장)
```

**spec:new 입력 예시**:
- Q2=IT/Software / Q6=모놀리식 또는 MSA / Q7=DDD 또는 Clean

**핵심 차이점**:

| 항목 | 설정 |
|------|------|
| 기술스택 | 자유 선택 (제한 없음) |
| 아키텍처 | 자유 선택 |
| 규제 | 일반적인 정보통신망법, 저작권법 |

---

### 건설/인프라

**적용**: 건설 PM, BIM, 안전 관리, 현장 모니터링, 시설물 관리

**표준 9단계 + 추가**: 표준 흐름 그대로 적용

**핵심 차이점**:

| 항목 | 설정 |
|------|------|
| 인터페이스 | 현장 ↔ 사무소 오프라인 동기화 (`G-SIR-OFFLINE-*`) |
| 안전 | KOSHA 안전관리 요구사항 (`G-COR-SAFETY-*`) |
| 표준 | BIM IFC 표준 준수 (`G-STR-BIM-*`) |
| 규제 | 산업안전보건법, 건설기술 진흥법 |

---

### 공공/행정

**적용**: 공공기관, 국책기관, 지자체, 공단, 정부24 연계 시스템

**표준 9단계 + 추가**:
```
표준 9단계
  → check:security      (단계 7-8 사이, 필수)
  → check:compliance    (단계 8-9 사이, K-LAW 필수)
```

**spec:new 입력 예시**:
```bash
/gido:spec:new g2c-portal
# Q2 → 공공/행정
# Q3 → Enterprise (직원 100인+)
# Q6 → MSA
# Q7 → Layered (전자정부 표준)
# Q8 → 전자정부 프레임워크 v5 ← 자동 제안
# Q11 → Yes (전자정부 v5 적용) ← 공공 도메인에서 반드시 질문
# Q13 → Yes (내부망/외부망 분리)
```

**핵심 차이점**:

| 항목 | 설정 |
|------|------|
| 기술스택 | 전자정부 프레임워크 v5 (Spring Boot 3 + JDK 17) ⭐ 필수 |
| 아키텍처 | MSA 또는 모듈러 모놀리식 |
| DB | PostgreSQL (Oracle 허용) |
| 보안 | 내부망/외부망 분리 여부 (Q13) 반드시 결정 |
| AI 준수 | K-LAW 검사 (`/gido:check:compliance`) 필수 |
| 규제 | 개인정보보호법, 전자정부법 |

---

### 금융

**적용**: 핀테크, 은행 API, 보험, 결제 시스템

**표준 9단계 + 추가**:
```
표준 9단계
  → check:security      (단계 7-8 사이, 필수 — OWASP 금융 등급)
  → check:compliance    (단계 8-9 사이, K-LAW + 금융소비자보호법 필수)
```

**구현 시 추가 강조점**: `code:create` 단계에서 트랜잭션 불변식(원자성·일관성) 테스트를 우선 작성.

**핵심 차이점**:

| 항목 | 설정 |
|------|------|
| 보안 레벨 | `check:security` 강화 (계좌/카드번호 탐지) |
| PII 방지 | K-LAW_024, K-LAW_025 (계좌·카드번호 입력 절대 금지) |
| 트랜잭션 | 원자성 보장 요구사항 필수 (`G-SFR-TXN-*`) |
| 규제 | 금융소비자보호법, 전자금융거래법 |

---

### 의료

**적용**: EMR, 병원 정보 시스템, 헬스케어 앱, 의료기기 소프트웨어

**표준 9단계 + 추가**:
```
spec:new → spec:validate
  → check:compliance(스펙 단계)  ← 의료만의 특수 요건: 스펙 작성 직후 K-LAW_029 사전 점검
  → brainstorm → code:create → analyze:gap → code:review → check:quality
  → check:security      (단계 7-8 사이, 필수)
  → check:compliance    (단계 8-9 사이, 운영 단계 재점검)
  → check:gate → code:ship
```

> **`check:compliance` 두 번 실행은 의도된 설계**: 의료 도메인은 K-LAW_029(건강정보 ABSOLUTE) 위반 시 복구 불가하므로, 스펙 단계와 출하 직전 양쪽에서 사전·사후 검증.

**구현 시 추가 강조점**: `code:create` 단계에서 의료기록 접근 제어(RBAC) 테스트를 우선 작성.

**핵심 차이점**:

| 항목 | 설정 |
|------|------|
| PII 최고 등급 | K-LAW_029 (건강정보 ABSOLUTE 금지) |
| 접근 제어 | RBAC 필수 (의사/간호사/환자 역할 분리) |
| 감사 로그 | 모든 의료정보 조회 로그 `G-SER-AUDIT-*` 필수 |
| 규제 | 의료법, 개인정보보호법, 의료기기법 |

---

### 제조

**적용**: 스마트 팩토리, IoT 센서, MES, 설비 모니터링

**표준 9단계 + 추가**:
```
표준 9단계
  → check:security      (단계 7-8 사이, 권장)
```

**구현 시 추가 강조점**: 
- `brainstorm`에서 엣지-클라우드 분리 아키텍처 결정
- `code:create`에서 센서 데이터 파이프라인 테스트 우선
- `check:quality`에서 실시간 성능 요구사항(`G-PER-*`) 검증 강화

**핵심 차이점**:

| 항목 | 설정 |
|------|------|
| 성능 요구사항 | `G-PER-RT-*` (실시간 응답 < 100ms) 필수 |
| 신뢰성 | `G-SNR-REL-*` (99.9%+ 가용성) |
| 프로토콜 | MQTT, OPC-UA, Modbus 인터페이스 스펙 (`G-SIR-*`) |
| 스택 | Rust/Go (엣지), Python (데이터 분석) |

---

### 도메인별 핵심 커맨드 비교

| 단계 | IT/Software | 건설/인프라 | 공공/행정 | 금융 | 의료 | 제조 |
|---|:---:|:---:|:---:|:---:|:---:|:---:|
| `spec:new` | ✅ | ✅ | ✅ + Q11 | ✅ | ✅ | ✅ |
| `spec:validate` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `check:compliance` (스펙단계) | — | — | — | — | **✅ 사전** | — |
| `brainstorm` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `code:create` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `analyze:gap` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `code:review` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `check:quality` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ + 성능 |
| `check:security` | 권장 | 권장 | **필수** | **필수** | **필수** | 권장 |
| `check:compliance` (출하단계) | 선택 | 선택 | **필수** | **필수** | **필수** | 선택 |
| `check:gate` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `code:ship` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |

> **표 읽는 법**: ✅=표준, **필수**=도메인 규제로 강제, 권장=도메인 특성상 권장, 선택=프로젝트 판단, —=해당 없음

---

### 자동화 진입: Harness

위 9단계를 자동으로 실행하려면 **Harness**를 사용하세요:

```bash
/gido:harness "<자연어 요청>"
```

**Harness**는 자연어 요청을 분석하여 적절한 트랙으로 라우팅합니다:
- **Triage**: 요청 분류 (신규 기능/버그 수정/코드 분석 등)
- **Plan**: 설계 선택지 정리 (아키텍처, 기술 스택 결정)
- **Build**: TDD 자동 구현
- **Verify**: 품질·보안·스펙 검증 게이트
- **Review**: 패턴 축적 및 반복 이슈 검토

예시:
```bash
/gido:harness "인증 기능 추가"           # 신규 기능 자동 파이프라인
/gido:harness "로그인 버그 수정"          # 버그 수정 자동 파이프라인
/gido:harness "코드 품질 개선"          # 리팩터링 자동화
```

> **참고**: Harness는 위 9단계를 자동화하는 파이프라인으로, 각 단계별 커맨드를 순차 실행합니다.  
> 수동으로 각 단계를 개별 실행하려면 위 표의 커맨드를 직접 사용하세요.

---

### 빠른 MVP 트랙 (크로스 도메인)

빠르게 PoC/MVP를 만들어야 할 때, **표준 9단계 중 다음 5단계는 절대 생략 불가**:

```
spec:interview --mode startup --tier mvp
  → spec:validate          ← 생략 시 EARS 문법 오류로 빌드 실패
  → code:create --tier mvp
  → analyze:gap            ← 생략 시 미구현 요구사항 모르고 ship
  → check:gate
  → code:ship
```

| 단계 | 표준 흐름 대비 |
|------|---------------|
| 생략 가능 | `brainstorm`(인터뷰가 대체), `code:review`, `check:quality` |
| 생략 불가 | `spec:validate`, `analyze:gap` |
| 도메인 추가 단계 | 공공·금융·의료는 `check:compliance` 여전히 필수 |

> **주의**: 의료·금융 도메인은 MVP라도 `check:compliance` 생략 불가 (규제 위반).

---

### FDE 프로토타이핑 (UI 먼저 만들 때)

스펙 없이 UI 프로토타입을 먼저 만들고 역으로 스펙을 생성하는 흐름:

```
fde:brainstorm    (서비스 분류 + UX 전략)
  → fde:generate  (HTML/CSS/JS 프로토타입 생성)
  → fde:verify    (BRIEF 준수·가이드 위반 검증)
  → fde:serve     (로컬 프리뷰)
  → analyze:reverse  (코드 → 스펙 역추출)
  → spec:validate
  → code:create   (프로토타입 기반 구현)
```

---

### 레거시 코드 스펙화

기존 코드에서 스펙을 추출하는 흐름:

```
analyze:reverse <path>   (코드 → 스펙 역추출)
  → spec:validate        (생성된 스펙 검증)
  → spec:edit            (스펙 보완)
  → analyze:gap          (미구현 요구사항 확인)
  → analyze:sync         (스펙-코드 동기화 상태)
  → code:create          (갭 메우기)
```

---

## /gido 커맨드 레퍼런스 (Namespace별)

GIDO 커맨드는 14개 namespace로 구성됩니다. 각 namespace는 명확한 역할 영역을 가지며,
Claude Code 플러그인 커맨드(`/gido:*`)와 CLI 서브커맨드(`gido *`)로 동시에 제공됩니다 (Copula 제외 — CLI 전용).

| Namespace | 역할 | 커맨드 수 | 주 사용 |
|-----------|------|:---:|---------|
| [`spec`](#spec--스펙-관리) | 스펙 CRUD·검증·인터뷰 | 9 | 모든 도메인 |
| [`code`](#code--코드-생성구현) | TDD·디버깅·리뷰·출하 | 7 | 모든 도메인 |
| [`check`](#check--검증품질-검사) | 품질·보안·규제·합리화 검사 | 6 | 모든 도메인 |
| [`analyze`](#analyze--코드--스펙-분석) | 갭·영향·매핑·리뷰 분석 | 8 | 모든 도메인 |
| [`project`](#project--프로젝트-관리) | 초기화·상태·진행률·워크트리 | 6 | 모든 도메인 |
| [`harness`](#harness--워크플로우-라우터) | 자연어 요청 → 트랙 자동 라우팅 | 8 | 자동화 진입 |
| [`fde`](#fde--프로토타이핑) | UI 프로토타입 생성·검증 | 6 | 디자인 단계 |
| [`sponte`](#sponte--자율-실험-루프) | 가설→실험→판정 자율 루프 | 7 | R&D, 최적화 |
| [`muse`](#muse--자기-개선-엔진) | 코드 패턴 학습·스킬 자동 생성 | 10 | 메타 학습 |
| [`copula`](#copula--지식-그래프) | 지식 그래프 검색·분석 (CLI 전용) | 9 | 지식 축적 |
| [`hooks`](#hooks--이벤트-훅) | 이벤트 훅 등록·실행 | 4 | 자동화 |
| [`util`](#util--유틸리티) | 검색·목록·내보내기 | 3 | 보조 |
| [`quality`](#quality--품질-리포트) | 통합 품질 리포트 | 1 | 거버넌스 |
| [`tools`](#tools--도구-탐색) | 사용 가능 도구·스킬 목록 | 1 | 탐색 |
| [단독 스킬](#단독-스킬-namespace-없음) | 독립 호출 (`gido:` prefix 없음) | 5 | 즉시 호출 |

---

### `spec` — 스펙 관리

EARS + RFC 2119 표기법 기반 스펙 CRUD.

| 커맨드 | 설명 |
|--------|------|
| `/gido:spec:new <name>` | 새 스펙 생성 — 인터랙티브 Q&A (도메인/아키텍처/규제) |
| `/gido:spec:interview` | YC 스타일 제품 질문 → EARS 요구사항 스펙 |
| `/gido:spec:validate` | EARS + RFC 2119 문법 검증 |
| `/gido:spec:edit <name>` | 스펙 편집 |
| `/gido:spec:list` | 스펙 목록 조회 |
| `/gido:spec:status <name>` | 스펙 상태 (draft/review/approved/implemented) |
| `/gido:spec:parse` | 스펙 파싱 (요구사항 추출) |
| `/gido:spec:sync` | 출하 후 스펙↔코드 동기화 |
| `/gido:spec:export <name>` | 스펙 내보내기 |

---

### `code` — 코드 생성/구현

스펙 → TDD → 디버깅 → 리뷰 → 출하 파이프라인.

| 커맨드 | 설명 |
|--------|------|
| `/gido:code:create <spec>` | 스펙 기반 TDD 코드 생성 (RED-GREEN-REFACTOR) |
| `/gido:code:tdd` | TDD 사이클 강제 실행 (RED-GREEN-REFACTOR 프로세스) |
| `/gido:code:debug` | 체계적 디버깅 (가설 → 검증 → 수정) |
| `/gido:code:fix` | 품질 이슈 LLM 자동 수정 |
| `/gido:code:review` | 스펙 준수 기반 코드 리뷰 |
| `/gido:code:analyze` | 코드 구조·의존성·복잡도 분석 |
| `/gido:code:ship` | 검증→게이트→테스트→버전범프→CHANGELOG→PR 전체 파이프라인 |

---

### `check` — 검증/품질 검사

품질 게이트 및 규제 준수 검사.

| 커맨드 | 설명 |
|--------|------|
| `/gido:check:spec [name]` | EARS + RFC 2119 스펙 문법 검증 |
| `/gido:check:quality <path>` | 코드 품질 (복잡도·중복·린트) |
| `/gido:check:security <path>` | OWASP Top 10 보안 취약점 |
| `/gido:check:compliance <file>` | AI 기본법(K-LAW) 준수 |
| `/gido:check:gate` | CI/CD 품질 게이트 통합 |
| `/gido:check:red-flags` | 합리화 패턴 감지 및 차단 ("이번만 TDD 건너뛰자" 같은 위험 신호) |

---

### `analyze` — 코드 ↔ 스펙 분석

스펙과 구현 간의 정합성 분석.

| 커맨드 | 설명 |
|--------|------|
| `/gido:analyze:gap <spec>` | 스펙 대비 미구현 요구사항 |
| `/gido:analyze:impact <spec>` | 스펙 변경 시 코드 영향 범위 |
| `/gido:analyze:diff <spec>` | Git 기반 스펙 변경사항 비교 |
| `/gido:analyze:sync <spec>` | 스펙↔코드 동기화 상태 |
| `/gido:analyze:mapping <spec>` | 스펙↔코드 매핑 현황 |
| `/gido:analyze:reverse <path>` | 기존 코드 → 스펙 역추출 |
| `/gido:analyze:review` | 주간 리뷰 (커밋·진행률·실험 결과) |
| `/gido:analyze:learn <path>` | 코드베이스 → 인터랙티브 HTML 강좌 |

---

### `project` — 프로젝트 관리

GIDO 프로젝트 라이프사이클 관리.

| 커맨드 | 설명 |
|--------|------|
| `/gido:project:init` | `.gido/` 디렉토리 생성 및 초기화 |
| `/gido:project:status` | 프로젝트 스펙·구현·품질 현황 요약 |
| `/gido:project:progress` | 진행률 (기도북) — 티어별 구현 진척도 |
| `/gido:project:implement <spec>` | 티어(MVP/Core/Product/RFP)별 순차 TDD |
| `/gido:project:workflow` | 프로젝트 워크플로우 설정 |
| `/gido:project:worktree` | Git 워크트리 격리 작업 공간 |

---

### `harness` — 워크플로우 라우터

자연어 요청을 triage → plan/build/ux/verify/review → coord 흐름으로 자동 라우팅.

| 커맨드 | 설명 |
|--------|------|
| `/gido:harness <request>` | 진입점 — 요청 분석 후 트랙 자동 선택 |
| `/gido:harness:triage` | 분류 — 사용자 요청을 GIDO 작업 유형으로 분류, 다음 트랙 추천 |
| `/gido:harness:plan` | 설계 — contra/radix/astra/lex/summa 패턴으로 설계 선택지 정리 |
| `/gido:harness:build` | 구현 — corpus/tdd-implementer 패턴으로 테스트 우선 구현 |
| `/gido:harness:ux` | UX — fde-triage/domain-guide/architect/designer 흐름으로 UI 설계·프로토타입 |
| `/gido:harness:verify` | 검증 — veritas 패턴으로 quality/security/spec/verify 게이트 수행 |
| `/gido:harness:review` | 리뷰 — ratio/sponte 패턴으로 반복 이슈·패턴·실험 결과 리뷰 |
| `/gido:harness:coord` | 조율 — triage/plan/build/ux/verify/review 라우팅 및 결과 수렴 |

---

### `fde` — 프로토타이핑

Frontend Design Engineering — UI 먼저 만들고 역으로 스펙 추출.

| 커맨드 | 설명 |
|--------|------|
| `/gido:fde:brainstorm` | 서비스 분류 + UX/UI 전략 설계 |
| `/gido:fde:generate` | Design Brief → HTML/CSS/JS 프로토타입 |
| `/gido:fde:verify` | BRIEF 준수·가이드 위반 검증 |
| `/gido:fde:list` | 프로토타입 목록 및 상태 |
| `/gido:fde:serve` | 로컬 프리뷰 서버 |
| `/gido:fde:export` | 프로토타입 ZIP 내보내기 |

---

### `sponte` — 자율 실험 루프

Ratio(가설) → Corpus(구현) → Veritas(판정) 자율 사이클.

| 커맨드 | 설명 |
|--------|------|
| `/gido:sponte:setup` | 실험 루프 인터랙티브 셋업 |
| `/gido:sponte:run` | 실험 사이클 시작 (KEEP/DISCARD/CRASH 판정) |
| `/gido:sponte:strategy` | 전략 사이클 수동 실행 (Contra→Radix→Astra) |
| `/gido:sponte:status` | 양 트랙(spec/code) 현재 상태 |
| `/gido:sponte:query` | mem.md 쿼리 (failures/confirmed/hypotheses) |
| `/gido:sponte:report` | 실험 히스토리 보고서 |
| `/gido:sponte:resume` | 세션 이어받기 (session.json 기반) |

---

### `muse` — 자기 개선 엔진

코드베이스 패턴 학습 → 스킬·규칙·훅 자동 생성.

| 커맨드 | 설명 |
|--------|------|
| `/gido:muse:init` | MUSE 메모리 디렉토리 초기화 |
| `/gido:muse:analyze` | 코드베이스 패턴 추출 (instinct) |
| `/gido:muse:suggest` | 패턴 기반 스킬·규칙·훅 제안 |
| `/gido:muse:suggestions` | 미처리 제안 목록 |
| `/gido:muse:list` | 메모리 파일 목록 |
| `/gido:muse:read` | 메모리 파일 읽기 |
| `/gido:muse:write` | 메모리 파일 작성·수정 |
| `/gido:muse:append` | 학습 엔트리 추가 |
| `/gido:muse:claude` | MUSE 학습 결과 → Claude 스킬 연동 |
| `/gido:muse:inject-context` | MUSE 학습 컨텍스트를 세션에 주입 |

---

### `copula` — 지식 그래프

지식 축적 엔진 (specs·decisions·rules·code·patterns·experiments·bugs·metrics·concepts 통합 그래프).

> **CLI 전용**: `gido copula <action>` 형식. Claude Code 플러그인 커맨드 없음.

| 커맨드 | 설명 |
|--------|------|
| `gido copula search <query>` | 지식 검색 (`--type` 필터, `-n` 한도) |
| `gido copula health` | 그래프 건강 점수 (orphan, missing connections) |
| `gido copula stats` | 노드/엣지 통계 |
| `gido copula index` | 인덱싱 실행 (소스에서 그래프 재구축) |
| `gido copula gaps` | 갭 분석 (orphan 노드, 누락 연결) |
| `gido copula analysis` | 그래프 분석 (god 노드, 의외 연결, lint) |
| `gido copula export` | 그래프 내보내기 (Obsidian/JSON/HTML) |
| `gido copula diff` | 스냅샷 간 변경 사항 |
| `gido copula explain <node>` | 노드 및 관련 지식 설명 |

---

### `hooks` — 이벤트 훅

GIDO 이벤트 훅 (pre-commit, post-build, pre-push 등) 관리.

| 커맨드 | 설명 |
|--------|------|
| `/gido:hooks:list` | 등록된 훅 목록 |
| `/gido:hooks:register <id>` | 훅 신규 등록 |
| `/gido:hooks:remove <id>` | 훅 삭제 |
| `/gido:hooks:run <id>` | 훅 수동 실행 |

---

### `util` — 유틸리티

스펙 검색·목록·내보내기 보조 명령.

| 커맨드 | 설명 |
|--------|------|
| `/gido:util:search <keyword>` | 스펙 키워드 전문 검색 |
| `/gido:util:list [target]` | 스펙·매핑·템플릿 목록 |
| `/gido:util:export <spec>` | 스펙을 Markdown/JSON으로 내보내기 |

---

### `quality` — 품질 리포트

| 커맨드 | 설명 |
|--------|------|
| `/gido:quality:report` | 프로젝트 전체 품질 종합 리포트 (Markdown/HTML) |

---

### `tools` — 도구 탐색

| 커맨드 | 설명 |
|--------|------|
| `/gido:tools:list` | GIDO 사용 가능 도구·스킬·에이전트 전체 목록 |

---

### 단독 스킬 (namespace 없음)

namespace에 속하지 않는 진입점·교차 영역 스킬. `gido:init`만 루트 스킬로 유지되며 나머지는 커맨드 파일만 존재.

| 커맨드 | 설명 |
|--------|------|
| `/gido` | GIDO 루트 인덱스 (전체 카탈로그) |
| `/gido:init` | 새 스펙/프로젝트 생성 진입점 |
| `/gido:brainstorm <topic>` | 브레인스토밍 — 아이디어 → 설계 문서 (모든 도메인 공통) |
| `/gido:help` | 도움말 |
| `/gido:harness <request>` | 자연어 요청 진입점 → [harness namespace](#harness--워크플로우-라우터) 자동 라우팅 |

> **namespace로 이동된 항목**:
> - `/gido:tdd` → `/gido:code:tdd` ([code namespace](#code--코드-생성구현))
> - `/gido:debug` → `/gido:code:debug` ([code namespace](#code--코드-생성구현))
> - `/gido:progress` → `/gido:project:progress` ([project namespace](#project--프로젝트-관리))
> - `/gido:red-flags` → `/gido:check:red-flags` ([check namespace](#check--검증품질-검사))
>
> **루트 스킬 정리 (명령은 유지, AI 루트 스킬만 제거)**:
> - `/gido:spec` → `spec` namespace 사용 (`/gido:spec:new` 등)
> - `/gido:sponte` → `sponte` namespace 사용
> - `/gido:fix` → `/gido:code:fix`
> - `/gido:quality` → `/gido:check:quality` 또는 `/gido:quality:report`
> - `/gido:verify` → `/gido:check:gate` 또는 `/gido:analyze:gap`
> - `/gido:auto` / `/gido:flow` → `/gido:harness` (자연어 라우팅으로 통합)
> - `/gido:index` / `/gido:guide` → 제거 (내용은 `/gido` 루트 인덱스로 통합)

## 웹 대시보드

```bash
gido                      # 시작 (기본 포트 5555)
gido web start --port 3000  # 포트 지정
gido web stop             # 중지
```

REST API: `/api/specs`, `/api/fde/prototypes`, `/api/dashboard`, `/api/quality`, `/api/muse/`, `/api/hada/` 등

## 티어 아이콘

| 티어 | 아이콘 | 우선순위 |
|------|--------|----------|
| MVP | 🟢 | 1순위 (반드시 구현) |
| Core | 🔵 | 2순위 (첫 릴리스) |
| Product | 🟡 | 3순위 (향후 릴리스) |
| RFP | 🔴 | 4순위 (향후 고려) |

## CLI 명령어 (터미널)

```
gido spec new|edit|validate|list     # 스펙 관리
gido code create|fix|review|analyze   # 코드 관리
gido check compliance|quality|security|spec|gate  # 검사/검증
gido analyze gap|impact|diff|sync|reverse|mapping|learn  # 분석
gido util search|list|export               # 유틸리티
gido project init|implement|status|workflow|worktree|plan  # 프로젝트
gido muse init|analyze|suggest|list|read|write|append|claude|inject-context  # MUSE
gido sponte setup|run|strategy|status|query|report|resume  # Sponte
gido hooks list|register|remove|run        # Hooks
gido tools list|help|assistant|auto|flow|quality|red-flags  # 유틸리티
gido auth login|logout|status             # OAuth 인증
gido lex                                  # Lex enforcement
gido web start|stop                       # 웹 서버
gido markdown                            # Markdown 저장소 관리
```

## 프로젝트 구조

```
GIDO/
├── src/
│   ├── main.rs              # CLI 엔트리포인트 (clap derive)
│   ├── commands/            # 30+ 서브커맨드 핸들러
│   ├── analyzers/           # 코드 분석기
│   ├── compliance/          # AI 기본법 준수
│   ├── llm/                 # Claude/OpenAI/Gemini API
│   └── sponte/              # 자율 실험 루프 엔진
├── web/                     # React 19 + Vite 8 + Tailwind 4
└── .gido/
    ├── specs/               # 스펙 파일
    ├── config/              # constitution.toml
    └── data/                # 분석 결과
```

## 기술 스택

### Rust (CLI)

| 크레이트 | 용도 |
|---------|------|
| clap 4.5 | CLI 파서 |
| axum 0.8 | 웹 서버 |
| tokio | 비동기 런타임 |
| tree-sitter | 다중 언어 파싱 |
| syn | Rust AST 분석 |
| goblin | 바이너리 분석 |
| reqwest | LLM API 호출 |

### Web (프론트엔드)

| 패키지 | 용도 |
|--------|------|
| React 19 | UI 프레임워크 |
| Vite 8 | 빌드 도구 |
| Tailwind 4 | 스타일링 |
| React Router 7 | SPA 라우팅 |
| React Query | 서버 상태 관리 |
| Mermaid | 다이어그램 |

## 라이선스

MIT License - KLIC Engineering
