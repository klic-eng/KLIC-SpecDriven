# Sponte Research-First Experimental Framework

> **목표**: Sponte 실험 사이클에 research(사전 조사) 단계를 추가하고, 4그룹 비교 프레임워크를 구축하여 "연구 단계가 실제로 얼마나 기여하는가"를 정량화
>
> **기간**: 2주 | **의존성**: Sponte 기존 (ratio/corpus/veritas/contra/radix/modus), Copula (persistent memory) | **철학적 배경**: [LERTAF](https://philarchive.org/rec/LERTAF) (Simulation vs Instantiation 구분)

---

## 1. 문제 정의

### 현재 Sponte의 한계

Sponte의 실험 사이클은 이미 잘 설계됨:
```
ratio(가설) → modus(도전) → corpus(구현) → veritas(판정) → ratio(업데이트)
```

하지만 **ratio가 가설을 생성할 때 사용할 수 있는 정보가 제한적**:

| 현재 ratio의 입력 | 제한점 |
|---|---|
| `memory.md` (이전 실험 결과) | 이 프로젝트의 경험만 참고 가능 |
| `goal.md` (목표/범위) | "무엇을 개선할 것인가"에 대한 방향만 |
| `recent_results` (최근 실험) | "어떤게 실패했는가"에 대한 역방향만 |

**없는 것**:
- 문제 유형 분류 (compute-bound? memory-bound? IO-bound? scheduler?)
- 유사 문제/해결 사례 (다른 코드베이스, 논문, 공식 문서)
- 외부 지식 기반의 근거 (왜 이 접근이 효과적인지)

### 논문의 프레임 (LERTAF)

LERTAF의 "Simulation vs Instantiation" 구분을 Sponte에 적용:

| LERTAF 개념 | Sponte 대응 |
|---|---|
| Simulation (기호 조작 재현) | 코드/로그만 보고 수정 (research 없음) |
| Instantiation (내재적 경험) | 문제를 이해하고 근거를 바탕으로 수정 |
| Abstraction Fallacy | "테스트 통과 = 품질 보장"이라는 지도-영토 혼동 |
| 관찰자 의존성 | `health_score`가 실제 프로젝트 건강도를 반영하는지? |

---

## 2. 설계 원칙

| 원칙 | 설명 |
|---|---|
| **최소 침습** | 기존 ratio/corpus/veritas 흐름을 변경하지 않음. research는 새 에이전트로 삽입 |
| **A/B 비교 가능** | `program.md` 플래그 하나로 research on/off 전환 |
| **지표 분리** | "최종 개선율"과 "연구 품질/병목 진단 정확도"를 별도 측정 |
| **감사 가능** | 어떤 자료를 참고했는지 `session.md`에 기록 |
| **Copula 통합** | research 결과를 Copula에 저장하여 다음 세션에 재사용 |
| **Leakage 방지** | research 단계에서 benchmark 정답이나 유사 문제 풀이 금지 |

---

## 3. 아키텍처

### 3-1. 수정된 실험 사이클

```
research(사전 조사)     ← NEW
  │
  ├─ 문제 분류 (compute/memory/IO/scheduler/misconfig)
  ├─ 관련 자료 탐색 (코드/이슈/문헌)
  ├─ 가설 초안 (근거 + 방향)
  │
ratio(가설 정제)       ← 기존 (research 결과를 입력으로 받음)
  │
  ├─ Retrieval Reasoning (research 결과 인용)
  ├─ Hypothesis (research 기반 가설)
  │
modus(가설 도전)       ← 기존
  │
corpus(구현)            ← 기존
  │
veritas(판정)            ← 기존
  │
ratio(belief update)    ← 기존
```

### 3-2. 4그룹 비교 프레임워크

```
┌─────────────────────────────────────────────────────────────┐
│              Comparison Runner (신규)                        │
│                                                             │
│  Group A: No-Research     research=false  memory=false       │
│  Group B: Repo-Only       research=true   memory=false       │
│  Group C: Repo+Literature research=true   memory=false       │
│  Group D: Full            research=true   memory=true        │
│                                                             │
│  각 그룹: N회 반복 (권장 3회)                               │
│  결과: 평균/표준편차/수렴                                   │
└─────────────────────────────────────────────────────────────┘
```

---

## 4. 신규 컴포넌트

### 4-1. `sponte:research` 에이전트 (dispatch.rs)

**새 파일**: `GIDO/src/sponte/research.rs`

```rust
/// Research phase output — consumed by ratio
pub struct ResearchOutput {
    /// 문제 분류
    pub bottleneck: BottleneckClassification,
    /// 참고한 자료 목록
    pub sources: Vec<ResearchSource>,
    /// 근거 기반 가설 초안
    pub preliminary_hypothesis: String,
    /// 연구에 소요된 토큰 수 (비용 지표)
    pub tokens_used: usize,
    /// 연구에 소요된 시간 (ms)
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BottleneckClassification {
    ComputeBound,
    MemoryBandwidthBound,
    IOBound,
    SchedulerBound,
    Misconfiguration,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchSource {
    pub source_type: ResearchSourceType,
    pub location: String,
    pub relevance_score: f64,
    pub key_finding: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ResearchSourceType {
    Codebase,      // 프로젝트 코드 파일
    Issue,         // GitHub/GitLab 이슈
    Documentation, // 공식 문서, README
    Literature,    // 논문, arXiv
    Memory,        // Copula 이전 실험 케이스
}
```

### 4-2. Research 프롬프트 (dispatch.rs)

```rust
pub fn build_research_prompt(
    program_md: &str,
    mem_summary: &str,
    track: &str,
    recent_hypothesis: Option<&str>,  // 실패한 직전 가설 (있으면)
) -> String {
    // research=true일 때만 호출
    // - 문제 분류: 어떤 유형인지 진단
    // - 자료 탐색: 코드/이슈/문헌/Copula 검색
    // - 가설 초안: 근거와 함께
    // - Budget: 15-20 tool calls
}
```

### 4-3. 수정된 ratio 프롬프트

```rust
pub fn build_ratio_prompt(
    mem: &Memory,
    program_md: &str,
    recent_results_summary: &str,
    round: u32,
    research_output: Option<&ResearchOutput>,  // NEW
) -> String {
    // 기존 프롬프트에 추가:
    // ## Research Findings (research=true인 경우)
    // - Bottleneck: {classification}
    // - Key sources: {sources}
    // - Preliminary hypothesis: {preliminary}
}
```

### 4-4. program.md 확장

```toml
# 기존 필드 유지
target = "..."
metric_command = "..."

# 신규: Research 설정
[research]
enabled = true
allowed_sources = ["codebase", "issues", "documentation", "literature", "memory"]
max_sources = 10
max_tokens = 4000

# 신규: 비교 그룹 (Comparison Runner 전용)
[comparison]
enabled = false
groups = ["no-research", "repo-only", "repo-literature", "full"]
repetitions = 3
```

---

## 5. 신규 지표 (efficiency.rs 확장)

### 5-1. 병목 진단 정확도

```rust
/// research 단계의 병목 분류가 실제와 일치하는지 평가.
/// veritas 판정 후, 실제 병목 유형과 비교.
///
/// 측정 시점: research→corpus→veritas 완료 후
///
/// Input: research.bottleneck, veritas 결과로 추론한 실제 병목
/// Output: 0.0 (완전 틀림) ~ 1.0 (정확)
pub fn diagnosis_accuracy(
    predicted: &BottleneckClassification,
    actual: &BottleneckClassification,
) -> f64
```

실제 병목은 어떻게 결정?
- **Compute**: metric command 실행 시간이 wall-clock의 80%+ 차지
- **Memory**: memory usage가 memory limit의 80%+ 접근
- **IO**: disk I/O wait time이 전체 시간의 30%+
- **Misconfiguration**: 기본값 변경만으로 메트릭 개선이 2x+

### 5-2. 구현 효율

```rust
/// 코드 변경량 대비 성능 개선. 작고 효과적인 변경인지 측정.
///
/// Input: diff stats (lines changed), metric before/after
/// Output: 개선률 / lines_changed (높을수록 효율적)
pub fn change_efficiency(
    lines_added: usize,
    lines_removed: usize,
    metric_before: f64,
    metric_after: f64,
) -> f64
```

### 5-3. 연구 효율

```rust
/// 첫 번 유효 가설(KEEP)에 도달하기까지의 비용.
///
/// Output: tokens, rounds, wall_time
pub fn research_efficiency(
    experiments: &[ExperimentRecord],
) -> ResearchEfficiency
```

### 5-4. 3회 반복 분산

```rust
/// 같은 설정으로 3회 반복 실행한 결과의 분산.
/// 낮을수록 재현성 높음.
///
/// Output: coefficient_of_variation (표준편차/평균)
pub fn reproducibility(
    scores: &[f64],
) -> f64
```

---

## 6. Comparison Runner

### 6-1. 구조

**새 파일**: `GIDO/src/sponte/comparison.rs`

```rust
pub struct ComparisonConfig {
    pub groups: Vec<ComparisonGroup>,
    pub repetitions: usize,  // 그룹당 반복 횟수 (권장 3)
    pub output_dir: PathBuf,
}

pub struct ComparisonGroup {
    pub name: String,
    pub research: bool,
    pub memory: bool,
    pub max_rounds: u32,
}

pub struct ComparisonResult {
    pub group_name: String,
    pub runs: Vec<GroupRun>,
    pub avg_score: f64,
    pub std_dev: f64,
    pub avg_rounds: f64,
    pub diagnosis_accuracy: f64,
    pub change_efficiency: f64,
    pub research_efficiency: Option<ResearchEfficiency>,
}

pub struct ComparisonReport {
    pub target: String,
    pub timestamp: String,
    pub results: Vec<ComparisonResult>,
    pub ranking: Vec<String>,  // best → worst
}
```

### 6-2. 실행 흐름

```
gido sponte compare --target "optimize-throughput"

1. 각 그룹의 goal.md 생성 (research/memory 플래그만 다름)
2. 각 그룹 × 반복횟수 만큼 sponte run 실행
3. 결과 수집:
   - 최종 점수, 라운드 수, 병목 진단 정확도, 구현 효율, 연구 효율
4. 비교 리포트 생성 (표 + 랭킹)
5. Copula에 비교 결과 저장 (audit trail)
```

### 6-3. CLI

```bash
# 4그룹 비교 (3회 반복)
gido sponte compare --target "optimize-throughput"

# 특정 그룹만
gido sponte compare --target "optimize-throughput" --groups no-research,full

# 반복 횟수 변경
gido sponte compare --target "optimize-throughput" --repetitions 5

# 결과 보고서
gido sponte compare-report --target "optimize-throughput"
```

---

## 7. Copula 연동

### 7-1. Research 결과 저장

research 단계에서 참고한 자료를 Copula에 자동 저장:

```rust
/// Research 결과를 Copula에 저장
async fn save_research_to_copula(
    store: &CopulaStore,
    research: &ResearchOutput,
    project: &str,
) -> Result<(), String> {
    // 각 source를 Copula 노드로 저장
    for source in &research.sources {
        let node = CopulaNode {
            id: format!("gido://copula/research/{}", source.location),
            label: source.key_finding.chars().take(80).collect(),
            node_type: match source.source_type {
                ResearchSourceType::Codebase => NodeType::Pattern,
                ResearchSourceType::Issue => NodeType::Bug,
                ResearchSourceType::Documentation => NodeType::Rule,
                ResearchSourceType::Literature => NodeType::Decision,
                ResearchSourceType::Memory => NodeType::Experiment,
            },
            // ...
        };
        store.add_node(&node).await?;
    }
}
```

### 7-2. 이전 실험 케이스 재사용 (memory=true)

```rust
/// Copula에서 유사 실험 케이스 검색
async fn search_similar_cases(
    store: &CopulaStore,
    bottleneck: &BottleneckClassification,
    current_context: &str,
) -> Vec<CopulaNode> {
    // 1. 같은 병목 유형의 실험 노드 검색
    // 2. 유사한 컨텍스트의 노드 검색
    // 3. relevance 순 정렬 후 top N 반환
}
```

---

## 8. 허용 자료 범위 (Leakage 방지)

research 단계에서 참고할 수 있는 자료:

| 자료 | 허용 | 금지 |
|------|------|------|
| 프로젝트 소스 코드 | ✅ | — |
| GitHub/GitLab 이슈 | ✅ | — |
| 공식 문서, README | ✅ | — |
| 논문, arXiv | ✅ | — |
| StackOverflow | ✅ | — |
| Copula 이전 실험 | ✅ | — |
| **Benchmark 정답** | ❌ | leakage |
| **유사 문제/풀이** | ❌ | leakage |
| **LLM이 생성한 해답** | ❌ | leakage |

이 규칙은 research 프롬프트에 명시하여 에이전트가 준수하도록 강제.

---

## 9. 파일 변경 목록

| 파일 | 변경 유형 | 설명 |
|------|----------|------|
| `src/sponte/research.rs` | 신규 | Research 에이전트 + 타입 정의 |
| `src/sponte/dispatch.rs` | 수정 | `build_research_prompt` 추가, ratio에 research 입력 전달 |
| `src/sponte/efficiency.rs` | 수정 | `diagnosis_accuracy`, `change_efficiency`, `research_efficiency`, `reproducibility` 추가 |
| `src/sponte/comparison.rs` | 신규 | Comparison Runner + Report |
| `src/sponte/mod.rs` | 수정 | research/comparison 모듈 pub |
| `src/sponte/scaffold.rs` | 수정 | `program.md`에 `[research]`, `[comparison]` 섹션 파싱 |
| `src/sponte/session.rs` | 수정 | `ExperimentRecord`에 research 필드 추가 |
| `src/sponte/report.rs` | 수정 | 비교 리포트 출력 |
| `src/commands/sponte/compare.rs` | 신규 | `gido sponte compare` CLI |

---

## 10. 수용 기준

- [ ] `sponte run --research` 가설 생성 시 research 단계 선행
- [ ] `sponte run --no-research` 기존과 동일 동작 (회귀)
- [ ] `gido sponte compare` 4그룹 × 3회 반복 실행
- [ ] 병목 진단 정확도 지표 산출
- [도입] 구현 효율 지표 산출
- [도입] 연구 효율 지표 산출
- [도입] 3회 반복 분산 지표 산출
- [ ] Research 결과가 Copula에 자동 저장
- [ ] `memory=true` 시 Copula 유사 케이스 검색
- [ ] Leakage 방지: benchmark 정답/유사 문제 금지 규칙 준수
- [ ] `cargo test` 전체 통과
- [ ] `cargo clippy -- -D warnings` 통과 (copula+sponte)

---

## 11. 실험 프로토콜 (Gemma/vllm/mlx 과제에 적용)

### Phase 1: 기준선 (1주)
- `gido sponte run --track code --no-research` × 3회
- 현재 Sponte 성능 베이스라인 확보

### Phase 2: Research-First (1주)
- `gido sponte compare --target "optimize-throughput"`
- 4그룹 × 3회 = 12런
- 각 지표 비교

### Phase 3: 분석 + 논문
- 결과 비교 분석
- MemGPT/Mem0/Springdrift 설계 포인트와 대조
- Copula memory 재사용 효과 검증

---

## 12. 이 설계가 만족해야 하는 것

> Sponte는 본질적으로 "AI가 스스로 실험을 설계하고 실행하는 시스템"입니다.
> research 단계를 추가하는 것은, 그 실험 설계의 품질을 높이는 것.
> 하지만 "어떤 자료를 보고 가설을 세우는가"를 측정하지 않으면,
> research 단계가 실제로 기여하는지 증명할 수 없습니다.
> 이 설계의 핵심은 **"측정 가능하게 만드는 것"**입니다.
