# GIDO CLI

```
                                        ╔█╗
   ██████╗  ██╗ ██████╗   ██████╗      ╔█ █╗
  ██╔════╝  ██║ ██╔══██╗ ██╔═══██╗    ╔██ ██╗
  ██║  ███╗ ██║ ██║  ██║ ██║   ██║   ║███ ███║
  ██║   ██║ ██║ ██║  ██║ ██║   ██║    ║██ ██║
  ╚██████╔╝ ██║ ██████╔╝ ╚██████╔╝  ╔████ ████╗
   ╚═════╝  ╚═╝ ╚═════╝   ╚═════╝   ╚═════════╝

  Spec-Driven Development CLI v0.1.0
```

EARS + RFC 2119 표기법을 사용한 명세 기반 개발 도구입니다.
**한국 AI 기본법 (2026-01-22 시행) 준수 검사 내장**

## 주요 기능

- **스펙 기반 개발**: EARS + RFC 2119 표기법으로 요구사항 정의
- **21가지 질문**: 비개발자도 쉽게 요구사항 도출
- **TDD 워크플로우**: 테스트 주도 개발 강제
- **Gap 분석**: 스펙 ↔ 코드 동기화율 자동 계산
- **자동 수정**: LLM 기반 스펙 자동 수정 (목표 매치율까지 반복)
- **웹 대시보드**: 스펙 시각화, 검증, Gap 분석 통합 UI
- **다중 언어 분석**: Python, TypeScript, JavaScript, Go, Java, Rust

## 설치

```bash
# 빌드
cargo build --release

# 빌드 후 전역 gido 자동 업데이트
./scripts/build-and-install.sh --release

# PATH에 추가 (선택)
sudo cp ./target/release/gido /usr/local/bin/   # Linux/macOS
```

### 웹 대시보드 빌드

웹 대시보드는 `include_dir!` 매크로로 바이너리에 컴파일 타임 임베드됩니다.

```bash
cd web && npm install && npm run build && cd ..
cargo build --release
```

## 핵심 명령어

### 스펙 관리

```bash
gido spec new user-auth              # 새 스펙 생성
gido spec new user-auth --questions  # 21가지 질문 모드
gido spec new user-auth --chobo      # 비개발자용 PDCA 스펙
gido spec validate                   # 모든 스펙 검증
gido spec validate --strict          # 엄격 모드
gido spec list                       # 스펙 목록
```

### Gap 분석 및 자동 수정

```bash
gido gap analyze user-auth           # Gap 분석
gido autofix status                  # 현재 매치율 확인
gido autofix fix --until 90          # 90%까지 자동 수정
gido autofix fix --evaluator ears    # EARS 형식만 검증
```

### 웹 대시보드

```bash
gido                                 # 웹 대시보드 시작 (기본)
gido web start                       # 포트 5555로 시작
gido web start --port 3000           # 포트 지정
```

### AI 기본법 준수 검사

```bash
gido compliance check input.txt      # 전체 준법성 검사
gido compliance pii input.txt        # 개인정보(PII) 검사
gido compliance deepfake             # 딥페이크 위험도 평가
gido compliance beginner             # 초보자용 5가지 질문
```

### 코드 분석

```bash
gido reverse scan                    # 코드→스펙 자동 추출
gido reverse scan src/ -v            # 상세 출력
gido impact spec user-auth           # 스펙 변경 영향 분석
gido impact file src/auth.rs         # 파일 변경 영향 분석
```

### HADA 3단계 검토 (인지적 사고)

스펙/코드 작성 후 HADA 인지적 사고 3단계 검토를 통해 품질을 보증합니다.

```bash
# Interactive 모드 (사용자 선택)
gido project hada review --spec <name>
gido project hada review --code <path>

# 단일 에이전트 실행
gido project hada think "과제"        # 4에이전트 순차 실행
gido project hada inverter "과제"     # 역전 사고 (리스크 식별)
gido project hada reducer "과제"      # 제1원리 (해결책 생성)
gido project hada moonshoter "과제"   # 10X 사고 (혁신적 대안)
gido project hada governor "과제"     # 원칙 관리 (점진적 대안)

# 결과 확인
cat .gido/data/hada/reviews/<name>-<timestamp>-<uuid>.json
```

**워크플로우:**
```
[Phase 1] [Phase 2] 병렬 → [Phase 3] 순차
    ↓            ↓             ↓
선택지 1개      선택지 2개      선택지 1개
    ↓            ↓             ↓
    └──────────┬───────────┘
              ↓
       총 5개 선택지 중 1개 선택
              ↓
       Paradox Guardrail (원칙별 LLM 검사)
              ↓
       PASS / NEEDS_REVIEW (최대 3회 재시도)
```

**에이전트 역할:**

| 에이전트 | 역할 | 선택지 생성 |
|----------|------|-------------|
| Inverter | 리스크 식별자 | ❌ (위험 목록만) |
| Reducer | 해결책 생성자 | ✅ 보수적 대안 |
| Moonshoter | 혁신 대안 생성자 | ✅ 혁신적 대안 |
| Governor | 원칙 검토자 | ✅ 점진적 대안 |
| Paradox | 종합 조율자 | ✅ 균형적 대안 |

## 스펙 형식

스펙은 `.gido/specs/{name}/` 디렉토리에 저장됩니다:

```
.gido/specs/{feature-name}/
├── requirements.md    # EARS + RFC 2119 요구사항
├── design.md          # 설계 문서
└── tasks.md           # 구현 태스크
```

### 요구사항 형식

```markdown
---
spec_id: "feature-name"
version: "1.0.0"
tier: "mvp|core|product|rfp"
status: "draft|review|approved|implemented"
---

🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 유효한 자격증명을 제출하면, 시스템은 JWT 토큰을 **MUST** 발급한다
```

**티어 진행**: 🟢 MVP → 🔵 Core → 🟡 Product → 🔴 RFP

**카테고리**: G-SFR(기능), G-DAR(데이터), G-SER(보안), G-PER(성능), G-TER(테스트)

## 웹 대시보드 기능

| 페이지 | 설명 |
|--------|------|
| 대시보드 | 프로젝트 전체 현황, 진행률 |
| 스펙 목록 | 모든 스펙 카드 뷰, 필터링 |
| 스펙 상세 | 요구사항/설계/작업 탭, PDF 내보내기 |
| Gap 분석 | 스펙 ↔ 코드 동기화 분석 |
| 품질 분석 | TRUST 5 품질 메트릭 |
| AI 준법성 | 한국 AI 기본법 준수 검사 |

## 프로젝트 구조

```
GIDO/
├── src/
│   ├── main.rs              # CLI 엔트리포인트 (clap derive)
│   ├── commands/            # 30+ 서브커맨드 핸들러
│   │   ├── spec/            # 스펙 CRUD
│   │   ├── web/             # Axum 웹서버 + REST API
│   │   ├── compliance/      # AI 기본법 준수
│   │   ├── amen/            # 스펙→코드 생성
│   │   └── reverse/         # 코드→스펙 추출
│   ├── analyzers/           # 코드 분석기
│   │   ├── treesitter.rs    # Python, TS, JS, Go, Java
│   │   ├── rust_analyzer.rs # Rust (syn 기반)
│   │   └── binary.rs        # ELF/PE/Mach-O (goblin)
│   ├── compliance/          # PII, 딥페이크, 편향성 필터
│   ├── auto_fix/            # LLM 기반 자동 수정
│   └── llm/                 # Claude/OpenAI/Gemini API
├── web/                     # React 19 + Vite 7 + Tailwind 4
│   ├── src/pages/           # 페이지 컴포넌트
│   ├── src/components/      # 공통 컴포넌트
│   └── dist/                # 빌드 출력 (Rust에 임베드)
└── .gido/
    ├── specs/               # 스펙 파일
    ├── config/              # constitution.toml
    └── data/                # 파싱된 JSON
```

## 아키텍처 정책 (2026-02)

### 1) Requirement ID 파싱 단일 규약

- Requirement ID는 `G-` 접두사 + 다중 세그먼트 + 숫자 시퀀스 형식을 사용합니다.
- 파서 일관성 대상:
  - `gido spec parse`
  - `gido analyze gap`
  - 웹 동기화 API (`/api/sync`)

### 2) 플러그인 소스 오브 트루스

- 권위 있는 원본 경로: `GIDO/marketplace/plugins/gido`
- 미러 경로: `.gido/plugins/gido` (설치/동기화 결과물)
- 드리프트 검사:

```bash
bash scripts/check-plugin-drift.sh
```

### 3) Service Status API 성격

- `/api/service-status`는 운영 헬스체크가 아닌 stub 메타데이터 API입니다.
- 외부 모니터링/운영판단 지표로 사용하지 않습니다.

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

## QMD Docker Service

MUSE는 QMD 하이브리드 검색을 위해 Docker 컨테이너를 사용합니다:

```bash
docker-compose up -d qmd
```

See docs/plans/2026-02-08-muse-phase0-foundation.md for details.
