
<!-- ARCHIFY-DIAGRAM:START -->
## 워크플로우

저장소 소스 구조를 조사해 [Archify](https://github.com/tt-a1i/archify) 스타일의 README-safe SVG로 정리했습니다.

![KLIC-SpecDriven 워크플로우](docs/arch/architecture.svg)

[인터랙티브 다이어그램 열기](docs/arch/architecture.html)
<!-- ARCHIFY-DIAGRAM:END -->

<div align="center">

```
                                        ╔█╗
   ██████╗  ██╗ ██████╗   ██████╗      ╔█ █╗
  ██╔════╝  ██║ ██╔══██╗ ██╔═══██╗    ╔██ ██╗
  ██║  ███╗ ██║ ██║  ██║ ██║   ██║   ║███ ███║
  ██║   ██║ ██║ ██║  ██║ ██║   ██║    ║██ ██║
  ╚██████╔╝ ██║ ██████╔╝ ╚██████╔╝  ╔████ ████╗
   ╚═════╝  ╚═╝ ╚═════╝   ╚═════╝   ╚═════════╝
```

# GIDO — Get It Done with Order

**Spec-Driven Development CLI for the regulated AI era**

EARS + RFC 2119 표기법 기반 스펙 주도 개발 도구
한국 AI 기본법(K-LAW, 2026-01-22 시행) · OWASP Top 10 · TDD 강제 내장

![Rust](https://img.shields.io/badge/built%20with-Rust-CE412B?logo=rust&logoColor=white)
![React](https://img.shields.io/badge/web-React%2019-61DAFB?logo=react&logoColor=white)
![Tailwind](https://img.shields.io/badge/css-Tailwind%204-38BDF8?logo=tailwindcss&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-green)
![K-LAW](https://img.shields.io/badge/K--LAW-compliant-blue)
![EARS](https://img.shields.io/badge/syntax-EARS%20%2B%20RFC%202119-orange)

[설치](#-설치) · [빠른 시작](#-빠른-시작) · [현재 상태](#-현재-상태) · [아키텍처](#-시스템-아키텍처) · [워크플로우](#-표준-9단계-워크플로우) · [웹 대시보드](#-웹-대시보드) · [커맨드](#-커맨드-인덱스)

</div>

---

## ✨ 왜 GIDO인가?

| | |
|---|---|
| **📜 스펙이 진리** | requirements.md에 없는 기능은 구현되지 않습니다. EARS + RFC 2119 표기법으로 모호함을 제거하고, 모든 코드는 G-SFR/G-PER/G-SER 등 카테고리화된 요구사항 ID와 매핑됩니다. |
| **🧪 TDD가 기본값** | K-TDD-001 헌법 규칙에 의해 프로덕션 코드 전에 실패하는 테스트가 먼저 작성됩니다. RED → GREEN → REFACTOR 사이클이 `code:create` 단계에서 강제됩니다. |
| **🛡️ 규제 내장** | 한국 AI 기본법(K-LAW) 30+ 조항, OWASP Top 10 보안, K-INV 7대 구조적 불변성을 `check:compliance`/`check:security`/`check:invariants`로 빌드 시 검증합니다. |
| **🤖 LLM 친화적** | Claude Code · OpenAI · Gemini SDK 호환. `/gido:*` 슬래시 커맨드 76개 + Harness 자연어 라우팅으로 LLM이 워크플로우 전체를 자율 수행합니다. |
| **🔬 자율 실험 루프** | Sponte 엔진이 가설(Ratio) → 구현(Corpus) → 판정(Veritas) 사이클을 NEVER-STOP으로 돌려 스펙·코드를 자율 개선합니다. |
| **🇰🇷 한국 시장 특화** | 전자정부 프레임워크 v5, KOSHA 안전, BIM IFC, 금융소비자보호법, 의료법 등 6대 도메인 규제를 도메인 분기로 자동 적용합니다. |

---

## 📐 시스템 아키텍처

```mermaid
graph TB
    User([👤 개발자]) -->|터미널| CLI[gido CLI<br/>Rust + clap]
    User -->|/gido:*| CC[Claude Code]
    CC -->|플러그인| Plugin[GIDO Plugin<br/>76 commands<br/>+ skills]
    Plugin -->|실행| CLI

    CLI --> Specs[(.gido/specs/<br/>EARS Markdown)]
    CLI --> Cons[(.gido/config/<br/>constitution.toml)]
    CLI --> Web[Web Dashboard<br/>Axum :5555]
    Web -->|REST| Specs
    Web -->|API| Browser[🌐 React 19<br/>Tailwind 4]

    CLI -->|API| LLM{LLM<br/>Provider}
    LLM --> Claude[Claude]
    LLM --> OpenAI[OpenAI]
    LLM --> Gemini[Gemini]

    CLI --> Sponte[Sponte Engine<br/>자율 실험 루프]
    CLI --> Muse[MUSE Engine<br/>패턴 학습]
    CLI --> Copula[(Copula Graph<br/>지식 그래프)]

    Sponte --> Memory[(memory.md<br/>학습 누적)]
    Muse --> Memory

    classDef user fill:#fef3c7,stroke:#d97706,color:#000
    classDef core fill:#dbeafe,stroke:#2563eb,color:#000
    classDef data fill:#fce7f3,stroke:#db2777,color:#000
    classDef ext fill:#dcfce7,stroke:#16a34a,color:#000
    class User,Browser user
    class CLI,Plugin,Web,Sponte,Muse core
    class Specs,Cons,Memory,Copula data
    class CC,Claude,OpenAI,Gemini ext
```

---

## 🚀 설치

> **전체 설치 가이드**: [docs/INSTALL.md](docs/INSTALL.md) (사전 요구사항, scope별 경로, 플랫폼별 주의사항, 업그레이드/제거 포함)

```bash
# 1. 소스 빌드 + 전역 설치
cd GIDO && ./scripts/build-and-install.sh --release

# 2. 프로젝트 초기화 (Claude Code 플러그인 연동 포함)
cd your-project
gido project init --scope project    # 프로젝트별 (.gido/)
# 또는
gido project init --scope global     # 사용자 전역 (~/.gido/)
```

설치 확인: `which gido` → `~/.cargo/bin/gido` 또는 `~/.gido/bin/gido`
Claude Code 연동 확인: `/gido:help`

---

## ⚡ 빠른 시작

```bash
gido web start --background     # 웹 대시보드 → http://localhost:5555
gido web status                 # 서버 상태 확인
gido spec new <name>            # 새 스펙 (인터랙티브 Q&A)
gido code create <spec>         # 스펙 기반 TDD 코드 생성
gido check quality <path>       # 코드 품질 검사
```

자연어로 시작하고 싶다면:
```bash
/gido:harness "인증 기능 추가"     # 9단계 자동 파이프라인
```

---

## 📍 현재 상태

> 기준: 2026-05-26, 로컬 대시보드 API(`http://127.0.0.1:5555/api/*`) 기준.

| 영역 | 현재 값 | 비고 |
|------|---------|------|
| 스펙 | 10개 | draft 10, approved 0 |
| 요구사항 | 583개 | 품질 대시보드 집계 |
| 품질 점수 | 67.4% | `/api/quality/dashboard` |
| 테스트 통과율 | 94.2% | 품질 게이트 KPI |
| 컴플라이언스 | 67.5% | AI 기본법/K-LAW 관점 집계 |
| 프로젝트 | 10개 | `/api/projects/metrics` |
| 엔진 | MUSE, Copula, FDE running / Sponte idle | `/api/engines/status` |

최근 반영된 구조:

- 웹 IA는 **Dashboard, Spec, Workflow, Web, Quality, Gate, AI Engines, Projects, Settings** 중심으로 정리되었습니다.
- `컴플라이언스`, `보안`, `갭 분석`, `영향 분석`, `동기화`는 사이드바 개별 메뉴가 아니라 **Quality 내부 탭**입니다.
- Quality 데이터는 수동 Sync 버튼으로 갱신하며, 대시보드/카테고리/영향도 API는 서버 캐시를 사용합니다.
- Copula 그래프는 웹 API에서 중복/저가치 노드를 정리한 투영 그래프를 제공합니다.

---

## 🔄 표준 9단계 워크플로우

**원칙**: 아이디어 → 스펙 → 구현 → 검증 → 출하.
아이디어 없이 스펙을 쓸 수 없고, 스펙 없이 구현할 수 없습니다.

```mermaid
flowchart LR
    A([💡 1. brainstorm<br/>아이디어·설계]) --> B([📝 2. spec:new<br/>EARS 생성])
    B --> C([✓ 3. spec:validate<br/>RFC 2119 검증])
    C --> D([🔨 4. code:create<br/>TDD RED-GREEN-REFACTOR])
    D --> E([🔍 5. analyze:gap<br/>미구현 확인])
    E --> F([👀 6. code:review<br/>스펙 준수])
    F --> G([📊 7. check:quality<br/>복잡도·중복·린트])
    G --> H([🚪 8. check:gate<br/>CI/CD 통과])
    H --> I([🚀 9. code:ship<br/>버전→PR])

    classDef ideate fill:#fef3c7,stroke:#d97706,color:#000
    classDef spec fill:#dbeafe,stroke:#2563eb,color:#000
    classDef impl fill:#dcfce7,stroke:#16a34a,color:#000
    classDef verify fill:#fce7f3,stroke:#db2777,color:#000
    classDef ship fill:#ede9fe,stroke:#7c3aed,color:#000
    class A ideate
    class B,C spec
    class D,E impl
    class F,G,H verify
    class I ship
```

| 단계 | 커맨드 | 설명 | 모든 도메인 필수 |
|------|--------|------|:---:|
| 1. 아이디어·설계 | `/gido:brainstorm <topic>` | 문제 정의 → 아키텍처 설계 문서 | ✅ |
| 2. 스펙 생성 | `/gido:spec:new <name>` | 설계 기반 EARS 요구사항 (인터랙티브 Q&A) | ✅ |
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

Harness는 요청을 분석하여 **Triage → Plan → Build → Verify → Review** 트랙으로 자동 라우팅합니다.

```bash
/gido:harness "인증 기능 추가"       # 신규 기능 자동 파이프라인
/gido:harness "로그인 버그 수정"      # 버그 수정 자동 파이프라인
/gido:harness "코드 품질 개선"        # 리팩터링 자동화
```

---

## 🗂️ 스펙 데이터 모델 (ERD)

```mermaid
erDiagram
    SPEC ||--o{ REQUIREMENT : contains
    SPEC ||--o{ MAPPING : tracks
    SPEC ||--|| TIER : "target"
    REQUIREMENT ||--|| CATEGORY : belongs-to
    REQUIREMENT ||--|| RFC2119 : uses
    MAPPING }o--|| CODE_FILE : links
    MAPPING }o--|| TEST_FILE : verified-by
    SPEC ||--o{ CONSTITUTION_CHECK : "must-pass"

    SPEC {
        string spec_id PK "user-auth"
        string version "1.0.0"
        enum tier "mvp|core|product|rfp"
        enum status "draft|review|approved|implemented"
        string domain "IT|건설|공공|금융|의료|제조"
        date created_at
    }
    REQUIREMENT {
        string id PK "G-SFR-AUTH-001"
        string ears_pattern "WHEN x THEN system MUST y"
        enum priority "MUST|SHOULD|MAY"
        text description
        string category_prefix FK
    }
    TIER {
        string name PK "mvp"
        int order "1"
        string icon "🟢"
        string when "PoC, MVP 단계"
    }
    CATEGORY {
        string prefix PK "G-SFR"
        string name "Functional Requirement"
        string area "기능|성능|보안|품질|관리"
    }
    RFC2119 {
        string keyword PK "MUST"
        string semantics "절대 필수"
    }
    MAPPING {
        string spec_id FK
        string requirement_id FK
        string code_path "src/auth/jwt.rs"
        string symbol "issue_token"
        string commit_hash
    }
    CODE_FILE {
        string path PK
        string language "Rust|TS|Python"
        int loc
    }
    TEST_FILE {
        string path PK
        string framework "cargo test|vitest"
        bool passing
    }
    CONSTITUTION_CHECK {
        string rule_id PK "K-TDD-001"
        enum severity "CRITICAL|HIGH|MEDIUM"
        enum result "pass|fail|warn"
    }
```

### 요구사항 ID 체계

| 영역 | 접두사 | 카테고리 | 예시 |
|------|--------|----------|------|
| **기능·아키텍처** | `G-SFR` / `G-ECR` / `G-DAR` / `G-SIR` | 기능 / 시스템 / 데이터 / 인터페이스 | `G-SFR-AUTH-001` |
| **비기능·품질** | `G-PER` / `G-SER` / `G-QUR` / `G-STR` / `G-COR` | 성능 / 보안 / 품질 / 표준 / 제약 | `G-SER-AUTH-001` |
| **관리·지원** | `G-TER` / `G-PMR` / `G-PSR` | 테스트 / 관리 / 지원 | `G-TER-AUTH-001` |
| **특수 목적** | `G-COR-CONST` / `G-SNR-*` / `G-UIR` / `G-BIR-API` | 헌법 / 시스템NFR / UI / API | `G-COR-CONST-001` |

### 티어 시스템

| 티어 | 아이콘 | 우선순위 | 설명 |
|------|--------|----------|------|
| MVP | 🟢 | 1순위 | 반드시 구현 (PoC, 데모) |
| Core | 🔵 | 2순위 | 첫 릴리스 필수 |
| Product | 🟡 | 3순위 | 향후 릴리스 |
| RFP | 🔴 | 4순위 | 향후 고려 (제안서) |

---

## 🌐 도메인별 워크플로우

GIDO는 6개 도메인별로 다른 규제·아키텍처·품질 기준을 적용합니다.
`/gido:spec:new` 첫 질문(Q2)에서 도메인을 선택하면 이후 흐름이 자동 조정됩니다.

```mermaid
flowchart TD
    Start([프로젝트 시작]) --> Q{도메인은?}
    Q -->|IT/Software| IT[표준 9단계<br/>+ check:security 권장]
    Q -->|건설/인프라| Const[표준 9단계<br/>+ KOSHA 안전<br/>+ BIM IFC]
    Q -->|공공/행정| Gov[표준 9단계<br/>+ 전자정부 v5 필수<br/>+ check:security 필수<br/>+ check:compliance 필수]
    Q -->|금융| Fin[표준 9단계<br/>+ check:security 필수<br/>+ check:compliance 필수<br/>+ 트랜잭션 원자성]
    Q -->|의료| Med[표준 9단계<br/>+ check:compliance 사전 ⚠️<br/>+ check:security 필수<br/>+ check:compliance 사후 필수<br/>+ RBAC + 감사로그]
    Q -->|제조| Mfg[표준 9단계<br/>+ check:security 권장<br/>+ G-PER-RT 실시간<br/>+ MQTT/OPC-UA]

    classDef domain fill:#e0e7ff,stroke:#4f46e5,color:#000
    class IT,Const,Gov,Fin,Med,Mfg domain
```

> **모든 스펙 필수 항목**: K-SPEC-004 헌법 준수 — 모든 스펙은 `G-COR-CONST` 카테고리에 헌법 준수 요구사항을 포함해야 합니다.

### IT/Software (일반)

**적용**: 스타트업, SaaS, 내부 도구, API 서비스
**핵심 차이점**: 기술 스택 자유 선택, 일반적인 정보통신망법·저작권법

### 건설/인프라

**적용**: 건설 PM, BIM, 안전 관리, 현장 모니터링, 시설물 관리

| 항목 | 설정 |
|------|------|
| 인터페이스 | 현장 ↔ 사무소 오프라인 동기화 (`G-SIR-OFFLINE-*`) |
| 안전 | KOSHA 안전관리 요구사항 (`G-COR-SAFETY-*`) |
| 표준 | BIM IFC 표준 준수 (`G-STR-BIM-*`) |
| 규제 | 산업안전보건법, 건설기술 진흥법 |

### 공공/행정

**적용**: 공공기관, 국책기관, 지자체, 공단, 정부24 연계 시스템

| 항목 | 설정 |
|------|------|
| 기술 스택 | 전자정부 프레임워크 v5 (Spring Boot 3 + JDK 17) ⭐ 필수 |
| 아키텍처 | MSA 또는 모듈러 모놀리식 |
| DB | PostgreSQL (Oracle 허용) |
| 보안 | 내부망/외부망 분리 여부 (Q13) 반드시 결정 |
| AI 준수 | K-LAW 검사 (`/gido:check:compliance`) 필수 |
| 규제 | 개인정보보호법, 전자정부법 |

```bash
/gido:spec:new g2c-portal
# Q2 → 공공/행정
# Q8 → 전자정부 프레임워크 v5 ← 자동 제안
# Q11 → Yes (전자정부 v5 적용) ← 공공 도메인에서 반드시 질문
# Q13 → Yes (내부망/외부망 분리)
```

### 금융

**적용**: 핀테크, 은행 API, 보험, 결제 시스템

| 항목 | 설정 |
|------|------|
| 보안 레벨 | `check:security` 강화 (계좌/카드번호 탐지) |
| PII 방지 | K-LAW_024, K-LAW_025 (계좌·카드번호 입력 절대 금지) |
| 트랜잭션 | 원자성 보장 요구사항 필수 (`G-SFR-TXN-*`) |
| 규제 | 금융소비자보호법, 전자금융거래법 |

> 구현 시 `code:create` 단계에서 트랜잭션 불변식(원자성·일관성) 테스트를 우선 작성.

### 의료

**적용**: EMR, 병원 정보 시스템, 헬스케어 앱, 의료기기 소프트웨어

| 항목 | 설정 |
|------|------|
| PII 최고 등급 | K-LAW_029 (건강정보 ABSOLUTE 금지) |
| 접근 제어 | RBAC 필수 (의사/간호사/환자 역할 분리) |
| 감사 로그 | 모든 의료정보 조회 로그 `G-SER-AUDIT-*` 필수 |
| 규제 | 의료법, 개인정보보호법, 의료기기법 |

> **`check:compliance` 두 번 실행은 의도된 설계**: 의료 도메인은 K-LAW_029(건강정보 ABSOLUTE) 위반 시 복구 불가하므로, 스펙 단계와 출하 직전 양쪽에서 사전·사후 검증.

### 제조

**적용**: 스마트 팩토리, IoT 센서, MES, 설비 모니터링

| 항목 | 설정 |
|------|------|
| 성능 요구사항 | `G-PER-RT-*` (실시간 응답 < 100ms) 필수 |
| 신뢰성 | `G-SNR-REL-*` (99.9%+ 가용성) |
| 프로토콜 | MQTT, OPC-UA, Modbus 인터페이스 스펙 (`G-SIR-*`) |
| 스택 | Rust/Go (엣지), Python (데이터 분석) |

### 도메인별 핵심 커맨드 비교

| 단계 | IT | 건설 | 공공 | 금융 | 의료 | 제조 |
|---|:---:|:---:|:---:|:---:|:---:|:---:|
| `brainstorm` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `spec:new` | ✅ | ✅ | ✅ +Q11 | ✅ | ✅ | ✅ |
| `spec:validate` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `check:compliance` (사전) | — | — | — | — | **✅** | — |
| `code:create` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `analyze:gap` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `code:review` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `check:quality` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅+성능 |
| `check:security` | 권장 | 권장 | **필수** | **필수** | **필수** | 권장 |
| `check:compliance` (사후) | 선택 | 선택 | **필수** | **필수** | **필수** | 선택 |
| `check:gate` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `code:ship` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |

### 빠른 MVP 트랙 (크로스 도메인)

PoC/MVP 단계에서는 다음 6단계만:

```
spec:interview --mode startup --tier mvp   ← brainstorm + spec:new 통합
  → spec:validate
  → code:create --tier mvp
  → analyze:gap
  → check:gate
  → code:ship
```

> **주의**: 의료·금융 도메인은 MVP라도 `check:compliance` 생략 불가 (규제 위반).

### FDE 프로토타이핑 (UI 먼저)

스펙 없이 UI 프로토타입 먼저 만들고 역으로 스펙 생성:

```
fde:brainstorm → fde:generate → fde:verify → fde:serve
  → analyze:reverse → spec:validate → code:create
```

### 레거시 코드 스펙화

기존 코드에서 스펙 추출:

```
analyze:reverse <path> → spec:validate → spec:edit
  → analyze:gap → analyze:sync → code:create
```

---

## 🆚 vs 다른 도구

| | **GIDO** | Cursor / Copilot | Aider | GitHub Spec-Kit |
|---|:---:|:---:|:---:|:---:|
| 스펙 우선 (EARS+RFC 2119) | ✅ | ❌ | ❌ | 부분 |
| TDD 강제 (헌법 K-TDD) | ✅ | ❌ | ❌ | ❌ |
| 한국 AI 기본법 검사 | ✅ | ❌ | ❌ | ❌ |
| 도메인 특화 (공공/금융/의료) | ✅ 6종 | ❌ | ❌ | ❌ |
| 구조적 불변성 검증 (K-INV) | ✅ | ❌ | ❌ | ❌ |
| 자율 실험 루프 (Sponte) | ✅ | ❌ | ❌ | ❌ |
| 패턴 학습 (MUSE) | ✅ | 부분 | ❌ | ❌ |
| 지식 그래프 (Copula) | ✅ | ❌ | ❌ | ❌ |
| 웹 대시보드 | ✅ | ❌ | ❌ | 부분 |
| 코드 → 스펙 역추출 | ✅ | ❌ | ❌ | ❌ |
| 자연어 → 9단계 자동화 | ✅ Harness | 부분 | 부분 | ❌ |
| LLM 멀티 프로바이더 | ✅ Claude·GPT·Gemini | Claude·GPT | 다수 | Claude |
| 라이선스 | MIT | 상용 | Apache | MIT |

---

## 📚 커맨드 인덱스

GIDO는 14개 namespace · 76개 커맨드로 구성됩니다. 전체 카탈로그는 **[docs/COMMANDS.md](docs/COMMANDS.md)** 참조.

| Namespace | 역할 | 커맨드 수 |
|-----------|------|:---:|
| [`spec`](docs/spec/README.md) | 스펙 CRUD·검증·인터뷰 | 9 |
| [`code`](docs/code/README.md) | TDD·디버깅·리뷰·출하 | 8 |
| [`check`](docs/check/README.md) | 품질·보안·규제·합리화 검사 | 6 |
| [`analyze`](docs/analyze/README.md) | 갭·영향·매핑·리뷰 분석 | 8 |
| [`project`](docs/project/README.md) | 초기화·상태·진행률·워크트리 | 6 |
| [`harness`](docs/harness/README.md) | 자연어 요청 → 트랙 자동 라우팅 | 7 |
| [`fde`](docs/fde/README.md) | UI 프로토타입 생성·검증 | 6 |
| [`sponte`](docs/sponte/README.md) | 가설→실험→판정 자율 루프 | 7 |
| [`muse`](docs/muse/README.md) | 코드 패턴 학습·스킬 자동 생성 | 10 |
| [`copula`](docs/copula/README.md) | 지식 그래프 검색·분석 (CLI 전용) | 9 |
| [`hooks`](docs/hooks/README.md) | 이벤트 훅 등록·실행 | 4 |
| [`util`](docs/util/README.md) | 검색·목록·내보내기 | 3 |
| [`quality`](docs/quality/README.md) | 통합 품질 리포트 | 1 |
| [`tools`](docs/tools/README.md) | 사용 가능 도구·스킬 목록 | 1 |
| [단독 스킬](docs/COMMANDS.md#단독-스킬-namespace-없음) | `/gido`, `/gido:brainstorm`, `/gido:harness` 등 | 5 |

각 namespace README에는 커맨드별 **인자 표**, **실행 예시**, **연관 커맨드**, **워크플로우 체인**이 포함됩니다.

---

## 🖥️ 웹 대시보드

```bash
gido web start                         # 포그라운드 실행, 기본 http://127.0.0.1:5555
gido web start --background            # 백그라운드 실행
gido web start --port 3000 --open      # 포트 지정 + 브라우저 열기
gido web status                        # PID/URL 확인
gido web stop                          # 중지
```

웹 대시보드는 Rust Axum 서버가 React SPA를 정적 파일로 내장해 제공합니다. 웹 프론트엔드를 수정한 뒤에는 `cd GIDO/web && bun run build` 후 `cd .. && cargo build`를 다시 실행해야 새 번들이 바이너리에 포함됩니다.

### 현재 화면 구조

| 화면 | 경로 | 내용 |
|------|------|------|
| Dashboard | `/` | KPI, 워크플로우 스트립, 최근 스펙, 엔진 상태 |
| Spec | `/specs`, `/specs/:id` | 스펙 목록, 품질/요구사항 요약, 상세 진입 |
| Workflow | `/workflow`, `/workflow/:stage` | 9단계 파이프라인, 코드 생성/리뷰/게이트 패널 |
| Web | `/web-analysis` | IA, 화면, WCAG, 디자인 시스템, 이슈, 반응형, 리포트 |
| Quality | `/quality` | 품질, 컴플라이언스, 보안, 갭 분석, 영향 분석, 동기화 탭 |
| Gate | `/workflow/gate-check` | 품질 게이트 대상 스펙과 위반 요약 |
| AI Engines | `/engines/:engine` | Sponte, MUSE, Copula, FDE 상태와 세부 패널 |
| Copula | `/engines/copula` | 지식 그래프 시각화, 검색, 클러스터/갭 분석 |
| Projects | `/projects`, `/projects/:id` | 프로젝트 포트폴리오, 타임라인, 가이드 |
| Settings | `/settings` | 시스템 상태, 환경, 엔진 설정 |

### 주요 API

| 영역 | 대표 API |
|------|----------|
| Dashboard/KPI | `/api/dashboard`, `/api/kpi`, `/api/specs/metrics`, `/api/projects/metrics` |
| Specs/Workflow | `/api/specs`, `/api/workflow/pipeline`, `/api/workflow/trigger` |
| Quality | `/api/quality/dashboard`, `/api/quality/by-category`, `/api/quality/sync`, `/api/quality/gate` |
| Analysis | `/api/gap`, `/api/impact/{id}`, `/api/sync`, `/api/diff/{id}` |
| Web Analysis | `/api/web-analysis/status`, `/api/web-analysis/*` |
| Engines | `/api/engines/status`, `/api/muse/*`, `/api/copula/*` |
| Projects | `/api/projects/list`, `/api/projects/metrics`, `/api/projects/*` |

자세한 웹 문서는 [docs/WEB_DASHBOARD.md](docs/WEB_DASHBOARD.md)와 [GIDO/web/README.md](GIDO/web/README.md)를 참조하세요.

---

## 🧱 프로젝트 구조

```
KLIC-SpecDriven/
├── GIDO/                          # GIDO CLI 소스 (Rust + React)
│   ├── src/
│   │   ├── main.rs                # CLI 엔트리포인트 (clap derive)
│   │   ├── gido_paths.rs          # .gido 경로 중앙 관리
│   │   ├── commands/              # 30+ 서브커맨드 핸들러
│   │   ├── analyzers/             # 코드 분석기 (TRUST+, treesitter, syn)
│   │   ├── compliance/            # AI 기본법(K-LAW) 준수 검사
│   │   ├── llm/                   # Claude/OpenAI/Gemini API
│   │   ├── sponte/                # 자율 실험 루프 엔진 (18 모듈)
│   │   ├── muse/                  # 패턴 학습 엔진
│   │   └── lacuna/                # 메타-분석 엔진
│   ├── web/                       # React 19 + Vite 8 + Tailwind 4
│   ├── marketplace/plugins/gido/  # 플러그인 원본 (commands/, skills/)
│   └── scripts/                   # build, gen-namespace-docs.py 등
├── docs/                          # 외부 공개 문서
│   ├── INSTALL.md                 # 설치 가이드
│   ├── COMMANDS.md                # 커맨드 인덱스
│   ├── <namespace>/README.md      # namespace별 상세 (자동 생성)
│   └── plans-archive/             # 과거 설계 문서 아카이브
└── .gido/                         # 프로젝트 GIDO 상태
    ├── specs/                     # 스펙 파일
    ├── config/                    # constitution.toml
    ├── plugins/gido/              # 설치된 플러그인 미러
    └── muse|sponte|copula/        # 엔진별 데이터
```

---

## 🛠️ 기술 스택

| 영역 | 핵심 라이브러리 |
|------|----------------|
| **CLI (Rust)** | clap 4.5 · tokio · axum 0.8 · reqwest · tree-sitter · syn · goblin |
| **Web (Frontend)** | React 19 · Vite 8 · Tailwind 4 · React Router 7 · React Query · Mermaid · D3 · Cytoscape · ReactFlow |
| **LLM Providers** | Claude (anthropic-sdk) · OpenAI (openai) · Gemini (genai) |
| **저장** | Markdown (스펙) · TOML (헌법) · 그래프 DB (Copula) · 이진 (MUSE knowledge.muse) |
| **테스트** | cargo test · vitest · playwright |

---

## 🧭 더 알아보기

- **[docs/INSTALL.md](docs/INSTALL.md)** — 사전 요구사항, scope, 플랫폼별 주의사항
- **[docs/COMMANDS.md](docs/COMMANDS.md)** — 14개 namespace 전체 커맨드 인덱스
- **[docs/WEB_DASHBOARD.md](docs/WEB_DASHBOARD.md)** — 웹 IA, 라우트, API, 캐시, 운영 절차
- **[GIDO/web/README.md](GIDO/web/README.md)** — 프론트엔드 개발/테스트/빌드 가이드
- **[docs/spec/README.md](docs/spec/README.md)** 외 13개 — namespace별 인자·예시·워크플로우
- **[CLAUDE.md](CLAUDE.md)** — Claude Code 작업 시 프로젝트 가이드
- **[.gido/plugins/gido/rules/](.gido/plugins/gido/rules/)** — 헌법 (TDD, K-LAW, K-INV, AI 행동 규칙)

---

## 📄 라이선스

MIT License — KLIC Engineering

<div align="center">

— *Get It Done with Order* —

</div>
