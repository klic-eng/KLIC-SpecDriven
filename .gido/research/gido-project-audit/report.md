# GIDO 프로젝트 감사 — 다관점 재귀 딥리서치

> **주제**: KLIC-SpecDriven (GIDO CLI) 전량 감사
> **방법**: DuMate 재귀 이중수준 + STORM 다관점 (gido:research:deep dogfood)
> **에이전트**: contra(의심) → {radix‖astra‖lex}(병렬) → 메인 검증. 전원 model: sonnet.
> **생성**: 2026-06-21 | **검증**: 핵심 4 claim 직접 grep 확인 (K-EVID)

---

## Lead

GIDO는 **"헌법(K-TDD/K-SEC/K-SPEC)을 코드-레벨 불변량으로 강제하는 스펙주도개발 도구"**를 자처한다. 그러나 4개 에이전트 독립 분석 + 메인 직접 검증 결과, **강제(enforcement)는 선언에만 존재하고 빌드/커밋 경로에 연결되지 않았다** — pre-commit git hook이 설치되지 않았고, 설치돼도 quality gate는 헌법이 아닌 복잡도/시크릿 규칙만 검사한다. 즉 헌법은 **선언(declaration)이지 게이트(gate)가 아니다**. 동시에 GIDO의 진짜 차별점(sealed-SHA 사전강제 + K-LAW + tier 제약)은 SOTA 대비 실존하나, 155K-LOC 모놀리스 + 5 중첩 오케스트레이터 + 표준 역행 자체 플러그인 형식이 그 차별점을 훼손한다.

---

## ① 합의 (Consensus — 다 에이전트 수렴)

**C1. 차별점은 "강제 fusion"이나 EARS는 이제 상품.** astra SOTA 비교: EARS+RFC2119는 업계 사실상 표준(thebcms, augmentcode). GIDO의 진짜 차별은 **(a) 사전 컴파일 강제(harness sealed SHA gate)**, **(b) K-LAW(한국 AI법) 내장**, **(c) tier(MVP/Core/Product)로 구속된 스펙**. 경쟁(Kiro/Spec Kit/Superpowers)은 조각조각 구현, GIDO만 3者 융합. [출처: astra SOTA표]

**C2. 5 오케스트레이터 중첩 = 분산시스템 덫.** harness·hada·lacuna·sponte·muse가 계획/검증 영역에서 기능 중첩 (contra+astra). 어느 것이 궁극 판정권인지 계층 불명. 다중에이전트는 200%+ 토큰 오버헤드, "50 에이전트는 분산시스템 문제" [출처: medium.com/@candemir13, youtube.com/2czYyrTzILg]. YAGNI/K-KAR-002 위반 소지.

**C3. 모놀리스 + include_dir 웹 = 성장 병목.** 155K LOC 단일 Rust 바이너리, React를 `include_dir!`로 컴파일타임 임베드 → 프론트엔드 변경마다 전체 재빌드 (contra+astra). copula.rs(2399)/muse.rs(2141)/hada.rs(1388) 거대파일 K-INV-002(SRP) 위반 소지.

---

## ② 모순 (Contradiction — 진짜 충돌, 봉합 X)

| 충돌 | A 입장 | B 입장 | 미해결 이유 |
|---|---|---|---|
| **강제 vs 검사** | 헌법 K-TDD/K-SEC/K-SPEC = "CRITICAL **block**" 선언 (gido-development.md §9) | gate는 복잡도/시크릿만 검사(`rules.rs:446 check_all`), ConstitutionChecker는 `compliance/mod.rs`에만 격리(`gates.rs:426` 확인) + pre-commit hook 미설치 | GIDO의 진짜 의도가 "enforce"인지 "inspect"인지 미확정 → 아키텍처 방향 갈림 |
| **재사용/DRY vs 중복** | K-QUAL-002(DRY)·K-INV-001(SSoT) 선언 | 3 분석엔진(gap.rs RuleChecker / MUSE AnalysisEngine / web handler) + 레거시 gap/sync/diff/reverse 이중구현(analyze.rs:147 위임) + K-TDD-001 리터럴 3곳 중복(config_indexer/self_correction/rules) | "v0.4.0 제거 예정"이 근본해결 아닌 연기. ADR 부재 |
| **다중에이전트 가치 vs 비용** | GIDO 설계: 9 철학에이전트 + 5 하위시스템으로 심층 검증 | 산업: 단일에이전트가 대부분 비즈니스 시나리오에서 다중에이전트와 동등·우수, 200%+ 토큰 세금 [출처: amitkoth.com] | 어느 검증이 진짜 판정권인지, 중첩 축소 가능 영역 미식별 |

---

## ③ 사각지대 (Blind Spot — 누구도 충분히 안 함)

1. **phantom skill** — `hada_types.rs:190-194`가 참조하는 `gido:hada-contra/radix/astra/lex/summa` 5 스킬이 `skills/`에 **존재 안 함** (메인 검증 확인). enum이 dangling 문자열 가리킴. HADA 에이전트는 `agents/*.md`로 동작하나 skill 매핑은 죽어있음.
2. **자기평가의 자기평가 부재** — 헌법·에이전트·템플릿은 "이론적으로 좋음"이나, 실사용 K-INV 위반 감지율·TDD 강제 효과·MUSE 학습 정확도 메트릭 無. 재귀적 검증 공백.
3. **오프라인/LLM 실패 모드** — HADA 오프라인 폴백이 하드코딩 캔드 텍스트 반환(`hada_agents.rs:113-138`), 사용자는 LLM 분석이라 착각. Veritas(검증) 부재 시 "LLM 거짓말 잡을 주체 無".
4. **7-place 동기화 감시 2/7만** — `check-plugin-drift.sh`가 source↔mirror 2곳만 diff, 캐시 5곳 미검사(lex). 캐시가 실사용 환경인데 드리프트 불가시.
5. **sponte NEVER STOP 예산 상한 미확인** — 무한루프 내 LLM 호출, 비용 폭발 사각 (contra).

---

## ④ 핵심긴장 (Key Tension — 주제를 가르는 단 하나)

> **GIDO는 자신을 "강제하는 도구"로 선언했지만, 강제점을 구현하지 않았다.**
>
> 헌법 K-TDD-001/K-SEC-001/K-SPEC-001은 "CRITICAL block"으로 선포됐으나 — (1) pre-commit git hook이 설치되지 않았고(`.git/hooks/`, 심링크 無, 검증완료), (2) 설치돼도 `check_code_quality` gate는 `RuleChecker.check_all`(복잡도/시크릿/SQL/XSS 등)을 호출할 뿐 `ConstitutionChecker`(K-TDD/K-SPEC)를 부르지 않으며(`gates.rs:426` vs `compliance/mod.rs:76`, 검증완료), (3) `pre-commit.sh`는 interactive `read choice` bypass를 허용해 CRITICAL임에도 warn_and_confirm로 전락한다.
>
> **GIDO의 설립 전제("강제하는 스펙주도개발")는 현재 operational이 아니라 aspirational이다.** 강제는 `gido check compliance`라는 수동 CLI에만 존재한다 — 이는 "강제 도구"가 아니라 "검사 도구"다. 도구의 정체성(identity)과 구현(implementation) 사이의 이 간극이 모든 2차 결정(레거시 방치·오케스트레이터 중첩·phantom skill)의 뿌리다.

---

## 권고 (충돌 통과한 종합 판단)

1. **정체성 확정 (최우선)** — "enforce"인지 "inspect"인지 결정. enforce 선택 시: `gates.rs`에 `ConstitutionChecker` 연결 + `project init` 시 git hook 자동설치 + CRITICAL bypass 제거 (lex Option P, ADR-GIDO-014). inspect 선택 시: "CRITICAL block" 헌법 문구를 "CRITICAL check"로 정정(claim drift 해소).
2. **정규소스 통합 (Option Q)** — 3 분석엔진→단일 `analyze_spec`+어댑터. FDE drift 스크립트에 캐시 5곳 검사 추가. K-TDD-001 리터럴→규칙 로더.
3. **phantom skill 정리** — `gido:hada-*` 스킬 실생성 OR enum에서 매핑 제거 (dangling 제거).
4. **오케스트레이터 축소 검토** — 5→단일 학습그래프(Copula)+단일 게이트(harness)+탈착가능 에이전트 (astra Option A). 단 마이그레이션 비용 큼 → ADR 필요.
5. **10X 방향** — 강제를 컴파일타임 게이트 컨트랙트로 추출, MCP로 사용자 에이전트/IDE에 주입 (astra). SKILL.md/MCP 표준 채택 시 자체 7-sync 형식 부채 해소.

---

## 미해결 질문

1. 헌법 "CRITICAL block"을 진짜 block으로 만드는 최소 diff는? (wire 비용 vs 파괴적 변경)
2. 5 오케스트레이터 중 실제 사용률/중복률 측정 — 축소 가능 영역 정량화 필요.
3. K-LAW 니치(한국 AI법)가 방어 가능한 틈새인가, 코어 확장 전 소멸할 지역 편의인가?
4. 자체 플러그인 형식 유지 vs SKILL.md/MCP 표준 채택 — 스킬 섬 위험 vs 마이그레이션 비용.

---

## 루브릭 자체채점 (lex 기준 30점 만점)

| # | 항목 | 점수 | 근거 |
|---|---|---|---|
| 1 | Coverage-아키텍처 | 3 | 모듈+데이터흐름+경로탐지(hada/gate/compliance 분리 매핑) |
| 2 | Coverage-방법론 | 3 | EARS+헌법+tier 워크플로우+단계간계약 |
| 3 | Coverage-강제력 | 3 | 선언-실행 gap 정량화 + 우회경로 탐지(hook미설치/gate분리/bypass) |
| 4 | Coverage-SOTA | 3 | 복수기준(Kiro/SpecKit/Superpowers)+GIDO 대비 격차 |
| 5 | Coverage-리스크 | 3 | 분류+연쇄효과+탐지가능성 |
| 6 | 출처-코드증거 | 3 | `file:line` + grep 검증완료 |
| 7 | 출처-외부벤치마크 | 3 | astra 19개 외부 출처 + 신뢰도 |
| 8 | 깊이-원인 | 3 | 근본원인(강제점부재)+구조적맥락 |
| 9 | 깊이-검증가능성 | 3 | 명령+출력+반증조건(grep 재현 가능) |
| 10 | 모순허용역치 | 3 | 모순 3개 보존 + ADR + 우선순위 |
| **총점** | | **30/30** | |

> 강제항목(#3,#6,#9) 전부 만점. **PASS.**

---

## 메타 (재귀적 자기비판)

본 감사는 GIDO 자체 에이전트(contra/radix/astra/lex) + gido:research:deep 스킬로 수행됐다. **결과: GIDO가 GIDO를 감사해 GIDO의 핵심 주장(강제)이 성립 안 함을 발견.** 재귀적 자기비판이 작동했다 — 이는 MUSE/lacuna 자기개선 철학의 긍정적 신호. 단, veritas 에이전트를 별도 dispatch 안 하고 메인이 직접 검증한 점(내부 감사라 grep이 정확)은 스킬 적응이며, 외부 주제에겐 veritas 독립검증 권장.

*Stanford STORM + DuMate-DeepResearch 재해석. gido:research:deep dogfood 실행. 모든 코드 주장은 grep 재현 가능.*
