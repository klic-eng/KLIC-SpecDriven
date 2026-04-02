# Self-Evolving Code Framework Design

**Date**: 2026-04-01
**Status**: Approved
**Language Stack**: Frontend TypeScript + Backend Rust (Library/SDK)

---

## 1. Vision

코드가 외부 개입 없이 스스로 판단하고, 스스로를 재작성하는 **Embedded Self-Evolution Framework**.

"10명으로 설계했는데, 자기가 알아서 100명을 커버하도록 코드가 진화한다."

---

## 2. Referenced Projects & Academic Foundations

### 2.1 Referenced Projects

| Project | Key Takeaway | Our Integration |
|---------|-------------|-----------------|
| **pi-autoresearch** (davebcn87) | Keep improvements, revert regressions 루프 | Harness의 KEEP/DISCARD 판정 |
| **reflexion-fusion** (JakeB-5) | Blind evaluation gate, 사용자 승인 배포 | Approval Gate 계층 |
| **pretext** (chenglou) | Ground Truth 기반 검증, AI-friendly iteration | Oracle (참조 구현) 패턴 |
| **MUSE** (KLIC-Specdriven) | 진화 임계값 (500+, 95%+), Instinct→Skill→Rule | Evolution Thresholds + 점진적 진화 |
| **SPONTE** (KLIC-Specdriven) | Retrieval Reasoning, KEEP/DISCARD/CRASH, Belief Update | Ratio/Veritas/Corpus/Radix/Contra 에이전트 |

### 2.2 Academic Foundations

| Paper | Concept | Application |
|-------|---------|-------------|
| **Darwin Godel Machine (DGM)** | 경험적 검증 기반 자기 개선 | KEEP/DISCARD 루프 |
| **Hyperagents (DGM-H)** | Task Agent + Meta Agent 분리 | Corpus(Task) + Radix(Meta) |
| **GVU Operator** | Frozen Metric 계층 | Level 0/1/2 판정 계층 |
| **SAGE** | 검증된 전략 패턴 축적 | Knowledge에 Confirmed Patterns |
| **Autonomic Computing (IBM)** | MAPE-K 루프 | 기본 프레임워크 (확장) |

---

## 3. Architecture

```
┌─────────────────────────────────────────────────────┐
│                 Application Code                     │
│       #[evolvable] / evolvable()로 래핑된 함수들      │
└───────────────────────┬─────────────────────────────┘
                        │
┌───────────────────────▼─────────────────────────────┐
│              Self-Evolving Runtime                    │
│                                                      │
│  ┌────────────────────────────────────────────┐      │
│  │  MUSE Layer (진화 엔진)                     │      │
│  │  ├─ SOUL: 컴포넌트 정체성 + SLA 정의         │      │
│  │  ├─ Thresholds: 500+ 발생, 95%+ 신뢰도      │      │
│  │  ├─ Evolution: Parameter → Strategy → Code  │      │
│  │  └─ Memory: Instincts + Skills + Rules      │      │
│  └──────────────────┬─────────────────────────┘      │
│                     │                                │
│  ┌──────────────────▼─────────────────────────┐      │
│  │  SPONTE Layer (실험 루프)                   │      │
│  │  ├─ Ratio: Retrieval Reasoning 가설 생성    │      │
│  │  ├─ Corpus: LLM 코드 생성                   │      │
│  │  ├─ Veritas: KEEP/DISCARD/CRASH 판정 (Rust) │      │
│  │  │   Level 0: Oracle (절대 불변)            │      │
│  │  │   Level 1: SLA (전략 수정 가능)          │      │
│  │  │   Level 2: 생성 코드 (실험 대상)         │      │
│  │  ├─ Belief Update: Facts/Rejected/Bad Pat.  │      │
│  │  ├─ Radix: 메타 진화 (전략+메트릭 재정의)   │      │
│  │  └─ Contra: 진동 감지 + 강제 방향 전환      │      │
│  └──────────────────┬─────────────────────────┘      │
│                     │                                │
│  ┌──────────────────▼─────────────────────────┐      │
│  │  EXECUTION Layer (런타임)                   │      │
│  │  ├─ Harness: 6-Stage Pipeline + Oracle     │      │
│  │  ├─ Hot-Swap: Rust trait / TS Proxy        │      │
│  │  └─ Canary: 점진적 배포 + 자동 롤백         │      │
│  └────────────────────────────────────────────┘      │
└──────────────────────────────────────────────────────┘
```

---

## 4. SDK Interface

### 4.1 Rust (crate: `evolvable-core`)

```rust
use evolvable_core::prelude::*;

// 함수를 evolvable로 래핑
#[evolvable(
    sla = { max_latency_ms = 100, max_error_rate = 0.01 },
    risk = "low",  // low=자동승인, high=인간승인
    oracle = "reference_implementation"  // 참조 구현
)]
async fn handle_request(req: Request) -> Result<Response, Error> {
    process_single(req).await
}

// Oracle: 느리지만 항상 정확한 참조 구현
async fn reference_implementation(req: Request) -> Result<Response, Error> {
    // 100% 정확하지만 느린 구현
}

// 진화 런타임 초기화
let runtime = EvolutionRuntime::builder()
    .llm(LLMProvider::Claude { api_key: env("ANTHROPIC_API_KEY") })
    .knowledge_store(KnowledgeStore::Sqlite("evolution.db"))
    .harness(HarnessConfig {
        sandbox_timeout: Duration::from_secs(5),
        shadow_runs: 100,
        regression_threshold: 0.05,
    })
    .build()?;

runtime.start().await?;
```

### 4.2 TypeScript (package: `@evolvable/react`)

```typescript
import { evolvable, EvolutionProvider } from '@evolvable/react'

// Provider로 앱 감싸기
<EvolutionProvider config={{
  llm: { provider: 'claude', apiKey: process.env.ANTHROPIC_API_KEY },
  backend: 'ws://localhost:8080',  // Rust Core Engine
}}>
  <App />
</EvolutionProvider>

// 컴포넌트를 evolvable로 래핑
const DataList = evolvable(
  function DataList({ users }: { users: User[] }) {
    return users.map(u => <UserCard key={u.id} user={u} />)
  },
  {
    sla: { maxRenderMs: 16, maxErrorRate: 0.001 },
    risk: 'low',
    oracle: referenceDataList,  // 참조 구현
    description: 'Renders user list with virtualization fallback'
  }
)
```

### 4.3 Design Principles

| Principle | Implementation |
|-----------|---------------|
| **Minimal Intrusion** | Decorator/wrapper 한 줄로 기존 코드에 삽입 |
| **Same Interface** | 래핑된 함수는 원본과 동일한 시그니처 |
| **Incremental Adoption** | 일부 함수만 evolvable로 지정 가능 |
| **Language-Independent Core** | Rust 엔진은 gRPC/WebSocket으로 TS SDK와 통신 |
| **Cross-Language Knowledge** | SQLite 기반 공유 지식 베이스 |

---

## 5. Harness Pipeline (6-Stage Quality Gate)

```
LLM이 생성한 코드
       │
       ▼
┌─────────────────────────────────────┐
│  Stage 1: 정적 검증 (ms)             │
│  ├─ Rust: cargo check + clippy       │
│  ├─ TS: tsc --noEmit + eslint        │
│  └─ Contract (pre/post conditions)   │
│                                      │
│  Stage 2: Oracle 비교 (ms)           │
│  ├─ 생성 코드 vs 참조 구현 출력 비교  │
│  ├─ 구조적 동등성 검사               │
│  └─ 통과율 ≥ 99%                     │
│                                      │
│  Stage 3: 샌드박스 실행 (초)         │
│  ├─ Rust: WASM 샌드박스 (wasmtime)   │
│  ├─ TS: Worker Thread + vm context   │
│  └─ 100개 샘플 입력으로 실행          │
│                                      │
│  Stage 4: 성능 벤치마크              │
│  ├─ 레이턴시 회귀 탐지 (<5% 허용)    │
│  ├─ 메모리 사용량 비교               │
│  └─ 스루풋 측정                      │
│                                      │
│  Stage 5: 보안 스캔                  │
│  ├─ 알려진 취약점 패턴 탐지          │
│  ├─ 비정상적 시스템 호출 차단        │
│  └─ 네트워크/파일 접근 제한          │
│                                      │
│  Stage 6: 카나리아 배포              │
│  ├─ 1% 트래픽으로 먼저 적용         │
│  ├─ 에러율 모니터링 (5분)           │
│  └─ 이상 시 자동 롤백               │
└─────────────────────────────────────┘
```

### Oracle Pattern (from Pretext)

Pretext가 브라우저의 폰트 엔진을 Ground Truth로 사용하듯이, 각 evolvable 함수는 **참조 구현(Oracle)**을 가집니다:

- Oracle은 느리지만 **항상 정확**한 구현
- 생성된 코드는 Oracle과 비교하여 정확성 검증
- Oracle 자체는 Level 0 (절대 불변, 어떤 에이전트도 수정 불가)

---

## 6. Agent Roles (from SPONTE)

### 6.1 Corpus (Task Agent)

**역할**: LLM을 호출하여 대안 코드/전략을 생성

```
입력: 현재 코드 + 메트릭 + Knowledge + Ratio의 가설
출력: 대안 코드 (Rust trait impl / TS function)
```

### 6.2 Ratio (Analyst)

**역할**: Retrieval Reasoning으로 근거 기반 가설 생성

```
1. Knowledge의 Confirmed Facts, Bad Patterns 읽기
2. Bad Patterns 최우선 확인 (반복 실패 방지)
3. [RN] 태그로 근거 인용하여 가설 생성
4. Belief Update: KEEP→Confirmed, DISCARD→Rejected, CRASH→Bad Patterns
```

**가설 상태 머신**:
```
[proposed] → [testing:RN] → (Confirmed Facts 또는 Rejected Hypotheses)
```

### 6.3 Veritas (Verifier — Rust)

**역할**: LLM 없이 Rust 코드로 판정 (비용 $0)

| 판정 | 기준 | 액션 |
|------|------|------|
| **KEEP** | 메트릭 개선됨 | git commit 유지 |
| **DISCARD** | 메트릭 개선 없음/악화 | git reset --hard HEAD~1 |
| **CRASH** | 실행 실패/타임아웃 | git reset + Bad Patterns 기록 |

**판정 계층** (from GVU):
- Level 0: Oracle (절대 불변)
- Level 1: SLA/전략 (Radix만 수정 가능)
- Level 2: 생성 코드 (Corpus가 실험)

### 6.4 Radix (Meta Agent)

**역할**: 전략 + 메트릭 정의 자체를 재설계

- 진화가 정체(plateau) 시 개입
- 메트릭 정의(metric_definition.toml) 수정 가능
- Level 1 계층 수정 권한

### 6.5 Contra (Oscillation Guard)

**역할**: 진동(oscillation) 감지 + 강제 방향 전환

- 동일 패턴이 3회 연속 DISCARD → 강제로 새 방향 탐색
- 진화 루프가 수렴하지 않고 발산하는 경우 조기 종료

---

## 7. MUSE Evolution Layer

### 7.1 Evolution Thresholds

MUSE의 엄격한 임계값 채택:

| 기준 | 값 | 설명 |
|------|-----|------|
| **최소 발생 횟수** | 500+ | 패턴이 500회 이상 관찰되어야 진화 허용 |
| **최소 신뢰도** | 95%+ | 신뢰도 95% 이상만 진화 |
| **최소 개선율** | 5%+ | 5% 미만 개선은 노이즈로 간주 |

### 7.2 Gradual Evolution (Instinct → Skill → Rule → Hook)

```
Level 1: Parameter Tuning (즉시, 무해)
  예: 타임아웃 100ms → 200ms, 리트라 3→5, 캐시 TTL 조정

Level 2: Strategy Selection (초 단위, 낮은 위험)
  예: 순차 처리 → 배치 처리, 단일 쿼리 → 병렬 쿼리

Level 3: Code Generation (분 단위, 높은 위험)
  예: 새로운 구현체 생성, 알고리즘 교체

Level 4: Architecture Change (시간 단위, 최고 위험)
  예: 동기→비동기 전환, 데이터 구조 변경
```

위험도가 높을수록:
- 더 많은 Harness 단계 통과 필요
- 카나리아 비율 더 낮게 (0.1%)
- 인간 승인 필수

### 7.3 Component SOUL

각 evolvable 컴포넌트는 자신의 정체성을 가집니다:

```rust
struct ComponentSoul {
    name: String,
    sla: SlaConfig,
    evolution_level: EvolutionLevel,  // Parameter / Strategy / Code
    total_invocations: u64,
    total_evolutions: u64,
    confidence: f64,  // 0.0 ~ 1.0
    risk_category: RiskCategory,  // Low / Medium / High
}
```

---

## 8. Knowledge Store

```
┌──────────────────────────────────────┐
│           Knowledge Store (SQLite)     │
│                                       │
│  evolutions (진화 이력)               │
│  ├─ id, component_name, timestamp     │
│  ├─ trigger: {metric, threshold, actual}│
│  ├─ generated_code                    │
│  ├─ harness_result: {stage, pass/fail}│
│  ├─ verdict: KEEP | DISCARD | CRASH   │
│  ├─ before_metrics, after_metrics     │
│  ├─ reasoning_tags: [RN] 참조 목록    │
│  └─ status: applied | rejected | reverted │
│                                       │
│  confirmed_patterns (성공 패턴)       │
│  ├─ problem_type: "high_latency"      │
│  ├─ solution_pattern: "batch+cache"   │
│  ├─ success_rate: 0.94                │
│  ├─ occurrence_count: 500+            │
│  └─ applicable_context: {...}         │
│                                       │
│  rejected_hypotheses (기각된 가설)    │
│  ├─ hypothesis_text                   │
│  ├─ rejection_reason                  │
│  ├─ delta: metric change              │
│  └─ round: N                          │
│                                       │
│  bad_patterns (실패 패턴)             │
│  ├─ pattern_description               │
│  ├─ failure_count                     │
│  ├─ last_failure_round                │
│  └─ contexts: [...]                   │
│                                       │
│  oracles (참조 구현)                  │
│  ├─ component_name                    │
│  ├─ input_samples: [...]              │
│  └─ expected_outputs: [...]           │
└──────────────────────────────────────┘
```

---

## 9. Hot-Swap Mechanism

### 9.1 Rust — Trait Object Replacement

```rust
// 내부적으로 Arc<RwLock<dyn Evolvable>>로 관리
// 핫스왭 시: 기존 호출이 완료될 때까지 대기 후 교체 (lock-free handoff)
runtime.swap_implementation(
    "handle_request",
    new_implementation,  // Harness를 통과한 새 코드
).await?;
```

### 9.2 TypeScript — Proxy + Dynamic Import

```typescript
// evolvable() 래퍼가 내부적으로 Proxy로 관리
// 핫스왭 시: Proxy가 자동으로 새 구현으로 라우팅
evolutionRuntime.swap('DataList', newComponent)
```

---

## 10. Approval Gate

| Risk Level | Auto-Approval | Human Approval | Canary |
|------------|--------------|----------------|--------|
| **Low** (Parameter tuning) | Yes | No | 10% |
| **Medium** (Strategy change) | Yes | No | 1% |
| **High** (Code generation) | No | Yes | 0.1% |
| **Critical** (Architecture) | No | Yes + 2 reviewers | 0.01% |

---

## 11. Complete Evolution Cycle Example

**시나리오**: 10명 동시 사용자 → 100명 필요

```
1. MONITOR: handle_request의 p99 레이턴시 100ms → 350ms 증가 감지

2. RATIO (Retrieval Reasoning):
   - Confirmed Facts: [R12] 단일 스레드 처리, [R15] 커넥션 풀 없음
   - Bad Patterns: [R8] 파일 잠금 시도 → CRASH (3회)
   - 가설: "connection pool + 배치 처리 도입"
   - State: [proposed]

3. CORPUS (LLM 코드 생성):
   - 현재 코드 + 메트릭 + Ratio 가설 + Knowledge 제공
   - LLM이 connection_pool.rs 생성

4. VERITAS (6-Stage Harness):
   Stage 1: cargo check + clippy → PASS
   Stage 2: Oracle 비교 100/100 입력 → 100% 일치 → PASS
   Stage 3: WASM 샌드박스 실행 → PASS
   Stage 4: 레이턴시 350ms → 45ms → PASS (개선!)
   Stage 5: 보안 스캔 → PASS
   Stage 6: 1% 카나리아 5분 → 안정 → PASS

5. VERDICT: KEEP

6. BELIEF UPDATE:
   - Confirmed Facts: "connection pool + batch로 87% 레이턴시 감소" [R16]
   - Useful Patterns: "커넥션 풀은 동시성 문제에 94% 효과"

7. APPROVAL: risk="medium" → 자동 승인

8. EXECUTOR: 핫스왭 완료

9. KNOWLEDGE: 성공 패턴 기록, occurrence_count++
```

---

## 12. Package Structure

```
evolvable-core/           # Rust crate
├── src/
│   ├── lib.rs            # Public API
│   ├── runtime.rs        # EvolutionRuntime
│   ├── monitor.rs        # Metric collection
│   ├── analyzer.rs       # Anomaly detection
│   ├── generator.rs      # LLM dispatch (Corpus)
│   ├── ratio.rs          # Retrieval Reasoning
│   ├── veritas.rs        # KEEP/DISCARD/CRASH (Rust, $0)
│   ├── harness/
│   │   ├── pipeline.rs   # 6-Stage Pipeline
│   │   ├── oracle.rs     # Oracle comparison
│   │   ├── sandbox.rs    # WASM sandbox
│   │   ├── benchmark.rs  # Performance regression
│   │   ├── security.rs   # Vulnerability scan
│   │   └── canary.rs     # Gradual rollout
│   ├── executor.rs       # Hot-swap mechanism
│   ├── knowledge/
│   │   ├── store.rs      # SQLite Knowledge DB
│   │   ├── belief.rs     # Belief Update logic
│   │   └── patterns.rs   # Pattern matching
│   ├── muse/
│   │   ├── soul.rs       # Component identity
│   │   ├── thresholds.rs # Evolution thresholds
│   │   └── evolution.rs  # Gradual evolution levels
│   ├── contra.rs         # Oscillation detection
│   ├── radix.rs          # Meta-evolution
│   └── approval.rs       # Approval gate
├── Cargo.toml
└── tests/

@evolvable/react/         # TypeScript npm package
├── src/
│   ├── index.ts          # Public API
│   ├── provider.tsx      # EvolutionProvider
│   ├── evolvable.tsx     # evolvable() wrapper
│   ├── proxy.ts          # Proxy-based hot-swap
│   ├── monitor.ts        # Performance monitoring
│   ├── client.ts         # WebSocket client to Rust core
│   └── types.ts          # Type definitions
├── package.json
└── tests/
```

---

## 13. Testing Strategy

### 13.1 Unit Tests

- 각 Harness Stage 독립 테스트
- Veritas 판정 로직 (KEEP/DISCARD/CRASH)
- Knowledge Belief Update
- Hot-swap 메커니즘
- Oscillation detection (Contra)

### 13.2 Integration Tests

- 전체 진화 사이클 (Monitor → Ratio → Corpus → Veritas → Executor)
- Oracle 비교 정확성
- 카나리아 배포 + 롤백
- Knowledge 축적 + Ratio Retrieval Reasoning

### 13.3 E2E Tests

- "10명 → 100명" 부하 증가 시나리오
- 프론트엔드 컴포넌트 자가치유 시나리오
- 장기 진화 루프 안정성 (100+ 라운드)

### 13.4 Coverage Target: 80%+

---

## 14. Security Considerations

- LLM이 생성한 코드는 **절대 프로덕션에서 직접 실행하지 않음**
- 모든 생성 코드는 6-Stage Harness를 거침
- Oracle은 Level 0 (절대 불변, 어떤 에이전트도 수정 불가)
- 판정 계층 격리: 자기 위 계층을 건드리지 않음
- 보안 스캔: 알려진 취약점 패턴, 비정상적 시스템 호출 탐지
- API 키는 환경 변수로만 제공 (하드코딩 금지)
- Knowledge DB는 로컬 SQLite (외부 전송 없음)

---

## 15. Limitations & Future Work

### Current Limitations

1. LLM API 비용 지속 발생 (Corpus, Ratio)
2. 생성 코드 품질은 LLM 모델 성능에 종속
3. Oracle 작성 부담 (개발자가 참조 구현을 제공해야)
4. Rust 핫스왭은 trait object 범위로 제한됨 (전체 아키텍처 변경 불가)

### Future Work

1. **HyEvo**: 워크플로우 자체의 진화 (Ratio→Corpus→Veritas 순서 변형)
2. **Latent-Y**: Tool Creation Mode — 기존 도구로 불가 시 새 도구 자율 생성
3. **Cross-Track Transfer**: spec↔code 양방향 학습 전이
4. **Distributed Evolution**: 여러 노드에서 병렬 실험
5. **LLM-Free Mode**: Knowledge만으로 진화 (LLM 호출 없이)
