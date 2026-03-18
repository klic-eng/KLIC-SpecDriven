# Sponte 메트릭 체계 재설계

> 코드/스펙 양 트랙의 메트릭을 복합 서브메트릭 가중합 구조로 통일하고, 포화 감지 프레임워크를 추가한다.

## 문제

1. **포화(saturation)**: design_quality 메트릭이 55점에서 25라운드 동안 꼼짝 안 함. CSS/JS hard ceiling으로 기울기가 없어서 Sponte가 개선 방향을 못 찾음.
2. **veritas 비대칭**: spec 트랙은 `veritas_spec.rs`에 구조화된 평가가 있지만 code 트랙은 "bash 스크립트 아무거나 던지기" 수준.
3. **단일 메트릭 한계**: 현실 프로젝트는 테스트/린트/성능/커버리지가 동시에 중요. 하나의 숫자로는 측정 불가.

## 구현 단계

> Contra/Ratio 리뷰 반영: 근본 원인(crash, 포화 원인 미파악)을 먼저 해결한 후 복합 메트릭을 도입한다.

### Phase 1: 즉시 수정 (근본 원인 해결)

| # | 수정 | 파일 | 효과 |
|---|------|------|------|
| 1 | `crash_pattern` 정밀화: `error\|failed\|exception` → `^error\[\|FATAL\|panic` | metric_definition.toml | CRASH false positive 50%+ 제거 |
| 2 | 서브메트릭 부분 실패 정책: 해당 서브메트릭 0점 처리 (CRASH 아님) | veritas.rs | 4배 CRASH 증가 방지 |
| 3 | debug 프리셋 `<target>` → setup 시 사용자 입력으로 치환 | presets.rs, setup.rs | Frozen Metric 원칙 준수 |
| 4 | "포화 불가" 주장 삭제 → "포화 가능성 감소" + 포화 감지로 보완 | 설계문서 | 정직한 기대치 설정 |

Phase 1 검증 후 Phase 2 진행 여부 결정.

### Phase 2: 복합 메트릭 구현 (아래 설계 전체)

---

## 설계

### 1. metric_definition.toml 새 포맷: `[[sub_metrics]]`

양 트랙 모두 동일한 구조. 서브메트릭 N개의 가중합으로 복합 점수 산출.

```toml
[metric]
name = "project_quality"
direction = "higher_is_better"
keep_threshold = 0.0

[[sub_metrics]]
name = "test_pass"
command = "cargo test 2>&1 | tail -1"
extract_pattern = 'ok. (\d+) passed'
weight = 0.35
scale = "linear"
max_value = 200.0       # 정규화 상한 (200개 통과 = 100점)

[[sub_metrics]]
name = "lint_clean"
command = "cargo clippy 2>&1 | grep -c 'warning' || echo 0"
extract_pattern = '(\d+)'
weight = 0.25
scale = "inverse"
inverse_factor = 5.0    # 경고 1개당 5점 감점, 최저 0
inverse_baseline = 100.0

[[sub_metrics]]
name = "build_time"
command = "cargo build --release 2>&1 | grep 'Finished'"
extract_pattern = '(\d+\.\d+)s'
weight = 0.20
scale = "inverse"
inverse_factor = 1.0    # 초당 1점 감점
inverse_baseline = 60.0 # 60초 기준 (60초 이상 = 0점)

[[sub_metrics]]
name = "coverage"
command = "cargo llvm-cov --json 2>&1"
extract_pattern = '"line_percent": (\d+\.\d+)'
weight = 0.20
scale = "linear"
max_value = 100.0       # 이미 % 이므로 100
```

### 2. scale 유형

| scale | 의미 | 공식 | 기본값 |
|-------|------|------|--------|
| `linear` | 높을수록 좋음 | `min(value / max_value × 100, 100)` | `max_value = 100.0` |
| `inverse` | 낮을수록 좋음 | `max(0, inverse_baseline - value × inverse_factor)` | `inverse_baseline = 100.0`, `inverse_factor = 1.0` |

두 유형 모두 **0~100 연속 범위**로 정규화 → 단일 메트릭 대비 포화 가능성 감소.
단, 개별 서브메트릭은 여전히 상한(100)/하한(0)에서 포화 가능. 포화 감지(섹션 7)로 보완.

**필드 기본값 규칙:**
- `max_value`: 미지정 시 `100.0` (이미 0~100 범위인 %, 점수 등)
- `inverse_baseline`: 미지정 시 `100.0`
- `inverse_factor`: 미지정 시 `1.0`

### 3. 복합 점수 산출

```
composite_score = Σ (sub_metric_score × weight) / Σ weight
```

가중치 합이 1.0이 아니어도 자동 정규화. `veritas.rs`의 공유 엔진이 양 트랙에서 사용.

**서브메트릭 부분 실패 정책:**
- 어떤 서브메트릭의 커맨드 실행 실패 또는 extract_pattern 매칭 실패 시 → 해당 서브메트릭 **0점** 처리 (CRASH 아님)
- 경고 출력: `⚠ sub_metric 'coverage' 추출 실패: 0점 처리`
- 가중합 산출 시 실패한 서브메트릭의 weight도 포함 (실질적 감점 효과)
- **전체 서브메트릭이 모두 실패**한 경우에만 CRASH 판정

### 4. guard vs sub_metrics 관계

| 구분 | 역할 | 판정 시점 | 효과 |
|------|------|----------|------|
| `[[sub_metrics]]` | **점수 산출** — 복합 메트릭 계산 | KEEP/DISCARD 판정용 | 점수 비교로 KEEP 결정 |
| `[[guards]]` | **절대 제한** — 넘으면 무조건 DISCARD | KEEP 판정 후 | KEEP이어도 guard 위반 → DISCARD |

**공존 규칙:**
- sub_metrics가 있든 없든 guards는 독립적으로 동작
- sub_metrics = "이 방향으로 개선하라" (기울기)
- guards = "이 선은 넘지 마라" (hard limit)
- 예: 번들 크기를 줄이되(sub_metrics), 테스트 통과율 95% 아래로 내려가면 안 됨(guard)

### 5. 하위 호환

기존 단일 메트릭 TOML (`[metric]` + `[commands]`)도 그대로 동작:
- `[[sub_metrics]]`가 없으면 → 기존 단일 메트릭 경로 (현행 veritas_code.rs 로직)
- `[[sub_metrics]]`가 있으면 → 새 복합 메트릭 경로

기존 setup으로 만든 트랙이 깨지지 않음.

### 6. SubMetricDef 구조체 명세

```rust
// metric.rs에 추가

#[derive(Debug, Deserialize, Clone)]
pub struct SubMetricDef {
    pub name: String,
    pub command: String,
    pub extract_pattern: String,
    pub weight: f64,
    pub scale: String,                      // "linear" | "inverse"
    #[serde(default = "default_max_value")]
    pub max_value: f64,                     // linear용, 기본 100.0
    #[serde(default = "default_inverse_baseline")]
    pub inverse_baseline: f64,              // inverse용, 기본 100.0
    #[serde(default = "default_inverse_factor")]
    pub inverse_factor: f64,                // inverse용, 기본 1.0
}

fn default_max_value() -> f64 { 100.0 }
fn default_inverse_baseline() -> f64 { 100.0 }
fn default_inverse_factor() -> f64 { 1.0 }
```

### 7. 공유 엔진 위치: `veritas.rs`

```rust
// veritas.rs에 추가

pub struct SubMetricResult {
    pub name: String,
    pub raw_value: f64,
    pub normalized_score: f64,  // 0~100
    pub weight: f64,
}

/// 서브메트릭 N개를 실행하고 가중합 복합 점수를 산출.
/// veritas_code.rs와 veritas_spec.rs 양쪽에서 호출.
///
/// **커맨드 캐시**: 동일한 command 문자열을 가진 서브메트릭은 1번만 실행하고
/// 출력을 캐시하여 재사용한다. (sql/api/skill 프리셋처럼 같은 벤치마크에서
/// 여러 패턴을 추출하는 경우 실행 시간을 N분의 1로 줄임)
pub fn evaluate_sub_metrics(
    sub_metrics: &[SubMetricDef],
    working_dir: &Path,
    timeout_seconds: u64,
) -> Result<(f64, Vec<SubMetricResult>), String> {
    // 1. command별로 그룹핑
    // 2. 고유 command만 실행, 출력을 HashMap<command, output>에 캐시
    // 3. 각 서브메트릭에서 캐시된 출력으로 extract_pattern 적용
    // 4. normalize_score → 가중합 산출
}

/// raw value를 0~100으로 정규화.
fn normalize_score(value: f64, scale: &str, max_value: f64,
    inverse_baseline: f64, inverse_factor: f64) -> f64;
```

**커맨드 캐시 예시:**
```
sql 프리셋: 3개 서브메트릭, 전부 같은 "python eval/run_benchmark.py"
→ 커맨드 1번 실행 → 출력에서 3개 패턴 추출
→ 실행 시간: 3× → 1× (66% 절감)
```

- `veritas_code.rs`: sub_metrics 있으면 `evaluate_sub_metrics()` 호출, 없으면 기존 로직
- `veritas_spec.rs`: TODO 제거 → `evaluate_sub_metrics()` 호출 (spec 전용 하드코딩 삭제)
- 양 트랙 완전 동일한 평가 엔진

### 7. 포화 감지

#### setup 시점: 메트릭 사전 검증

`gido sponte setup` 완료 후 자동 실행:

1. **측정 가능 검증**: 각 서브메트릭 커맨드 1회 실행 → 값 추출 성공?
2. **결정성 검증**: 3회 실행 → 변동 < 1%?
3. **기울기 검증**: 추출 값이 0 또는 max_value에 고착되어 있지 않은지?

실패 시 경고 출력 + 계속 진행할지 물어봄.

#### run 중 실시간: 포화 감지

기존 resilience.rs 확장:

```rust
pub struct SaturationDetector {
    pub window_size: u32,           // 최근 N라운드 관찰 (기본 5)
    pub score_tolerance: f64,       // 점수 변동 허용치 (기본 0.5)
}

impl SaturationDetector {
    /// 최근 window_size 라운드의 점수가 모두 tolerance 이내면 포화
    pub fn is_saturated(&self, recent_scores: &[f64]) -> bool;

    /// 어떤 서브메트릭이 0 또는 100에 고착되어 있는지 분석
    pub fn find_stuck_sub_metrics(&self, sub_scores: &[(String, f64)]) -> Vec<String>;
}
```

포화 감지 시:
- `eprintln!("⚠ 포화 감지: 최근 5라운드 점수 변동 < 0.5")`
- 전략 사이클 조기 트리거 (기존 Contra → Radix)
- Contra에게 "어떤 서브메트릭이 고착됐는지" 정보 전달

### 8. 프리셋 재설계 (10개: 코드 9 + 스펙 1)

모든 프리셋은 `command` + `extract_pattern` 필수.

#### frontend

```toml
[[sub_metrics]]
name = "lint_errors"
command = "npx stylelint 'src/**/*.css' 2>&1 | grep -c 'error' || echo 0"
extract_pattern = '(\d+)'
weight = 0.30
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 10.0

[[sub_metrics]]
name = "accessibility"
command = "npx axe-cli src/index.html --json 2>&1"
extract_pattern = '"violations": (\d+)'
weight = 0.25
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 10.0

[[sub_metrics]]
name = "performance"
command = "npx lighthouse --output=json --quiet 2>&1"
extract_pattern = '"performance": (\d+\.?\d*)'
weight = 0.25
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "bundle_size"
command = "du -sb dist/ 2>&1 | cut -f1"
extract_pattern = '(\d+)'
weight = 0.20
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 0.0001   # bytes → KB 환산 후 감점
```

#### build

```toml
[[sub_metrics]]
name = "build_time"
command = "cargo build --release 2>&1 | grep 'Finished'"
extract_pattern = '(\d+\.\d+)s'
weight = 0.35
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 1.0

[[sub_metrics]]
name = "bundle_size"
command = "du -sb target/release/ 2>&1 | cut -f1"
extract_pattern = '(\d+)'
weight = 0.30
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 0.00001

[[sub_metrics]]
name = "test_pass"
command = "cargo test 2>&1 | tail -1"
extract_pattern = 'ok. (\d+) passed'
weight = 0.25
scale = "linear"
max_value = 200.0

[[sub_metrics]]
name = "warnings"
command = "cargo build 2>&1 | grep -c 'warning' || echo 0"
extract_pattern = '(\d+)'
weight = 0.10
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 5.0
```

#### test-coverage

```toml
[[sub_metrics]]
name = "line_coverage"
command = "cargo llvm-cov --json 2>&1"
extract_pattern = '"line_percent": (\d+\.\d+)'
weight = 0.40
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "branch_coverage"
command = "cargo llvm-cov --json 2>&1"
extract_pattern = '"branch_percent": (\d+\.\d+)'
weight = 0.30
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "test_count"
command = "cargo test 2>&1 | tail -1"
extract_pattern = 'ok. (\d+) passed'
weight = 0.15
scale = "linear"
max_value = 500.0

[[sub_metrics]]
name = "test_speed"
command = "cargo test 2>&1 | grep 'finished'"
extract_pattern = 'in (\d+\.\d+)s'
weight = 0.15
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 1.0
```

#### fix

```toml
[[sub_metrics]]
name = "error_count"
command = "cargo build 2>&1 | grep -c '^error\\[' || echo 0"
extract_pattern = '(\d+)'
weight = 0.50
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 20.0

[[sub_metrics]]
name = "warning_count"
command = "cargo build 2>&1 | grep -c 'warning' || echo 0"
extract_pattern = '(\d+)'
weight = 0.25
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 5.0

[[sub_metrics]]
name = "test_pass"
command = "cargo test 2>&1 | tail -1"
extract_pattern = 'ok. (\d+) passed'
weight = 0.25
scale = "linear"
max_value = 200.0
```

#### debug

```toml
[[sub_metrics]]
name = "target_test"
command = "cargo test <target> 2>&1 | grep -c 'test result: ok' || echo 0"
extract_pattern = '(\d+)'
weight = 0.60
scale = "linear"
max_value = 1.0

[[sub_metrics]]
name = "regression"
command = "cargo test 2>&1 | tail -1"
extract_pattern = 'ok. (\d+) passed'
weight = 0.40
scale = "linear"
max_value = 200.0
```

> `code_change` (git diff 기반) 제거: Corpus 커밋 시점에 따라 `HEAD~1`의 의미가 달라져
> Frozen Metric 원칙 "결정적: 같은 입력에 같은 결과" 위반. weight를 target_test/regression에 재분배.

#### sql

```toml
[[sub_metrics]]
name = "execution_time"
command = "python eval/run_benchmark.py 2>&1"
extract_pattern = 'execution_time_ms: (\d+\.?\d*)'
weight = 0.40
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 0.01

[[sub_metrics]]
name = "result_accuracy"
command = "python eval/run_benchmark.py 2>&1"
extract_pattern = 'accuracy: (\d+\.?\d*)'
weight = 0.35
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "plan_cost"
command = "python eval/run_benchmark.py 2>&1"
extract_pattern = 'plan_cost: (\d+\.?\d*)'
weight = 0.25
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 0.001
```

#### api

```toml
[[sub_metrics]]
name = "response_time"
command = "python eval/api_benchmark.py 2>&1"
extract_pattern = 'avg_response_ms: (\d+\.?\d*)'
weight = 0.35
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 0.1

[[sub_metrics]]
name = "success_rate"
command = "python eval/api_benchmark.py 2>&1"
extract_pattern = 'success_rate: (\d+\.?\d*)'
weight = 0.30
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "test_pass"
command = "python eval/api_benchmark.py 2>&1"
extract_pattern = 'test_pass_rate: (\d+\.?\d*)'
weight = 0.25
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "error_rate"
command = "python eval/api_benchmark.py 2>&1"
extract_pattern = 'error_rate: (\d+\.?\d*)'
weight = 0.10
scale = "inverse"
inverse_baseline = 100.0
inverse_factor = 10.0
```

#### skill

```toml
[[sub_metrics]]
name = "test_pass_rate"
command = "python eval/skill_eval_runner.py 2>&1"
extract_pattern = 'pass_rate: (\d+\.?\d*)'
weight = 0.40
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "edge_case"
command = "python eval/skill_eval_runner.py 2>&1"
extract_pattern = 'edge_case_rate: (\d+\.?\d*)'
weight = 0.30
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "format"
command = "python eval/skill_eval_runner.py 2>&1"
extract_pattern = 'format_score: (\d+\.?\d*)'
weight = 0.20
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "no_crash"
command = "python eval/skill_eval_runner.py 2>&1"
extract_pattern = 'no_crash_rate: (\d+\.?\d*)'
weight = 0.10
scale = "linear"
max_value = 100.0
```

#### prompt

```toml
[[sub_metrics]]
name = "quality_score"
command = "python eval/prompt_eval.py 2>&1"
extract_pattern = 'quality_score: (\d+\.?\d*)'
weight = 0.40
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "format_match"
command = "python eval/prompt_eval.py 2>&1"
extract_pattern = 'format_match: (\d+\.?\d*)'
weight = 0.30
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "consistency"
command = "python eval/prompt_eval.py 2>&1"
extract_pattern = 'consistency: (\d+\.?\d*)'
weight = 0.30
scale = "linear"
max_value = 100.0
```

#### spec (스펙 트랙)

```toml
[[sub_metrics]]
name = "trust_plus"
command = "gido spec validate --trust5 --json 2>&1"
extract_pattern = '"score": (\d+\.?\d*)'
weight = 0.35
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "ears_compliance"
command = "gido spec validate --ears --json 2>&1"
extract_pattern = '"compliance_rate": (\d+\.?\d*)'
weight = 0.25
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "completeness"
command = "gido analyze gap --json 2>&1"
extract_pattern = '"completeness": (\d+\.?\d*)'
weight = 0.25
scale = "linear"
max_value = 100.0

[[sub_metrics]]
name = "constitution"
command = "gido check compliance --json 2>&1"
extract_pattern = '"pass_rate": (\d+\.?\d*)'
weight = 0.15
scale = "linear"
max_value = 100.0
```

### 9. 서브메트릭 개별 점수 기록

복합 점수만 기록하면 "어떤 축이 올랐고 어떤 축이 떨어졌는지" 모른다.
Contra가 전략을 분석하려면 서브메트릭별 점수가 필요하다.

```rust
// results.rs — ExperimentResult 확장
pub struct ExperimentResult {
    // ... 기존 필드
    pub metric_value: f64,                          // 복합 점수
    pub sub_scores: Option<Vec<SubScoreEntry>>,     // 서브메트릭별 점수 (신규)
}

pub struct SubScoreEntry {
    pub name: String,
    pub raw_value: f64,
    pub normalized_score: f64,
}
```

**experiment_results.jsonl 예시:**
```json
{
  "experiment_id": "R5",
  "metric_value": 72.5,
  "sub_scores": [
    {"name": "test_pass", "raw_value": 150, "normalized_score": 75.0},
    {"name": "lint_clean", "raw_value": 3, "normalized_score": 85.0},
    {"name": "build_time", "raw_value": 25.3, "normalized_score": 74.7},
    {"name": "coverage", "raw_value": 58.2, "normalized_score": 58.2}
  ],
  "status": "KEEP"
}
```

**포화 감지 연동**: `find_stuck_sub_metrics()`가 이 데이터를 읽어서 N라운드 연속 동일한 서브메트릭을 식별.

**Contra 연동**: 전략 사이클에서 서브메트릭 추이를 요약하여 Contra에게 전달:
```
test_pass: 75→75→75 (고착)
lint_clean: 85→90→92 (개선 중)
build_time: 74→74→73 (미미한 개선)
coverage: 58→58→58 (고착)
→ 포화 의심: test_pass, coverage
```

### 10. 수정 파일

| 파일 | 변경 |
|------|------|
| `sponte/metric.rs` | `SubMetricDef` 구조체, `MetricConfig.sub_metrics` 필드 |
| `sponte/veritas.rs` | `evaluate_sub_metrics()` 공유 엔진 + `SubMetricResult` + `normalize_score()` + 커맨드 캐시 |
| `sponte/veritas_code.rs` | sub_metrics 있으면 공유 엔진 호출, 없으면 기존 로직 |
| `sponte/veritas_spec.rs` | TODO 제거 → 공유 엔진 호출 |
| `sponte/orchestrator.rs` | sub_metrics 분기 + 서브메트릭 결과를 session에 기록 |
| `sponte/results.rs` | `ExperimentResult`에 `sub_scores` 필드 추가 |
| `sponte/presets.rs` | 10개 프리셋 전부 `sub_metrics` 기반 재설계 |
| `sponte/scaffold.rs` | `[[sub_metrics]]` TOML 생성 |
| `sponte/saturation.rs` | **신규** — 포화 감지 엔진 (서브메트릭 고착 분석) |
| `sponte/resilience.rs` | 포화 감지 트리거 연동 |
| `sponte/dispatch.rs` | Contra 프롬프트에 서브메트릭 추이 포함 |
| `commands/sponte/setup.rs` | 메트릭 사전 검증 + 서브메트릭 인터뷰 |

### 10. Frozen Metric 원칙 준수

- Level 0 (meta_eval): 불변
- Level 1.5 (eval/metric_definition.toml): setup 시 고정, 실험 중 수정 불가
- 가중치 변경 = 사람 승인 필요 (Outer Loop가 자동 변경하지 않음)
- 포화 감지 시 "알려주되 멋대로 바꾸지 않는다"
