# revfactory/harness vs GIDO Harness 비교 및 적용 설계

> 2026-04-21
> 범위: revfactory/harness 저장소 비교 + GIDO harness에 바로 적용 가능한 설계 초안

## 1. 요약

revfactory/harness와 GIDO harness는 이름은 비슷하지만 초점이 다르다.

- **revfactory/harness**는 프로젝트 요구를 받아 **에이전트 팀 구조와 스킬을 설계·생성하는 메타 하네스**에 가깝다.
- **GIDO harness**는 이미 정의된 역할 체계를 바탕으로 요청을 intake/decision/delivery/ux/assurance/review로 라우팅하고 검증까지 수행하는 **운영 하네스**에 가깝다.

따라서 GIDO가 revfactory/harness에서 가져와야 할 것은 실행 규율이 아니라, 그 위에 얹을 수 있는 다음 메타 계층이다.

1. 협업 패턴 카탈로그
2. 하네스 스캐폴딩/부트스트랩
3. 팀 프로토콜의 구조화된 기록
4. 협업 topology 자체를 decision 산출물로 다루는 방식
5. review 결과를 routing/assurance 규칙 진화로 연결하는 루프

---

## 2. 비교표

| 차원 | revfactory/harness | GIDO harness | 시사점 |
|------|--------------------|--------------|--------|
| 핵심 정체성 | 도메인별 에이전트 팀과 스킬을 설계·생성하는 meta-skill | 실제 작업을 intake→delivery→assurance까지 수행하는 운영 오케스트레이터 | GIDO는 실행 강함, revfactory는 생성 강함 |
| 주된 산출물 | `.claude/agents/`, `.claude/skills/`에 생성된 팀 구조 | 라우팅 결과, 구현 결과, 검증 보고서, 리뷰 결과 | GIDO는 결과물 실행 중심 |
| 시작점 | 프로젝트/도메인 설명 입력 | 자연어 작업 요청 입력 | revfactory는 시스템 설계 진입점, GIDO는 작업 실행 진입점 |
| 협업 모델 | Pipeline, Fan-out/Fan-in, Expert Pool, Producer-Reviewer, Supervisor, Hierarchical Delegation 같은 팀 패턴 중심 | supervisor가 intake/decision/delivery/ux/assurance/review 트랙으로 라우팅 | GIDO에도 패턴 명시층이 필요 |
| 팀 구조 변경 | 생성 단계에서 팀 구조 자체를 설계 | 문서화된 에이전트 역할을 기준으로 운영 | GIDO는 구조 생성보다는 구조 운용에 최적화 |
| 실행 거버넌스 | 팀 설계와 협업 프로토콜 강조 | spec/TDD/evidence/assurance/iteration 강조 | 두 시스템이 상호 보완적 |
| 검증 방식 | 드라이런/생성 결과 검증 관점 | PASS/PARTIAL/FAIL, Must Fix/Should Fix, 재시도 프로토콜 | GIDO 검증 체계는 더 엄격함 |
| 학습/진화 | 팀 생성 결과를 다음 생성에 반영하는 방향성 | review → MUSE → intake/review 규칙으로 확장 가능 | GIDO는 자동 진화 연결 고리가 더 필요 |
| 사용자 가치 | 복잡한 도메인에 맞는 맞춤형 팀을 빠르게 만든다 | 이미 존재하는 팀 구조로 안정적으로 작업을 수행한다 | GIDO는 운영 엔진, revfactory는 설계 엔진 |

---

## 3. 현재 GIDO harness에서 강한 부분

### 3.1 Supervisor 기반 실행 규율

`GIDO/marketplace/plugins/gido/agents/harness-supervisor.md`는 다음 특성이 강하다.

- intake를 먼저 이해하고 직접 요약한 뒤 라우팅
- 병렬 가능/불가 규칙 명시
- assurance 실패 시 iteration protocol 명시
- synthesis 없이 하위 트랙에 그대로 전달하는 것을 금지

즉, **운영 오차를 줄이는 규율**은 이미 매우 강하다.

### 3.2 Intake의 정규화 계약

`GIDO/marketplace/plugins/gido/agents/harness-intake.md`는 작업을

- spec
- feature
- bugfix
- review
- ux
- experiment
- governance

로 정규화하고, feasibility / preconditions / handoff contract까지 정리한다.

즉, GIDO는 **작업을 실행 가능한 형태로 바꾸는 단계**가 정교하다.

### 3.3 Delivery + Assurance의 실행/검증 분리

- `harness-delivery.md`는 TDD, 최소 diff, spec scope, evidence contract를 강하게 요구한다.
- `harness-assurance.md`는 quality/security/spec/verify를 적대적으로 검사하고 PASS/PARTIAL/FAIL을 판정한다.

이 구조는 revfactory보다 **실행 후 통제**에 강하다.

### 3.4 Review의 학습 연결성

`harness-review.md`는 리뷰 결과를 MUSE와 연결하고, 반복 이슈를 패턴으로 전환하도록 설계되어 있다.

즉, GIDO는 이미 **학습 루프의 후단**은 갖고 있다. 다만 전단의 자동 반영이 약하다.

---

## 4. revfactory/harness에서 가져올 핵심 인사이트

### 4.1 협업 패턴을 명시적 객체로 다룬다

revfactory/harness의 가장 큰 장점은 단순히 역할을 나누는 것이 아니라, **어떤 협업 topology를 사용할지 먼저 설계한다는 점**이다.

예를 들어 다음 패턴은 GIDO에도 직접 유효하다.

- **Pipeline**: intake → decision → delivery → assurance → review
- **Fan-out/Fan-in**: 여러 read-only 분석 에이전트 병렬 실행 후 supervisor가 수렴
- **Producer-Reviewer**: delivery ↔ assurance 반복
- **Expert Pool**: 특정 이슈를 여러 전문 에이전트가 병렬 분석
- **Supervisor**: 현재 GIDO가 이미 강한 패턴
- **Hierarchical Delegation**: 큰 작업을 phase로 나눈 후 하위 팀으로 분해

GIDO는 실제로 이 패턴들을 일부 사용하고 있지만, 지금은 문서 곳곳에 암묵적으로 녹아 있다. 이를 명시적 선택지로 올리면 supervisor/decision/review가 더 구조적으로 진화할 수 있다.

### 4.2 팀 구조 생성/부트스트랩

revfactory/harness는 프로젝트 성격에 맞는 팀을 설계한다. GIDO는 현재 고정된 harness 에이전트 세트를 전제로 한다.

하지만 실제로는 작업 유형에 따라 필요한 트랙이 다르다.

예:
- 간단한 버그 수정: intake + delivery + assurance만 있어도 충분
- UI 프로토타입: intake + ux + assurance
- 정책/워크플로우 재설계: intake + decision + review
- 대규모 기능: intake + decision + delivery + assurance + review

따라서 GIDO에도 **하네스 스캐폴더**가 있으면, 프로젝트/요청 특성에 맞는 경량 harness를 생성할 수 있다.

### 4.3 프로토콜을 데이터화한다

현재 GIDO 문서는 좋은 규율을 갖고 있지만, 많은 정보가 보고서 문장 안에 묻힌다.

예:
- 어떤 패턴으로 실행했는지
- 몇 번 iteration이 발생했는지
- assurance가 어느 게이트에서 자주 FAIL 나는지
- 어떤 타입의 요청이 decision을 자주 필요로 하는지

이를 구조화된 메타데이터로 남기면 review가 회고가 아니라 **실제 조정 가능한 운영 분석**이 된다.

### 4.4 협업 방식 자체를 decision의 산출물로 만든다

현재 decision은 Safe/Balanced/Radical 전략과 guardrails를 제시한다.

여기에 다음을 추가할 수 있다.

- 어떤 협업 패턴을 쓸지
- 병렬화 범위는 어디까지 허용할지
- reviewer loop를 의무화할지
- expert pool이 필요한지

즉, decision이 설계 대안만 정하는 게 아니라 **실행 topology도 설계**하게 만든다.

### 4.5 review 결과를 harness evolution으로 연결한다

GIDO review는 MUSE 업데이트까지는 잘 정의돼 있다. 하지만 패턴 발견이 실제 supervisor/intake/assurance 규칙 변화로 자동 연결되는 루프는 약하다.

revfactory/harness 스타일의 진화성을 받아오면, review 결과가 다음 변화로 이어질 수 있다.

- intake pre-flight 체크 강화
- supervisor routing heuristic 수정
- assurance probe 추가
- 특정 요청 유형에 대한 기본 execution pattern 변경

---

## 5. GIDO 적용 설계

### 5.1 목표

GIDO harness를 revfactory처럼 “팀 생성기”로 바꾸는 것이 아니라, 현재 운영 하네스 위에 **메타 운영층**을 추가한다.

핵심 목표는 4가지다.

1. 협업 패턴을 명시적 필드로 만들기
2. 실행 흔적을 구조화해서 저장하기
3. decision이 협업 구조까지 결정하게 만들기
4. review가 실제 routing/assurance 진화로 이어지게 만들기

---

### 5.2 제안 1 — `execution_pattern` 개념 도입

#### 개념

Supervisor와 Decision 산출물에 협업 패턴 필드를 추가한다.

예시:

```markdown
Execution Pattern:
- Pattern: pipeline | fanout | producer-reviewer | expert-pool | hierarchical
- Why: ...
- Parallel branches: ...
- Fan-in owner: supervisor
```

#### 적용 위치

- `GIDO/marketplace/plugins/gido/agents/harness-supervisor.md`
- `GIDO/marketplace/plugins/gido/agents/harness-decision.md`
- 필요 시 command/skill mirror에도 동기화

#### 기대 효과

- supervisor의 라우팅이 “트랙 선택”을 넘어 “협업 구조 선택”까지 포함
- review가 어떤 패턴이 효과적이었는지 비교 가능
- 반복 작업에 대한 기본 협업 템플릿 설정 가능

#### 최소 규칙 초안

| 요청 유형 | 기본 패턴 |
|----------|-----------|
| 명확한 bugfix | pipeline |
| 아키텍처 논쟁 | expert-pool |
| UX + 정책 동시 검토 | fanout |
| assurance 반복 발생 | producer-reviewer |
| 큰 프로젝트 작업 | hierarchical |

---

### 5.3 제안 2 — Dispatch/Iteration/Evidence 구조화 저장

#### 개념

하네스 실행 결과를 문장형 보고서만 남기지 말고, 구조화된 로그도 남긴다.

예시 필드:

```json
{
  "request_type": "feature",
  "execution_pattern": "pipeline",
  "selected_tracks": ["intake", "delivery", "assurance", "review"],
  "iterations": 2,
  "assurance_verdicts": ["FAIL", "PASS"],
  "must_fix_categories": ["spec", "verify"],
  "parallelized": false,
  "completed": true
}
```

#### 저장 후보

- `.gido/data/harness/runs.jsonl`
- 또는 review / muse ingest가 읽을 수 있는 TSV/JSONL

#### 기대 효과

- review가 감으로 패턴을 말하지 않고 실제 분포를 분석 가능
- 어떤 요청이 자주 실패하는지 정량화 가능
- 이후 MUSE 또는 Copula가 분석 대상으로 바로 활용 가능

---

### 5.4 제안 3 — Decision에 협업 topology 설계를 포함

#### 개념

현재 decision의 Safe/Balanced/Radical에 아래 필드를 추가한다.

```markdown
### Execution Topology
- Pattern: expert-pool
- Order:
  1. contra
  2. radix ‖ astra ‖ lex
  3. summa
  4. supervisor synthesis
- Parallel safety: read-only only
- Escalation threshold: 2 failed cycles
```

#### 기대 효과

- decision 결과가 delivery guardrail뿐 아니라 orchestration guardrail도 제공
- supervisor가 매번 암묵적으로 topology를 결정하지 않아도 됨
- 대규모 작업에서 협업 구조를 표준화 가능

#### 특히 잘 맞는 영역

- 에이전트 체계 변경
- 워크플로우 변경
- 새로운 harness 기능 도입
- UI/정책/구현이 동시에 얽힌 작업

---

### 5.5 제안 4 — Review를 Harness Evolution으로 연결

#### 개념

review 결과가 단순 패턴 기록으로 끝나지 않고, 바로 다음 레이어 수정 제안으로 이어지게 한다.

예시 출력 필드:

```markdown
### Harness Evolution Proposal
- Target: intake | supervisor | assurance
- Change: add pre-flight check for repeated missing spec mapping
- Confidence: 82%
- Apply mode: manual proposal
```

#### 적용 흐름

1. review가 반복 이슈 탐지
2. 해당 이슈가 어느 레이어 문제인지 분류
   - intake 문제: 초기 정규화 미흡
   - supervisor 문제: 잘못된 라우팅/패턴 선택
   - assurance 문제: probe 부족
3. 수정 제안 생성
4. MUSE 또는 별도 evolution queue에 적재

#### 기대 효과

- review가 “좋은 회고”에서 끝나지 않음
- harness 자체가 작업 데이터로 진화 가능
- 운영 규칙이 실제 실패 패턴을 반영함

---

### 5.6 제안 5 — `gido harness scaffold` 계열 부트스트랩

#### 개념

프로젝트/요청의 성격을 바탕으로 경량 harness 구성을 제안하거나 생성하는 엔트리포인트를 둔다.

예:

```bash
gido harness scaffold rust-bugfix
gido harness scaffold ui-prototype
gido harness scaffold workflow-redesign
```

#### 생성 대상 예시

- 필요한 에이전트 세트
- 기본 execution pattern
- 권장 assurance probes
- review trigger 조건

#### 기대 효과

- revfactory식 생성 강점을 GIDO 방식으로 재해석
- 모든 프로젝트에 동일한 무거운 harness를 강제하지 않음
- onboarding이 쉬워짐

#### 우선순위

이 항목은 임팩트는 크지만 구현 범위가 커서 후순위가 적절하다.

---

## 6. 우선순위 제안

| 순위 | 제안 | 복잡도 | 임팩트 | 이유 |
|------|------|--------|--------|------|
| 1 | `execution_pattern` 도입 | 낮음 | 높음 | 문서/오케스트레이션 수준에서 바로 반영 가능 |
| 2 | dispatch/iteration/evidence 구조화 저장 | 중간 | 높음 | review와 MUSE를 실제 데이터 기반으로 전환 |
| 3 | decision에 execution topology 포함 | 낮음~중간 | 중간~높음 | 대규모 작업의 협업 구조를 표준화 |
| 4 | review → harness evolution proposal 연결 | 중간 | 높음 | 자기 개선 루프 형성 |
| 5 | harness scaffold 생성기 | 높음 | 중간~높음 | 장기적으로 생성 강점 확보 |

권장 순서는 **1 → 2 → 4 → 3 → 5**다.

- 1은 가장 적은 변경으로 가장 큰 가시성을 준다.
- 2가 있어야 4의 자동 진화가 근거 기반이 된다.
- 3은 1과 자연스럽게 연결된다.
- 5는 앞선 데이터와 규칙이 쌓인 뒤에야 품질 있게 만들 수 있다.

---

## 7. 최소 구현안

가장 작은 diff로 시작한다면 다음 3가지만 먼저 넣는 것이 적절하다.

### Phase 1

1. `harness-supervisor.md` 출력 형식에 `Execution Pattern` 추가
2. `harness-decision.md` 출력 형식에 `Execution Topology` 추가
3. `harness-review.md` 출력 형식에 `Harness Evolution Proposal` 추가

이 단계에서는 코드 변경 없이도 harness 문서 규약만으로 실험 가능하다.

### Phase 2

4. `.gido/data/harness/runs.jsonl` 형식 정의
5. review가 참조할 수 있는 반복 이슈 taxonomy 정의
6. assurance verdict / iteration / must-fix category를 저장

### Phase 3

7. `gido harness scaffold` 설계
8. 작업 유형별 기본 패턴 템플릿 생성

---

## 8. 결론

revfactory/harness의 핵심 가치는 GIDO가 이미 잘하는 실행 규율을 대체하는 데 있지 않다. 진짜 가치는 **협업 구조를 설계 가능한 대상으로 올려놓는 메타 관점**에 있다.

정리하면:

- **GIDO harness는 운영 엔진이다.**
- **revfactory/harness는 팀 설계 엔진이다.**
- 두 시스템은 경쟁보다 결합 가치가 크다.

가장 좋은 적용 방식은 GIDO의 supervisor/intake/delivery/assurance/review 체계를 유지한 채,

- execution pattern 명시화,
- 구조화된 실행 로그,
- topology-aware decision,
- review-driven harness evolution

을 추가하는 것이다.

이 방향이면 GIDO는 단순한 작업 라우터를 넘어, **자기 진화하는 운영 하네스**로 확장될 수 있다.
