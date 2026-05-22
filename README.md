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

> **전체 설치 가이드**: [docs/INSTALL.md](docs/INSTALL.md)

**사전 요구사항**: Rust stable, Node.js 18+, Claude Code CLI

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

### KLIC Statusline 설정 (선택사항)

Rate Limit 추적과 KLIC Leaderboard를 statusline에 표시하려면
프로젝트 루트에 `.claude/settings.json` 파일을 생성:

```json
{
  "statusLine": {
    "type": "command",
    "command": "scripts/klic-statusline.sh"
  }
}
```

**표시되는 정보:**
- Model, Context, Rate Limits (5h/7d)
- 프로젝트 이름 + Git 브랜치
- 에이전트 이름, 세션 시간

> 자세한 내용은 [INSTALL.md 10장](docs/INSTALL.md#10-klic-statusline-설정-선택사항) 참조

## 빠른 시작

```bash
gido                      # 스펙 목록 (기본 동작)
gido web start            # 웹 대시보드 (http://localhost:5555)
gido spec new <name>      # 새 스펙 생성
gido code create <spec>   # 스펙에서 코드 생성 (TDD)
gido check quality <path> # 코드 품질 검사
```

## 빌드

```bash
cargo build --release                                              # Rust 바이너리
./scripts/build-and-install.sh --release                           # 빌드 + 전역 설치
cd web && bun run build && cd .. && cargo build --release          # 웹 변경 시 전체 빌드
```

## 도메인별 워크플로우

GIDO는 6개 도메인(IT/Software, 건설/인프라, 공공/행정, 금융, 제조, 의료)별로 다른 규제·아키텍처·품질 기준을 적용합니다.  
`/gido:spec:new` 첫 질문(Q2)에서 도메인을 선택하면 이후 흐름이 자동 조정됩니다.

---

### 표준 9단계 흐름 (모든 도메인 공통)

**원칙**: 아이디어(brainstorm) → 스펙(spec) → 구현(code) → 검증(check) → 출하(ship).
아이디어 없이 스펙을 쓸 수 없고, 스펙 없이 구현할 수 없습니다.

```
brainstorm → spec:new → spec:validate → code:create
          → analyze:gap → code:review → check:quality → check:gate → code:ship
```

| 단계 | 커맨드 | 설명 | 모든 도메인 필수 |
|------|--------|------|:---:|
| 1. 아이디어·설계 | `/gido:brainstorm <topic>` | 문제 정의 → 아키텍처 설계 문서 | ✅ |
| 2. 스펙 생성 | `/gido:spec:new <name>` | 설계 문서 기반 EARS 요구사항 생성 (인터랙티브 Q&A) | ✅ |
| 3. 스펙 검증 | `/gido:spec:validate` | EARS + RFC 2119 문법 검사 | ✅ |
| 4. 구현 | `/gido:code:create <spec>` | TDD RED-GREEN-REFACTOR | ✅ |
| 5. 갭 분석 | `/gido:analyze:gap <spec>` | 미구현 요구사항 확인 | ✅ |
| 6. 코드 리뷰 | `/gido:code:review` | 스펙 준수 기반 코드 리뷰 | ✅ |
| 7. 품질 검사 | `/gido:check:quality <path>` | 복잡도·중복·린트 | ✅ |
| 8. 품질 게이트 | `/gido:check:gate` | CI/CD 통과 기준 검사 | ✅ |
| 9. 출하 | `/gido:code:ship` | 버전범프 → CHANGELOG → PR | ✅ |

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
brainstorm → spec:new → spec:validate
  → check:compliance(스펙 단계)  ← 의료만의 특수 요건: 스펙 작성 직후 K-LAW_029 사전 점검
  → code:create → analyze:gap → code:review → check:quality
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
| `brainstorm` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `spec:new` | ✅ | ✅ | ✅ + Q11 | ✅ | ✅ | ✅ |
| `spec:validate` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `check:compliance` (스펙단계) | — | — | — | — | **✅ 사전** | — |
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

### 빠른 MVP 트랙 (크로스 도메인)

빠르게 PoC/MVP를 만들어야 할 때, **표준 9단계 중 다음 6단계는 절대 생략 불가**:

```
spec:interview --mode startup --tier mvp   ← brainstorm + spec:new 통합 (YC 스타일 Q&A)
  → spec:validate          ← 생략 시 EARS 문법 오류로 빌드 실패
  → code:create --tier mvp
  → analyze:gap            ← 생략 시 미구현 요구사항 모르고 ship
  → check:gate
  → code:ship
```

| 단계 | 표준 흐름 대비 |
|------|---------------|
| 통합됨 | `brainstorm` + `spec:new` → `spec:interview` (인터뷰 한 번에 처리) |
| 생략 가능 | `code:review`, `check:quality` |
| 생략 불가 | `spec:interview`, `spec:validate`, `analyze:gap`, `check:gate` |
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

## /gido 커맨드 레퍼런스

GIDO 커맨드는 14개 namespace로 구성됩니다. 전체 커맨드 목록과 설명은 **[docs/COMMANDS.md](docs/COMMANDS.md)** 참조.

| Namespace | 역할 | 커맨드 수 |
|-----------|------|:---:|
| [`spec`](docs/COMMANDS.md#spec--스펙-관리) | 스펙 CRUD·검증·인터뷰 | 9 |
| [`code`](docs/COMMANDS.md#code--코드-생성구현) | TDD·디버깅·리뷰·출하 | 7 |
| [`check`](docs/COMMANDS.md#check--검증품질-검사) | 품질·보안·규제·합리화 검사 | 6 |
| [`analyze`](docs/COMMANDS.md#analyze--코드--스펙-분석) | 갭·영향·매핑·리뷰 분석 | 8 |
| [`project`](docs/COMMANDS.md#project--프로젝트-관리) | 초기화·상태·진행률·워크트리 | 6 |
| [`harness`](docs/COMMANDS.md#harness--워크플로우-라우터) | 자연어 요청 → 트랙 자동 라우팅 | 8 |
| [`fde`](docs/COMMANDS.md#fde--프로토타이핑) | UI 프로토타입 생성·검증 | 6 |
| [`sponte`](docs/COMMANDS.md#sponte--자율-실험-루프) | 가설→실험→판정 자율 루프 | 7 |
| [`muse`](docs/COMMANDS.md#muse--자기-개선-엔진) | 코드 패턴 학습·스킬 자동 생성 | 10 |
| [`copula`](docs/COMMANDS.md#copula--지식-그래프) | 지식 그래프 검색·분석 (CLI 전용) | 9 |
| [`hooks`](docs/COMMANDS.md#hooks--이벤트-훅) | 이벤트 훅 등록·실행 | 4 |
| [`util`](docs/COMMANDS.md#util--유틸리티) | 검색·목록·내보내기 | 3 |
| [`quality`](docs/COMMANDS.md#quality--품질-리포트) | 통합 품질 리포트 | 1 |
| [`tools`](docs/COMMANDS.md#tools--도구-탐색) | 사용 가능 도구·스킬 목록 | 1 |
| [단독 스킬](docs/COMMANDS.md#단독-스킬-namespace-없음) | `/gido`, `/gido:brainstorm`, `/gido:harness` 등 | 5 |

> 워크플로우(표준 9단계, 도메인별 흐름)에서 자주 쓰는 커맨드는 위 [표준 9단계 흐름](#표준-9단계-흐름-모든-도메인-공통) 표에 인라인 표시되어 있습니다.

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
├── web/                     # React 19 + Vite 7 + Tailwind 4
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
| Vite 7 | 빌드 도구 |
| Tailwind 4 | 스타일링 |
| React Query | 서버 상태 관리 |
| Mermaid | 다이어그램 |

## 라이선스

MIT License - KLIC Engineering
