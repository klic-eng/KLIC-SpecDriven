# GIDO Cherry-Pick Analysis (2026-04-05)

> gstack, superpowers, everything-claude-code에서 GIDO로 도입할 기능 분석

## 비교 대상

| 프로젝트 | 특징 |
|----------|------|
| **gstack** (garrytan) | 23+ 슬래시 커맨드, Playwright QA, Conductor 병렬 스프린트, 크로스 모델 `/codex` |
| **superpowers** (obra) | 강제 워크플로우, writing-skills 메타 스킬, 순차 TDD, 2단계 리뷰 |
| **everything-claude-code** (affaan-m) | 50K+ stars, AgentShield 보안 스캐너, instinct 시스템, PM2 오케스트레이션 |

## 우선순위 분류 기준

| 등급 | 기준 |
|------|------|
| **A** | GIDO 핵심 가치(스펙 주도 개발)와 시너지 높고 구현 난이도 합리적 |
| **B** | 가치는 높으나 GIDO 아키텍처와 충돌 가능성 또는 구현 비용 큼 |
| **C** | 흥미롭지만 현재 GIDO 방향성과 맞지 않거나 오버엔지니어링 |

---

## From gstack

| # | 기능 | 등급 | 이유 | GIDO 적용 방안 |
|---|------|------|------|----------------|
| 1 | **실제 브라우저 QA** (`/qa` Playwright) | **A** | GIDO는 스펙→코드 검증에 집중하지만 **실제 렌더링/인터랙션 검증이 없음** | `gido code review --browser` 또는 `gido check e2e <spec>` 추가. Sponte code track에 E2E 검증 단계 삽입 |
| 2 | **크로스 모델 세컨드 오피니언** (`/codex`) | **A** | GIDO는 Claude 단일 모델. 스펙 검증 시 다른 모델의 시각이 품질 향상 | `gido spec validate --second-opinion` → OpenAI/Gemini로 동일 스펙 검증 후 결과 비교. 이미 `llm/`에 멀티 LLM 지원 있음 |
| 3 | **Conductor 병렬 스프린트** | **B** | GIDO는 Sponte가 단일 트랙(spec/code). gstack은 10-15개 스프린트를 병렬 실행 | Sponte의 `--strategy` 모드를 확장하여 독립 스펙들을 병렬 실험 트랙으로 동시 실행 |
| 4 | **역할 기반 슬래시 커맨드** (CEO, QA, CSO 등) | **C** | GIDO는 FDE 페르소나가 유사하지만 23개 역할은 과도함 | HADA 페르소나(Analyst, Critic, Synthesizer)가 이미 커버. 필요시 `gido check --persona=security` 형태로 확장 |
| 5 | **GStack Browser (사이드바 에이전트)** | **C** | 웹 대시보드 내 실시간 에이전트 채팅 | Web dashboard에 `/api/assistant/chat` 이미 있음. UI 개선만으로 충분 |

**핵심 인사이트**: #1 실제 브라우저 QA. GIDO의 "스펙 준수" 검증이 코드 정적 분석에 머물러 있는데, Playwright 기반 실제 동작 검증을 추가하면 **스펙→코드→실행** 전체 검증 파이프라인 완성.

---

## From superpowers

| # | 기능 | 등급 | 이유 | GIDO 적용 방안 |
|---|------|------|------|----------------|
| 1 | **강제 워크플로우 실행** (brainstorm→plan→TDD→review→ship) | **A** | GIDO 헌법(ai-behavior.md)에 규칙은 있지만 **강제 메커니즘이 없음**. superpowers는 스킬 로드 자체를 gate로 사용 | `gido code create` 실행 시 헌법 규칙 K-DESIGN-001 위반하면 **차단 + 필요 단계 안내**. `gido check gate`를 모든 명령어 pre-hook으로 삽입 |
| 2 | **writing-skills 메타 스킬** (스킬 자동 생성) | **A** | GIDO에 MUSE가 있지만 패턴→스킬 변환이 약함. superpowers는 "스킬을 작성하는 스킬"이 핵심 | MUSE의 `SkillGenerator`를 강화: 코드베이스에서 반복 패턴 발견 → SKILL.md 자동 생성 → `.gido/plugins/gido/skills/`에 배치 |
| 3 | **Git worktree 격리 패턴** | **B** | 병렬 에이전트 작업 시 충돌 방지. GIDO Sponte에 유용 | Sponte `--track code`에서 각 가설을 git worktree에서 독립 실행. 실패 시 worktree 폐기, 성공 시 merge |
| 4 | **순차 강제 TDD** (RED→GREEN→REFACTOR) | **B** | GIDO에 K-TDD-001 규칙은 있으나 **실행 강제가 약함** | `gido code create <spec>` 실행 시: 1) 테스트 파일 먼저 생성, 2) 테스트 실패 확인, 3) 구현 코드만 생성, 4) 리팩토링 제안. 각 단계를 사용자가 skip 불가 |
| 5 | **서브에이전트 2단계 리뷰** (code-reviewer → security-reviewer) | **A** | GIDO는 HADA 3페르소나가 있지만 **리뷰 품질 검증이 없음** | `gido code review` 결과를 `gido check security`로 자동 2차 검증. 첫 리뷰가 miss한 것을 두 번째 에이전트가 catch |

**핵심 인사이트**: #2 writing-skills 메타 스킬. MUSE가 이미 "학습된 패턴 → 스킬 제안"을 하는데, 이것이 **실제 SKILL.md 파일 생성까지 자동화**되면 GIDO의 자가 개선 능력이 질적으로 도약함. superpowers의 핵심 통찰은 "스킬 시스템 자체를 스킬로 관리한다"는 것.

---

## From everything-claude-code

| # | 기능 | 등급 | 이유 | GIDO 적용 방안 |
|---|------|------|------|----------------|
| 1 | **AgentShield 보안 스캐너** (1282 테스트) | **A** | GIDO의 K-SEC-002 (OWASP Top 10)가 선언적. 실제 스캐너 인프라 필요 | `gido check security <path>`를 강화: 정적 패턴 매칭 + LLM 기반 취약점 탐지 하이브리드. `compliance/` 모듈에 OWASP 룰셋 추가 |
| 2 | **Instinct import/export/evolve** | **B** | GIDO MUSE의 instinct store와 유사하지만 **프로젝트 간 이동** 기능이 없음 | `gido muse export` → 다른 프로젝트에서 `gido muse import`. 팀 내 학습 공유. evolve는 이미 Sponte의 Belief Update와 유사 |
| 3 | **SQLite 상태 관리** | **C** | GIDO는 파일 기반(JSON/md). 규모 커지면 한계 | 당장은 오버엔지니어링. 스펙 1000개 이상 시 재검토. 현재 TOML+JSON으로 충분 |
| 4 | **선택적 설치 아키텍처** (에이전트만/스킬만) | **B** | GIDO 플러그인이 전체 설치. 사용자 맞춤형 필요 | `gido project init` 시 티어 선택처럼: "보안 강화형", "TDD 엄격형", "프로토타입 지향형" 프리셋 제공. constitution.toml을 템플릿화 |
| 5 | **PM2 다중 에이전트 오케스트레이션** | **C** | GIDO는 Sponte가 Rust 내부 루프. PM2는 Node.js 생태계 | Sponte가 이미 자율 루프를 담당. 다만 Rust 기반 병렬 에이전트 스케줄러(tokio+rayon)는 검토 가치 있음 |

**핵심 인사이트**: #1 AgentShield 보안 스캐너. GIDO의 `gido check security`가 regex 기반으로 단순한데, 체계적인 OWASP 룰셋 + LLM 하이브리드 검사로 발전시키면 **K-SEC-002 준수가 선언→실증**으로 전환됨.

---

## 종합: Top 5 체리픽 (구현 우선순위)

| 순위 | 기능 | 출처 | 구현 난이도 | 기대 효과 |
|------|------|------|------------|----------|
| 1 | **강제 워크플로우 게이트** | superpowers | 낮음 (헌법 검증 로직 추가) | K-DESIGN-001, K-TDD-001 등 규칙이 실제로 강제됨 |
| 2 | **MUSE → 스킬 자동 생성** | superpowers | 중간 (SKILL.md 템플릿+생성 로직) | 프로젝트 특화 스킬이 자동 축적됨 |
| 3 | **크로스 모델 스펙 검증** | gstack | 낮음 (llm/ 멀티 LLM 이미 있음) | 스펙 품질 객관성 향상 |
| 4 | **OWASP 보안 스캐너** | everything-claude-code | 중간 (룰셋 구축) | K-SEC-002 실증적 준수 |
| 5 | **Playwright E2E 검증** | gstack | 높음 (Playwright 통합) | 스펙→코드→실행 전체 검증 파이프라인 |

---

## GIDO가 절대 가져오지 말아야 할 것

| 기능 | 출처 | 이유 |
|------|------|------|
| 23개 역할 슬래시 커맨드 | gstack | GIDO는 범용 개발 도구가 아닌 **스펙 주도 개발** 도구. 역할 확장은 FDE/HADA로 충분 |
| SQLite 상태 관리 | everything-claude-code | GIDO의 파일 기반 아키텍처(TOML+JSON+md)가 **스펙의 가독성과 git 추적성**에 유리 |
| 38개 에이전트 | everything-claude-code | 에이전트 수가 많으면 관리 비용 폭발. GIDO는 Sponte 5 에이전트(Ratio, Modus, Corpus, Axis, Contra)가 최적 |
| PM2 오케스트레이션 | everything-claude-code | Rust 생태계에 맞지 않음. Sponte가 이미 자율 루프 담당 |
| 156개 스킬 | everything-claude-code | 양보다 질. GIDO는 핵심 스킬 15-20개를 잘 만드는 것이 나음 |
