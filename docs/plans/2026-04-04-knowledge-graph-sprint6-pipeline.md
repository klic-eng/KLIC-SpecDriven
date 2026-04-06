# Sprint 6-light: Sponte 확장 + 토큰 예산

> **기간**: 1주 | **출처**: Sponte 오케스트레이터 확장 (UA 독립적)
> **상태**: draft | **선행 조건**: Sprint 4b 완료
>
> **설계 원칙**: 새로운 `pipeline/` 모듈을 만들지 않고,
> 기존 `sponte/orchestrator.rs`(30KB)를 확장하여 `gido analyze full` 구현.
> Ratio가 지적한 대로 `dispatch.rs`는 프롬프트 빌더이므로 병렬 실행은 `parallel.rs`를 사용.
>
> **v2 수정** (2026-04-05): `AtomicF64` → `AtomicU64` + CAS 루프.
> `std::sync::atomic`에 `AtomicF64` 미존재.
> 기존 `sponte/orchestrator.rs`(30KB)를 확장하여 `gido analyze full` 구현.
> Ratio가 지적한 대로 `dispatch.rs`는 프롬프트 빌더이므로 병렬 실행은 `parallel.rs`를 사용.

## 목표

1. `gido analyze full` — 전체 분석 원샷 명령어 (Sponte 기반)
2. `gido analyze full --dry-run` — LLM 호출 없이 비용 추정
3. `TokenBudget` 구조체로 토큰 사용량 추적 및 제한
4. 증분 분석 (`gido analyze incremental`)

## 기존 Sponte 재사용 매핑

| S6 기능 | Sponte 기존 모듈 | 재사용 방식 |
|---------|-----------------|------------|
| 오케스트레이션 | `sponte/orchestrator.rs` | `ExperimentContext` 패턴 확장 |
| 병렬 배치 | `sponte/parallel.rs` | `ParallelConfig` + `run_parallel()` 직접 호출 |
| 작업 큐 | `sponte/queue.rs` | `WorkerTask`/`Queue` 재사용 |
| 상태 관리 | `sponte/mem.rs` | `Memory` 구조체 패턴 참조 |
| git 상태 | `sponte/orchestrator.rs` | `get_current_commit_hash()` 재사용 |

**주의**: `sponte/dispatch.rs`는 프롬프트 빌더이므로 재사용 대상에서 제외.
`sponte/metric.rs`는 설정 로더이므로 진행률 추적에는 부적합.

## 작업 목록

### S6L-01: TokenBudget 구조체

**파일**: `GIDO/src/commands/analyze/budget.rs` (신규, pipeline/ 아님)

```rust
use std::sync::atomic::{AtomicUsize, AtomicU64, Ordering};

/// 토큰 예산 — AtomicUsize + AtomicU64(CAS)로 스레드 세이프
///
/// **주의**: std에는 AtomicF64이 없으므로 AtomicU64 + f64::to_bits/from_bits 사용.
/// fetch_add은 정수 비트 연산이므로 f64에 부정확 → compare_exchange CAS 루프 사용.
pub struct TokenBudget {
    max_tokens: usize,
    max_cost_usd: f64,
    tokens_used: AtomicUsize,
    cost_bits: AtomicU64,  // f64를 비트로 저장
    warn_threshold: f64,
}

impl TokenBudget {
    pub fn new(max_tokens: usize, max_cost_usd: f64) -> Self {
        Self {
            max_tokens,
            max_cost_usd,
            tokens_used: AtomicUsize::new(0),
            cost_bits: AtomicU64::new(0.0f64.to_bits()),
            warn_threshold: 0.7,
        }
    }

    pub fn can_proceed(&self, estimated_tokens: usize, estimated_cost: f64) -> bool {
        let used = self.tokens_used.load(Ordering::Relaxed);
        let cost = f64::from_bits(self.cost_bits.load(Ordering::Relaxed));
        used + estimated_tokens <= self.max_tokens && cost + estimated_cost <= self.max_cost_usd
    }

    pub fn record(&self, input_tokens: usize, output_tokens: usize, cost_usd: f64) {
        self.tokens_used.fetch_add(input_tokens + output_tokens, Ordering::Relaxed);
        // CAS 루프로 f64에 원자적 더하기
        let mut old_bits = self.cost_bits.load(Ordering::Relaxed);
        loop {
            let old_cost = f64::from_bits(old_bits);
            let new_cost = old_cost + cost_usd;
            let new_bits = new_cost.to_bits();
            match self.cost_bits.compare_exchange_weak(
                old_bits, new_bits, Ordering::Relaxed, Ordering::Relaxed
            ) {
                Ok(_) => break,
                Err(current) => old_bits = current,
            }
        }
    }

    pub fn report(&self) -> String {
        let used = self.tokens_used.load(Ordering::Relaxed);
        let cost = f64::from_bits(self.cost_bits.load(Ordering::Relaxed));
        format!(
            "토큰: {}/{} ({:.1}%) | 비용: ${:.4}/${:.2}",
            used, self.max_tokens,
            used as f64 / self.max_tokens as f64 * 100.0,
            cost, self.max_cost_usd,
        )
    }
}

/// 기본 예산: 500K 토큰, $5.00
impl Default for TokenBudget {
    fn default() -> Self {
        Self::new(500_000, 5.0)
    }
}
```

### S6L-02: FullAnalyzeOpts CLI 정의

**파일**: `GIDO/src/cli.rs` 확장

```rust
// AnalyzeAction 열거형에 추가:
AnalyzeAction::Full {
    /// 최대 토큰 수 (기본: 500000)
    #[arg(long, default_value = "500000")]
    max_tokens: usize,
    /// 최대 비용 USD (기본: 5.0)
    #[arg(long, default_value = "5.0")]
    max_cost: f64,
    /// dry-run: 실제 LLM 호출 없이 비용만 추정
    #[arg(long)]
    dry_run: bool,
    /// 도메인 분석 포함
    #[arg(long)]
    domain: bool,
}
```

### S6L-03: handle_analyze_full 구현

**파일**: `GIDO/src/commands/analyze.rs` 확장

```rust
/// LlmClient은 트레이트가 아닌 구조체.
/// 직접 소유하여 Sponte 패턴과 동일하게 사용.
pub fn handle_analyze_full(opts: FullAnalyzeOpts) -> Result<(), String> {
    let budget = TokenBudget::new(opts.max_tokens, opts.max_cost);
    let project_dir = gido_paths::project_root()
        .ok_or("프로젝트 루트를 찾을 수 없습니다")?;
    let gido_dir = gido_paths::gido_dir();

    if opts.dry_run {
        return dry_run_estimate(&project_dir, &budget);
    }

    let llm = LlmClient::from_env()
        .map_err(|e| format!("LLM 클라이언트 생성 실패: {}", e))?;

    // Phase 1: Fingerprint (S1 활용)
    println!("Phase 1/4: 변경 감지...");
    let change_analysis = fingerprint::analyze_changes(&project_dir)
        .map_err(|e| format!("Fingerprint 분석 실패: {}", e))?;
    let decision = change_classifier::classify(&change_analysis, ...)?;

    if decision.action == UpdateAction::Skip {
        println!("변경 없음. {}", budget.report());
        return Ok(());
    }

    // Phase 2: Gap 분석 (S2 활용)
    println!("Phase 2/4: 갭 분석...");
    if !budget.can_proceed(50_000, 0.5) {
        return Err(format!("토큰 예산 부족: {}", budget.report()));
    }
    let gap_result = gap_analysis::analyze_with_budget(&project_dir, &llm, &budget)
        .map_err(|e| format!("Gap 분석 실패: {}", e))?;

    // Phase 3: 그래프 생성 (S4 활용)
    println!("Phase 3/4: 그래프 생성...");
    let graph = knowledge_graph::builder::build(&project_dir, &gap_result)
        .map_err(|e| format!("그래프 생성 실패: {}", e))?;

    // Phase 4: 정규화 + 검증 (S2 활용)
    println!("Phase 4/4: 검증...");
    let normalized = knowledge_graph::normalize::normalize_batch(graph.nodes, graph.edges);

    // 결과 저장
    let output = gido_dir.join("data").join("knowledge-graph.json");
    fs::write(&output, serde_json::to_string_pretty(&normalized)?)?;

    println!("분석 완료: {} 노드, {} 엣지", normalized.nodes.len(), normalized.edges.len());
    println!("{}", budget.report());
    Ok(())
}
```

### S6L-04: dry-run 추정

```rust
fn dry_run_estimate(project_dir: &Path, budget: &TokenBudget) -> Result<(), String> {
    let spec_count = /* .gido/specs/ 파일 수 */;
    let code_files = /* 프로젝트 내 소스 파일 수 */;
    let mapping_count = /* .gido/mappings/ 파일 수 */;

    // 대략적 토큰 추정:
    // - gap 분석: spec_count * 2000 입력 + 500 출력
    // - 그래프 빌더: code_files * 500 입력 + 200 출력
    let estimated_input = spec_count * 2000 + code_files * 500;
    let estimated_output = spec_count * 500 + code_files * 200;
    let total = estimated_input + estimated_output;
    let cost = total as f64 * 0.000003; // $3/1M 토큰 가정

    println!("dry-run 추정:");
    println!("  스펙: {}개, 코드: {}개 파일, 매핑: {}개", spec_count, code_files, mapping_count);
    println!("  예상 토큰: {} (입력: {}, 출력: {})", total, estimated_input, estimated_output);
    println!("  예상 비용: ${:.4}", cost);
    println!("  예산: {}", budget.report());

    if cost > budget.max_cost_usd {
        println!("  ⚠ 예산 초과 가능성 — --max-cost 값을 늘리세요");
    }
    Ok(())
}
```

### S6L-05: 증분 분석

```rust
/// fingerprint 기반 증분 분석
pub fn handle_analyze_incremental() -> Result<(), String> {
    let project_dir = gido_paths::project_root()
        .ok_or("프로젝트 루트를 찾을 수 없습니다")?;

    // S1의 fingerprint 비교로 변경 감지
    let decision = /* S1 fingerprint + change_classifier */;

    match decision.action {
        UpdateAction::Skip => {
            println!("변경 없음");
            Ok(())
        }
        UpdateAction::PartialUpdate => {
            println!("부분 업데이트: {} 파일 변경", decision.files_to_reanalyze.len());
            // 변경 파일 관련 스펙만 gap 분석
            handle_analyze_full(FullAnalyzeOpts::default())
        }
        UpdateAction::ArchitectureUpdate => {
            println!("아키텍처 변경 감지 — 전체 재분석 권장");
            handle_analyze_full(FullAnalyzeOpts::default())
        }
        UpdateAction::FullUpdate => {
            println!("대규모 변경 — 전체 재분석");
            handle_analyze_full(FullAnalyzeOpts::default())
        }
    }
}
```

### S6L-06: 단위 테스트

```
test_budget_can_proceed_within_limit
test_budget_blocks_when_exceeded
test_budget_records_usage
test_budget_report_format
test_dry_run_estimates_tokens
test_incremental_skips_when_no_changes
test_incremental_partial_when_cosmetic
```

## 검증 기준

- [ ] `gido analyze full`로 GIDO 프로젝트 전체 분석 성공
- [ ] `gido analyze full --dry-run`이 실제 LLM 호출 없이 비용 출력
- [ ] 토큰 예산 초과 시 graceful stop (에러 메시지 + 부분 결과)
- [ ] 증분 실행이 전체 실행 대비 시간 60%+ 절감
- [ ] 기존 `analyze gap`, `analyze sync` 명령어와 호환
- [ ] `LlmClient` 구조체 직접 사용 (Box<dyn> 아님)
- [ ] `AtomicF64` 미사용 — `AtomicU64` + `compare_exchange` CAS 루프로 f64 원자적 갱신
- [ ] Sponte 모듈에서 `parallel.rs`, `queue.rs` 패턴 재사용
- [ ] `cargo test --lib commands::analyze` 전체 통과
- [ ] **신규 `pipeline/` 모듈 생성하지 않음** (Sponte 확장으로만 구현)

## 의존성

- **선행**: Sprint 4b (그래프 빌더 + 시각화)
- **후속**: 없음 (최종 스프린트)
- **연기 항목**: S5 임베딩은 `ort` stable 후 별도 진행

## 기대 효과

| 기능 | 기존 | 개선 후 |
|------|------|---------|
| 전체 분석 | 각 명령어 개별 실행 | `gido analyze full` 원샷 |
| 비용 추정 | 없음 | `--dry-run`으로 사전 확인 |
| 토큰 관리 | 없음 | 예산 기반 자동 제한 |
| 증분 분석 | 없음 | fingerprint 기반 스마트 갱신 |

## 파일 변경 (신규 파일만)

```
GIDO/src/commands/analyze/
└── budget.rs              # ★ TokenBudget 구조체 (유일한 신규 파일)

수정 파일:
GIDO/src/commands/analyze.rs   # handle_analyze_full, handle_analyze_incremental 추가
GIDO/src/cli.rs                # AnalyzeAction::Full, AnalyzeAction::Incremental 추가
```
