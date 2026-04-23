# GIDO vs superpowers 비교 분석

> 2026-03-23 | Astra 에이전트 분석 + MUSE 심층 보완

## 1. 핵심 정체성 차이

| 차원 | superpowers 5.0.4 | GIDO 0.3.x |
|------|-------------------|------------|
| **레이어** | 세션 내 AI 행동 교정 프로토콜 | 도메인 특화 멀티-에이전트 시스템 |
| **스킬 수** | 14개 범용 스킬 | 27개 스킬 + 24개 명령 + 13개 에이전트 |
| **자율성** | 없음 (인간 주도) | Sponte 자율 실험 루프 |
| **의사결정** | 단일 AI + 인간 승인 | HADA 5에이전트 다각화 |
| **도메인** | 범용 소프트웨어 개발 | 스펙 주도 개발 + FDE 프로토타이핑 |
| **법적 컴플라이언스** | 없음 | 한국 AI 기본법(K-LAW) 내장 |

## 2. 철학과 접근 방식

### superpowers: "Process Enforcement via Iron Laws"

- `HARD-GATE` / `Iron Law` / `MANDATORY. Never skip` 구문 중심
- 언어 모델의 기본 편향(지름길 선택, 검증 생략, 즉시 코딩)을 강제 차단
- 단일 세션 내 동작하는 **인지 프로토콜**
- 스킬 간 체인이 선형이고 명확 (brainstorming → writing-plans → executing-plans)

### GIDO: "Spec-Driven Domain Authority"

- EARS + RFC 2119 표기법으로 요구사항 형식화
- HADA 파이프라인(Contra, Astra, Lex, Radix, Summa)으로 의사결정 다각화
- Sponte로 자율 실험 루프 실행
- Claude Code 세션을 **런타임 환경으로 사용하는 멀티-에이전트 시스템**

## 3. 기능 중복 6개 영역

| 기능 | superpowers | GIDO | 실질적 차이 |
|------|-------------|------|-------------|
| **브레인스토밍** | 1:1 대화 → 설계 문서 → writing-plans 호출 | triage → domain-guide → architect 3에이전트 파이프라인 | superpowers 범용, GIDO는 FDE 특화. Gate 1~4 단계별 승인 |
| **TDD** | Iron Law 중심, TypeScript 예제, 언어 무관 원칙 | 동일 Iron Law + Rust 예제 + `gido spec → gido code:create` 연결 | GIDO:TDD는 superpowers:TDD의 Rust 특화 파생 |
| **플래닝** | 파일 구조 매핑 + 바이트 단위 태스크 + plan-document-reviewer 루프 | 티어(MVP/Core/Product/RFP)별 구현 계획 | superpowers는 파일 수준, GIDO는 요구사항 티어 기반 |
| **검증** | "증거 없이 완료 주장 = 거짓말" Iron Law | BRIEF 충족 6개 체크리스트 (FDE 특화) | superpowers 일반 완료 검증, GIDO FDE 품질 검증 |
| **병렬 에이전트** | 독립 도메인 병렬 디스패치 프로토콜 | HADA: Contra+Radix → Astra+Lex → Summa | superpowers는 효율 병렬화, GIDO는 의사결정 다각화 |
| **디버깅** | 4단계 루트 원인 조사 | git diff 근본 원인 추적 원칙 | 접근 유사, GIDO는 Rust 프로젝트 특화 |

## 4. 각 시스템의 고유 강점

### superpowers만의 고유 강점

1. **using-superpowers**: 세션 시작 시 "1% 가능성에도 스킬 호출" 메타-스킬
2. **subagent-driven-development**: 태스크별 fresh 서브에이전트 + 2단계 리뷰
3. **executing-plans**: 인간-루프 체크포인트 포함 배치 실행
4. **receiving/requesting-code-review**: 코드 리뷰 수수신 프로토콜
5. **using-git-worktrees**: 병렬 개발을 위한 git worktree 활용
6. **finishing-a-development-branch**: 브랜치 완료 → merge/PR 옵션
7. **writing-skills**: 새 스킬 작성 메타-스킬 (자기 확장)

### GIDO만의 고유 강점

1. **HADA 5에이전트 의사결정**: Contra(악마의 변호인) + Radix(보수) + Astra(혁신) + Lex(원칙) + Summa(통합)
2. **Sponte 자율 실험 루프**: KEEP/DISCARD/CRASH 판정, mem.md Belief Update, 진동 감지
3. **FDE 파이프라인**: brainstorm → generate → serve → verify → export
4. **EARS + RFC 2119 요구사항 형식화**: 구조화된 스펙 표준
5. **K-LAW 한국 AI 기본법 준수**: 법적 컴플라이언스 자동 검사
6. **스펙-코드 매핑 추적**: 어느 코드가 어느 요구사항을 구현하는지 추적
7. **MUSE 자기 개선 엔진**: Rust 네이티브 패턴 학습 시스템

## 5. 자기 학습 시스템 3종 비교 (MUSE 심층)

### 비교표

| 차원 | GIDO MUSE | everything-claude-code v2 | superpowers |
|------|-----------|--------------------------|-------------|
| **철학** | Homunculus (인공 소생물) | Instinct-based learning | 수동 관리 |
| **관찰** | 코드베이스 분석 (GSP/Jaccard) | Hook 100% 캡처 (실시간) | 없음 |
| **학습 단위** | Instinct (38개 보유) | Instinct (atomic, confidence) | 없음 |
| **분류** | 25가지 카테고리 자동 | domain 태깅 | 없음 |
| **진화 임계값** | 500회 + 95% 신뢰도 (엄격) | 3회 → instinct, 0.7+ → 자동 | 없음 |
| **진화 결과** | 1개 스킬 진화 성공 | command/skill/agent 3종 | 사용자 직접 작성 |
| **저장소** | `.gido/muse/` (JSONL) | `~/.claude/homunculus/` | 없음 |
| **구현** | Rust 28개 파일, 4개 서브모듈 | 순수 스킬 프롬프트 | 없음 |

### MUSE 아키텍처

```
.gido/muse/
├── SOUL.md              # 프로젝트 정체성 (비전, 원칙, 기술 스택)
├── HEARTBEAT.md         # 활동 로그 및 통계
├── memory.md            # 학습 요약
├── instincts.jsonl      # 본능 저장소 (38개)
├── observations.jsonl   # 관찰 이벤트 (681KB)
├── patterns.jsonl       # 추출된 패턴
├── suggestions.jsonl    # 생성된 제안
├── errordb.jsonl        # 에러 DB
├── proposals.jsonl      # 진화 제안
├── skills/              # 진화된 스킬 (현재 1개)
├── rules/               # 생성된 규칙
└── hooks/               # 생성된 훅
```

### MUSE 진화 파이프라인

```
1. 관찰 (Observation)
   └─ 코드 변경 감지 → observations.jsonl

2. 분석 (AnalysisEngine)
   └─ GSP/Jaccard 알고리즘 → patterns.jsonl

3. 클러스터링 (InstinctClusterer)
   └─ 25가지 카테고리 자동 분류 → instincts.jsonl

4. 제안 생성 (GeneratorEngine)
   ├─ SkillGenerator     (SKILL.md, 80%+)
   ├─ RuleGenerator      (TOML 규칙, 85%+)
   ├─ HookGenerator      (JSON 훅, 75%+)
   └─ SpecDeficiencyGenerator (Lacuna 연동)

5. 진화 (EvolutionGenerator)
   └─ 500+ 발생 AND 95%+ 신뢰도 → 스킬 승격

6. 피드백 (Feedback Loop)
   └─ 사용자 수락/거부 → 신뢰도 업데이트
```

### MUSE 현재 상태

| 항목 | 수치 |
|------|------|
| 보유 본능 | 38개 |
| 진화된 스킬 | 1개 (`muse:skill:gido-paths`, 627회/98%) |
| 삭제된 스킬 | 13개 (임계값 미달) |
| 관찰 데이터 | 681KB |
| 구현 Phase | 10/11 완료 |
| 테스트 파일 | 34개 |

### MUSE 고유 강점

1. **Rust 네이티브 엔진**: 프롬프트가 아닌 바이너리로 패턴 분석
2. **6-Layer 컨텍스트 시스템**: 계층적 컨텍스트 관리
3. **MCP 서버 프로토콜**: 외부 AI 도구 연동
4. **ErrorDB**: 에러 패턴 자동 분류/해결
5. **SpecDeficiencyGenerator**: 스펙 부족 자동 감지 (Lacuna 연동)
6. **SOUL.md**: 프로젝트 정체성 정의

### MUSE 한계

- 진화 임계값(500회/95%)이 높아서 실질 진화가 드묾
- `tailwind_dark_mode`(1127회/97%), `derive_macro`(719회/97%) 등 임계값 충족 본능도 미진화
- 진화 파이프라인 자동 트리거 보강 필요

### "엄격함 vs 민첩함" 스펙트럼

```
superpowers          everything-claude-code v2       GIDO MUSE
(수동 관리)          (민첩한 학습자)                  (과학자)
   |                        |                           |
   |   3회 관찰 → instinct  |   500회 + 95% → 스킬     |
   |   0.7+ → 자동 적용     |   Rust 네이티브 분석      |
   |   Haiku 백그라운드      |   GSP/Jaccard 알고리즘   |
   ◄────────────────────────►────────────────────────────►
  수동                     민첩                        엄격
```

## 6. 10X 혁신 제안 (Moonshot)

### Option 1: Spec-Native Skill Orchestration

superpowers:brainstorming의 Gate 4(최종 승인) 직전에 HADA 5관점 분석을 자동 삽입. 설계 단계에서 아키텍처 문제를 Shift-Left.

- superpowers의 선형 체인에 GIDO의 다각화를 삽입
- "HADA 검토 완료: 리스크 2건, 혁신 기회 1건" 요약 제공
- writing-plans 태스크 = GIDO EARS 요구사항 ID 자동 매핑

### Option 2: Sponte as Universal Optimizer

Sponte의 자율 실험 루프를 superpowers 스킬 자체에 적용. "스킬 RLHF".

- 스킬 문서를 Sponte의 수정 대상으로 설정
- eval 계층에 "스킬 사용 성공률" 메트릭 정의
- Corpus가 SKILL.md 수정, Veritas가 KEEP/DISCARD 판정
- MUSE + Sponte 결합: MUSE가 패턴 학습 → Sponte가 자율 검증

### Option 3: MUSE-everything-claude-code 통합

MUSE의 Rust 네이티브 분석력 + everything-claude-code의 민첩한 학습을 결합.

- everything-claude-code의 Hook 100% 캡처를 MUSE의 GSP 엔진으로 분석
- MUSE의 엄격한 임계값을 everything-claude-code의 단계적 신뢰도로 보완
- 결과: 빠르게 배우고(3회 → instinct) + 엄격하게 진화(500회 → 검증된 스킬)

## 7. 결론

두 시스템은 경쟁이 아닌 **보완 관계**:

- **superpowers** = 개발 행동의 철학적 기반 (범용 프로세스 강제)
- **GIDO** = 그 위에서 동작하는 도메인 전문가 (스펙 주도 + 자율 실험)
- **MUSE** = GIDO의 자기 개선 엔진 (Rust 네이티브 패턴 학습)

통합 방향: superpowers의 선형 체인에 GIDO의 다각화(HADA)와 자율성(Sponte)을 접목하고, MUSE가 전체 시스템을 자동으로 학습/개선하는 피드백 루프를 구성하는 것이 10X 도약의 핵심.

---

## 8. 4자 비교: GIDO vs gstack vs superpowers vs ECC

> 2026-04-23 | gstack (Garry Tan), superpowers (Jesse Vincent), everything-claude-code (Affaan Mustafa) 포함 4자 비교

### 8.1 핵심 정체성

| 차원 | GIDO | gstack | superpowers | ECC |
|------|------|--------|-------------|-----|
| **정체성** | 스펙 주도 개발 CLI | 가상 엔지니어링 팀 | AI 행동 교정 프로토콜 | 플러그인 생태계 |
| **작성자** | acc0mplish | Garry Tan (YC) | Jesse Vincent | Affaan Mustafa |
| **언어** | Rust (네이티브 바이너리) | Shell/Markdown 스크립트 | Markdown 스킬 | TypeScript/Shell |
| **런타임** | 독립 CLI + Claude Code | Claude Code 전용 | Claude Code + 5개 플랫폼 | Claude Code + 5개 플랫폼 |
| **철학** | 헌법 기반 강제 실행 | CEO/Designer/Eng 관리자 | Iron Law 강제 | 마켓플레이스 + Instinct |

### 8.2 아키텍처

| 차원 | GIDO | gstack | superpowers | ECC |
|------|------|--------|-------------|-----|
| **에이전트 수** | 13 전문 에이전트 | 6 가상 역할 | 스킬 체인 (에이전트 없음) | 48 에이전트 |
| **스킬/명령 수** | 27 스킬 + 24 명령 | 23 슬래시 명령 | 14 스킬 | 183 스킬 + 79 명령 |
| **독립성** | Rust 바이너리 독립 실행 | Claude Code 종속 | Claude Code 종속 | npm + Claude 플러그인 |
| **저장소** | `.gido/` 프로젝트 루트 | 프로젝트 `.claude/` | 프로젝트 `.claude/` | `~/.claude/homunculus/` |
| **설치 방식** | `cargo install` / 바이너리 | GitHub clone | Claude Code 플러그인 | `npx ecc-universal` |

### 8.3 스펙 관리

| 차원 | GIDO | gstack | superpowers | ECC |
|------|------|--------|-------------|-----|
| **요구사항 표기법** | EARS + RFC 2119 | 없음 | 없음 | 없음 |
| **티어 시스템** | MVP/Core/Product/RFP | 없음 | 없음 | 없음 |
| **스펙-코드 매핑** | 자동 추적 | 없음 | 없음 | 없음 |
| **품질 분석** | TRUST+ 10차원 | 없음 | 없음 | AgentShield 보안 |
| **갭 분석** | 내장 | 없음 | 없음 | 없음 |

### 8.4 개발 방법론

| 차원 | GIDO | gstack | superpowers | ECC |
|------|------|--------|-------------|-----|
| **TDD** | 헌법 강제 (K-TDD-001) | 권장 | Iron Law 강제 | 권장 |
| **브레인스토밍** | HADA 5에이전트 다각화 | office-hours (가상 회의) | Socratic 1:1 대화 | 다수 스킬 존재 |
| **코드 리뷰** | HADA 3단계 리뷰 | /review + /qa 이중 검증 | 2단계 (spec + quality) | AgentShield 자동 |
| **병렬 개발** | Sponte 자율 실험 | Conductor 10-15 스프린트 | git worktree 독립 도메인 | PM2 멀티 에이전트 |
| **브랜치 관리** | 수동 (git flow) | checkpoint WIP 커밋 | worktree 체계적 관리 | PM2 프로세스 관리 |

### 8.5 컴플라이언스 및 보안

| 차원 | GIDO | gstack | superpowers | ECC |
|------|------|--------|-------------|-----|
| **법적 준수** | K-LAW (한국 AI 기본법) | OpenClaw 보안 감사 | 없음 | AgentShield 보안 |
| **PII 보호** | ABSOLUTE 차단 (7개 규칙) | 없음 | 없음 | AgentShield |
| **딥페이크** | ABSOLUTE 표시 의무 | 없음 | 없음 | 없음 |
| **위험 평가** | 자동 위험도 스코어링 | 없음 | 없음 | 없음 |
| **보안 감사** | OWASP Top 10 내장 | OpenClaw 자동 감사 | 없음 | AgentShield |

### 8.6 자기 학습

| 차원 | GIDO | gstack | superpowers | ECC |
|------|------|--------|-------------|-----|
| **학습 시스템** | MUSE (Rust 네이티브) | taste memory (취향 학습) | 없음 | Instinct v2 |
| **학습 단위** | Instinct (500회/95% 임계값) | 사용자 취향 프로필 | 없음 | Instinct (3회/0.7+) |
| **자동 진화** | 스킬/규칙/훅 생성 | 없음 | 없음 | command/skill/agent 3종 |
| **실험 루프** | Sponte (KEEP/DISCARD/CRASH) | 없음 | 없음 | 없음 |
| **분석 엔진** | GSP/Jaccard 알고리즘 | 없음 | 없음 | confidence scoring |

### 8.7 크로스 플랫폼

| 차원 | GIDO | gstack | superpowers | ECC |
|------|------|--------|-------------|-----|
| **Claude Code** | 지원 | 전용 | 지원 | 지원 |
| **Cursor** | 없음 | 없음 | 지원 | 지원 |
| **Codex** | 없음 | /codex (second opinion) | 지원 | 지원 |
| **OpenCode** | 없음 | 없음 | 지원 | 지원 |
| **Gemini** | 없음 | 없음 | 지원 | 지원 |
| **GitHub Copilot** | 없음 | 없음 | 지원 | 없음 |

### 8.8 UI/UX 프로토타이핑

| 차원 | GIDO | gstack | superpowers | ECC |
|------|------|--------|-------------|-----|
| **프로토타이핑** | FDE 파이프라인 (5단계) | design-html (Pretext 레이아웃) | 없음 | 없음 |
| **브라우저 QA** | 없음 | GStack Browser (안티봇) | 없음 | 없음 |
| **디자인 시스템** | _vendor CSS 프레임워크 | Pretext computed layout | 없음 | 없음 |

### 8.9 커뮤니티/생태계

| 차원 | GIDO | gstack | superpowers | ECC |
|------|------|--------|-------------|-----|
| **별점** | 비공개 | 공개 | 공개 | 140K+ |
| **에이전트 수** | 13 | 6 가상 역할 | 0 (스킬 체인) | 48 |
| **마켓플레이스** | GIDO 내장 | 없음 | 없음 | ECC marketplace |
| **확장성** | Rust 플러그인 | 슬래시 명령 추가 | writing-skills 메타 | npm 패키지 |
| **테스트** | cargo test 34개 | 없음 | 없음 | 997+ 내부 테스트 |

### 8.10 종합 랭킹

| 차원 | 1위 | 2위 | 3위 | 4위 |
|------|-----|-----|-----|-----|
| **스펙 관리** | GIDO | — | — | — |
| **법적 컴플라이언스** | GIDO | ECC | — | — |
| **자기 학습 (엄격)** | GIDO | — | — | — |
| **자기 학습 (민첩)** | ECC | — | — | — |
| **병렬 개발** | gstack | ECC | superpowers | GIDO |
| **크로스 플랫폼** | ECC | superpowers | — | gstack, GIDO |
| **TDD 강제** | superpowers | GIDO | — | gstack, ECC |
| **UI 프로토타이핑** | GIDO | gstack | — | — |
| **생태계 규모** | ECC | — | — | — |
| **독립성** | GIDO | — | — | — |

### 8.11 GIDO만의 고유 차별점 (8가지)

다음 기능은 gstack, superpowers, ECC 어디에도 없는 GIDO 독자 기능:

1. **EARS + RFC 2119 요구사항 표기법** — 구조화된 스펙 표준
2. **티어 시스템** (MVP/Core/Product/RFP) — 구현 우선순위 계층화
3. **K-LAW 한국 AI 기본법 준수** — 법적 컴플라이언스 자동 검사
4. **TRUST+ 10차원 품질 분석** — 정량적 스펙 품질 메트릭
5. **Sponte 자율 실험 루프** — KEEP/DISCARD/CRASH 자동 판정
6. **스펙-코드 매핑 추적** — 요구사항↔코드 양방향 추적
7. **Rust 네이티브 독립 실행** — Claude Code 외부 독립 동작
8. **FDE 파이프라인** — brainstorm→generate→serve→verify→export

### 8.12 시사점

| 도구 | GIDO가 배울 점 | GIDO가 기여할 점 |
|------|----------------|-------------------|
| **gstack** | Conductor 병렬 스프린트, 브라우저 QA, taste memory | EARS 스펙 표준, K-LAW 컴플라이언스 |
| **superpowers** | Iron Law TDD, 2단계 코드 리뷰, git worktree | HADA 다각화, Sponte 자율 실험 |
| **ECC** | 크로스 플랫폼 어댑터, 민첩한 Instinct 학습, 마켓플레이스 | TRUST+ 품질 분석, Rust 네이티브 성능 |
