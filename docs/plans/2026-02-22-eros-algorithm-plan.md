# Eros Algorithm Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Gap analyze에 디오티마 사다리(6단계 결핍 분석) + 순환 추적을 기본 동작으로 내장하고, MUSE에 결핍 패턴 학습을 통합한다.

**Architecture:** 기존 `gap.rs`의 `analyze_spec()` 반환값을 `DiotimaAnalysis`로 감싸고, `.gido/data/deficiency/`에 이벤트 소싱 방식으로 순환을 추적한다. MUSE에는 `DeficiencyLearner`를 별도 파이프라인으로 추가하여 instinct를 생성한다.

**Tech Stack:** Rust, serde/serde_json, chrono, clap

**Design Doc:** `docs/plans/2026-02-21-eros-algorithm-design.md` (v2)

---

## Phase 1: 코어 타입 정의 (새 모듈 생성)

### Task 1: DiotimaLayer enum + PREFIX_MAP

**Files:**
- Create: `GIDO/src/diotima/mod.rs`
- Create: `GIDO/src/diotima/types.rs`
- Modify: `GIDO/src/lib.rs` (모듈 등록)
- Test: `GIDO/tests/diotima_types_test.rs`

**Step 1: Write the failing test**

```rust
// GIDO/tests/diotima_types_test.rs
use gido::diotima::types::{DiotimaLayer, classify_requirement};

#[test]
fn test_classify_g_sfr_to_functional() {
    assert_eq!(classify_requirement("G-SFR-AUTH-001"), Some(DiotimaLayer::Functional));
}

#[test]
fn test_classify_g_cor_const_to_compliance_not_security() {
    // C1 해결: G-COR-CONST는 Layer 5(Compliance)로, G-COR가 아닌 곳으로
    assert_eq!(classify_requirement("G-COR-CONST-001"), Some(DiotimaLayer::Compliance));
}

#[test]
fn test_classify_g_cor_to_security() {
    assert_eq!(classify_requirement("G-COR-LIC-001"), Some(DiotimaLayer::Security));
}

#[test]
fn test_classify_g_bir_api_to_data() {
    assert_eq!(classify_requirement("G-BIR-API-001"), Some(DiotimaLayer::Data));
}

#[test]
fn test_classify_g_snr_perf_to_nonfunctional() {
    assert_eq!(classify_requirement("G-SNR-PERF-001"), Some(DiotimaLayer::NonFunctional));
}

#[test]
fn test_classify_g_snr_sec_to_security() {
    assert_eq!(classify_requirement("G-SNR-SEC-001"), Some(DiotimaLayer::Security));
}

#[test]
fn test_excluded_prefixes_return_none() {
    assert_eq!(classify_requirement("G-PMR-SCHED-001"), None);
    assert_eq!(classify_requirement("G-PSR-EDU-001"), None);
}

#[test]
fn test_unknown_prefix_returns_none() {
    assert_eq!(classify_requirement("UNKNOWN-001"), None);
}

#[test]
fn test_layer_order() {
    assert_eq!(DiotimaLayer::Functional.order(), 0);
    assert_eq!(DiotimaLayer::Data.order(), 1);
    assert_eq!(DiotimaLayer::NonFunctional.order(), 2);
    assert_eq!(DiotimaLayer::Security.order(), 3);
    assert_eq!(DiotimaLayer::Verification.order(), 4);
    assert_eq!(DiotimaLayer::Compliance.order(), 5);
}
```

**Step 2: Run test to verify it fails**

Run: `cd GIDO && cargo test --test diotima_types_test 2>&1 | head -20`
Expected: FAIL - module `diotima` not found

**Step 3: Write minimal implementation**

```rust
// GIDO/src/diotima/mod.rs
pub mod types;
```

```rust
// GIDO/src/diotima/types.rs
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum DiotimaLayer {
    Functional,      // Layer 0: G-SFR
    Data,            // Layer 1: G-DAR, G-SIR, G-UIR, G-BIR-API
    NonFunctional,   // Layer 2: G-PER, G-QUR, G-SNR-PERF, G-SNR-REL
    Security,        // Layer 3: G-SER, G-COR, G-ECR, G-SNR-SEC
    Verification,    // Layer 4: G-TER
    Compliance,      // Layer 5: G-COR-CONST, G-STR
}

impl DiotimaLayer {
    pub fn order(&self) -> u8 {
        match self {
            Self::Functional => 0,
            Self::Data => 1,
            Self::NonFunctional => 2,
            Self::Security => 3,
            Self::Verification => 4,
            Self::Compliance => 5,
        }
    }

    pub fn all_ordered() -> Vec<Self> {
        vec![
            Self::Functional,
            Self::Data,
            Self::NonFunctional,
            Self::Security,
            Self::Verification,
            Self::Compliance,
        ]
    }

    pub fn label_kr(&self) -> &'static str {
        match self {
            Self::Functional => "기능",
            Self::Data => "데이터/인터페이스",
            Self::NonFunctional => "비기능",
            Self::Security => "보안/제약",
            Self::Verification => "테스트",
            Self::Compliance => "준수",
        }
    }
}

/// 접두사→레이어 매핑 (긴 접두사 먼저 - C1 해결)
const PREFIX_MAP: &[(&str, DiotimaLayer)] = &[
    ("G-COR-CONST", DiotimaLayer::Compliance),
    ("G-BIR-API",   DiotimaLayer::Data),
    ("G-SNR-PERF",  DiotimaLayer::NonFunctional),
    ("G-SNR-REL",   DiotimaLayer::NonFunctional),
    ("G-SNR-SEC",   DiotimaLayer::Security),
    ("G-SFR",       DiotimaLayer::Functional),
    ("G-DAR",       DiotimaLayer::Data),
    ("G-SIR",       DiotimaLayer::Data),
    ("G-UIR",       DiotimaLayer::Data),
    ("G-PER",       DiotimaLayer::NonFunctional),
    ("G-QUR",       DiotimaLayer::NonFunctional),
    ("G-SER",       DiotimaLayer::Security),
    ("G-COR",       DiotimaLayer::Security),
    ("G-ECR",       DiotimaLayer::Security),
    ("G-TER",       DiotimaLayer::Verification),
    ("G-STR",       DiotimaLayer::Compliance),
];

const EXCLUDED_PREFIXES: &[&str] = &["G-PMR", "G-PSR"];

/// 요구사항 ID → 레이어 분류. 제외 대상이면 None.
pub fn classify_requirement(req_id: &str) -> Option<DiotimaLayer> {
    for prefix in EXCLUDED_PREFIXES {
        if req_id.starts_with(prefix) {
            return None;
        }
    }
    for (prefix, layer) in PREFIX_MAP {
        if req_id.starts_with(prefix) {
            return Some(*layer);
        }
    }
    None
}

// --- 분석 결과 타입 ---

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeficiencySeverity {
    Must,
    Should,
    May,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeficiencyStatus {
    Open,
    Resolved,
    NewlyDiscovered,
    Backlogged,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deficiency {
    pub id: String,
    pub layer: DiotimaLayer,
    pub category: String,
    pub description: String,
    pub severity: DeficiencySeverity,
    pub status: DeficiencyStatus,
    pub discovered_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerResult {
    pub layer: DiotimaLayer,
    pub match_rate: f64,
    pub unlocked: bool,
    pub requirement_ids: Vec<String>,
    pub missing_count: usize,
    pub matched_count: usize,
    pub is_empty: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiotimaAnalysis {
    pub spec_name: String,
    pub current_layer: u8,
    pub layers: Vec<LayerResult>,
    pub deficiencies: Vec<Deficiency>,
    pub timestamp: DateTime<Utc>,
    pub excluded_requirements: Vec<String>,
}

// --- 순환 타입 ---

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DeficiencyEventType {
    Discovered,
    Resolved,
    Escalated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeficiencyEvent {
    pub event_id: String,
    pub spec_name: String,
    pub event_type: DeficiencyEventType,
    pub deficiency: Deficiency,
    pub layer: DiotimaLayer,
    pub timestamp: DateTime<Utc>,
    pub cycle: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErosCycle {
    pub spec_name: String,
    pub cycle_number: u32,
    pub started_at: DateTime<Utc>,
    pub current_layer: DiotimaLayer,
    pub resolved_count: usize,
    pub escalated_count: usize,
    pub total_deficiencies: usize,
}

// --- 종료 정책 타입 ---

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum CycleMode {
    Active,
    Sufficient,
    Backlogged,
    Maintenance,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CycleThreshold {
    pub min_layer: DiotimaLayer,
    pub min_match_rate: f64,
    pub max_open_non_must: usize,
    pub must_requirements_rate: f64,
}

impl CycleThreshold {
    pub fn from_tier(tier: &str) -> Self {
        match tier {
            "mvp" => Self {
                min_layer: DiotimaLayer::Data,
                min_match_rate: 70.0,
                max_open_non_must: 5,
                must_requirements_rate: 100.0,
            },
            "core" => Self {
                min_layer: DiotimaLayer::Security,
                min_match_rate: 80.0,
                max_open_non_must: 3,
                must_requirements_rate: 100.0,
            },
            "product" => Self {
                min_layer: DiotimaLayer::Verification,
                min_match_rate: 85.0,
                max_open_non_must: 2,
                must_requirements_rate: 100.0,
            },
            "rfp" => Self {
                min_layer: DiotimaLayer::Compliance,
                min_match_rate: 90.0,
                max_open_non_must: 0,
                must_requirements_rate: 100.0,
            },
            _ => Self {
                min_layer: DiotimaLayer::Data,
                min_match_rate: 70.0,
                max_open_non_must: 5,
                must_requirements_rate: 100.0,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionContract {
    pub scope: Vec<String>,
    pub target_layer: DiotimaLayer,
    pub exclude_layers: Vec<DiotimaLayer>,
    pub deadline: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErosCyclePolicy {
    pub mode: CycleMode,
    pub threshold: CycleThreshold,
    pub contract: Option<CompletionContract>,
}
```

`lib.rs`에 모듈 등록:
```rust
// GIDO/src/lib.rs 에 추가
pub mod diotima;
```

**Step 4: Run test to verify it passes**

Run: `cd GIDO && cargo test --test diotima_types_test -- --nocapture`
Expected: All 9 tests PASS

**Step 5: Commit**

```bash
cd GIDO && git add src/diotima/ src/lib.rs tests/diotima_types_test.rs
git commit -m "feat(diotima): add core types - DiotimaLayer, Deficiency, ErosCycle, PREFIX_MAP"
```

---

## Phase 2: 사다리 분석 엔진

### Task 2: DiotimaAnalyzer - 레이어별 분석 + unlock 로직

**Files:**
- Create: `GIDO/src/diotima/analyzer.rs`
- Modify: `GIDO/src/diotima/mod.rs` (모듈 등록)
- Test: `GIDO/tests/diotima_analyzer_test.rs`

**Step 1: Write the failing test**

```rust
// GIDO/tests/diotima_analyzer_test.rs
use gido::diotima::analyzer::DiotimaAnalyzer;
use gido::diotima::types::DiotimaLayer;

/// 테스트용 요구사항 생성 헬퍼
fn mock_requirements() -> Vec<(String, String, bool)> {
    // (id, priority, is_matched)
    vec![
        ("G-SFR-AUTH-001".into(), "MUST".into(), true),
        ("G-SFR-AUTH-002".into(), "MUST".into(), true),
        ("G-SFR-AUTH-003".into(), "SHOULD".into(), false),
        ("G-DAR-USER-001".into(), "MUST".into(), true),
        ("G-SER-AUTH-001".into(), "MUST".into(), false),
        ("G-SER-AUTH-002".into(), "SHOULD".into(), false),
    ]
}

#[test]
fn test_layer0_functional_analysis() {
    let reqs = mock_requirements();
    let analysis = DiotimaAnalyzer::analyze("test-spec", "core", &reqs);

    let layer0 = &analysis.layers[0];
    assert_eq!(layer0.layer, DiotimaLayer::Functional);
    assert_eq!(layer0.matched_count, 2);
    assert_eq!(layer0.missing_count, 1);
    // 2/3 = 66.7% → below 70% → Layer 1 should NOT unlock
    assert!(!analysis.layers[1].unlocked || layer0.match_rate >= 70.0);
}

#[test]
fn test_empty_layer_auto_unlocks() {
    // 요구사항에 G-PER, G-QUR 없음 → Layer 2 is_empty → 자동 100%
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-DAR-001".into(), "MUST".into(), true),
        // Layer 2 비기능: 없음
        ("G-SER-001".into(), "MUST".into(), true),
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "rfp", &reqs);

    let layer2 = &analysis.layers[2]; // NonFunctional
    assert!(layer2.is_empty);
    assert_eq!(layer2.match_rate, 100.0);
    assert!(layer2.unlocked); // 자동 통과
}

#[test]
fn test_excluded_requirements_tracked() {
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-PMR-SCHED-001".into(), "SHOULD".into(), false),
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "mvp", &reqs);
    assert!(analysis.excluded_requirements.contains(&"G-PMR-SCHED-001".to_string()));
}

#[test]
fn test_current_layer_reflects_highest_unlocked() {
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-SFR-002".into(), "MUST".into(), true),
        ("G-SFR-003".into(), "MUST".into(), true),  // 100% → Layer 1 unlock
        ("G-DAR-001".into(), "MUST".into(), true),   // 100% → Layer 2 unlock
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "rfp", &reqs);
    // Layer 0: 100%, Layer 1: 100% → current should be at least 2
    assert!(analysis.current_layer >= 2);
}

#[test]
fn test_tier_limits_analysis_scope() {
    // MVP 티어: Layer 1까지만 의미 있음
    let reqs = vec![
        ("G-SFR-001".into(), "MUST".into(), true),
        ("G-TER-001".into(), "MUST".into(), false), // Layer 4 → MVP에서 범위 외
    ];
    let analysis = DiotimaAnalyzer::analyze("test-spec", "mvp", &reqs);
    let threshold = gido::diotima::types::CycleThreshold::from_tier("mvp");
    // Layer 4는 MVP 목표(Layer 1) 범위 밖
    assert!(DiotimaLayer::Verification.order() > threshold.min_layer.order());
}
```

**Step 2: Run test to verify it fails**

Run: `cd GIDO && cargo test --test diotima_analyzer_test 2>&1 | head -20`
Expected: FAIL - module `analyzer` not found

**Step 3: Write minimal implementation**

```rust
// GIDO/src/diotima/analyzer.rs
use super::types::*;
use chrono::Utc;
use std::collections::HashMap;

const UNLOCK_THRESHOLD: f64 = 70.0;

pub struct DiotimaAnalyzer;

impl DiotimaAnalyzer {
    /// 요구사항 목록에서 디오티마 사다리 분석 수행
    /// reqs: Vec<(req_id, priority, is_matched)>
    pub fn analyze(
        spec_name: &str,
        tier: &str,
        reqs: &[(String, String, bool)],
    ) -> DiotimaAnalysis {
        let mut layer_reqs: HashMap<DiotimaLayer, Vec<(&str, &str, bool)>> = HashMap::new();
        let mut excluded = Vec::new();

        // 1. 요구사항을 레이어별로 분류
        for (id, priority, matched) in reqs {
            match classify_requirement(id) {
                Some(layer) => {
                    layer_reqs
                        .entry(layer)
                        .or_default()
                        .push((id.as_str(), priority.as_str(), *matched));
                }
                None => {
                    excluded.push(id.clone());
                }
            }
        }

        // 2. 각 레이어 분석 (순서대로)
        let mut layers = Vec::new();
        let mut prev_unlocked = true; // Layer 0은 항상 unlock

        for layer in DiotimaLayer::all_ordered() {
            let reqs_in_layer = layer_reqs.get(&layer).cloned().unwrap_or_default();
            let is_empty = reqs_in_layer.is_empty();
            let matched_count = reqs_in_layer.iter().filter(|(_, _, m)| *m).count();
            let missing_count = reqs_in_layer.len() - matched_count;
            let match_rate = if is_empty {
                100.0
            } else {
                (matched_count as f64 / reqs_in_layer.len() as f64) * 100.0
            };

            let unlocked = prev_unlocked;
            let requirement_ids: Vec<String> = reqs_in_layer
                .iter()
                .map(|(id, _, _)| id.to_string())
                .collect();

            layers.push(LayerResult {
                layer,
                match_rate,
                unlocked,
                requirement_ids,
                missing_count,
                matched_count,
                is_empty,
            });

            // 다음 레이어의 unlock 여부 결정
            prev_unlocked = unlocked && match_rate >= UNLOCK_THRESHOLD;
        }

        // 3. current_layer 결정 (unlocked된 가장 높은 레이어에서 미충족인 곳)
        let current_layer = layers
            .iter()
            .filter(|l| l.unlocked && l.match_rate < 100.0)
            .map(|l| l.layer.order())
            .min()
            .unwrap_or_else(|| {
                // 모든 unlocked 레이어가 100%면 가장 높은 unlocked 레이어
                layers
                    .iter()
                    .filter(|l| l.unlocked)
                    .map(|l| l.layer.order())
                    .max()
                    .unwrap_or(0)
            });

        // 4. 결핍 목록 생성
        let mut deficiencies = Vec::new();
        for (id, priority, matched) in reqs {
            if !matched {
                if let Some(layer) = classify_requirement(id) {
                    let severity = match priority.as_str() {
                        "MUST" | "SHALL" => DeficiencySeverity::Must,
                        "SHOULD" => DeficiencySeverity::Should,
                        _ => DeficiencySeverity::May,
                    };
                    deficiencies.push(Deficiency {
                        id: format!("DEF-{}", id),
                        layer,
                        category: id.split('-').take(2).collect::<Vec<_>>().join("-"),
                        description: format!("{} 미구현", id),
                        severity,
                        status: DeficiencyStatus::NewlyDiscovered,
                        discovered_at: Utc::now(),
                        resolved_at: None,
                    });
                }
            }
        }

        DiotimaAnalysis {
            spec_name: spec_name.to_string(),
            current_layer,
            layers,
            deficiencies,
            timestamp: Utc::now(),
            excluded_requirements: excluded,
        }
    }
}
```

`GIDO/src/diotima/mod.rs` 업데이트:
```rust
pub mod analyzer;
pub mod types;
```

**Step 4: Run test to verify it passes**

Run: `cd GIDO && cargo test --test diotima_analyzer_test -- --nocapture`
Expected: All 5 tests PASS

**Step 5: Commit**

```bash
cd GIDO && git add src/diotima/analyzer.rs src/diotima/mod.rs tests/diotima_analyzer_test.rs
git commit -m "feat(diotima): add DiotimaAnalyzer with layer unlock and empty-layer auto-pass"
```

---

## Phase 3: 순환 추적 저장소

### Task 3: DeficiencyStore - history.jsonl 이벤트 소싱

**Files:**
- Create: `GIDO/src/diotima/store.rs`
- Modify: `GIDO/src/diotima/mod.rs`
- Test: `GIDO/tests/diotima_store_test.rs`

**Step 1: Write the failing test**

```rust
// GIDO/tests/diotima_store_test.rs
use gido::diotima::store::DeficiencyStore;
use gido::diotima::types::*;
use tempfile::TempDir;

#[test]
fn test_append_and_load_events() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    let event = DeficiencyEvent {
        event_id: "evt-001".into(),
        spec_name: "auth".into(),
        event_type: DeficiencyEventType::Discovered,
        deficiency: Deficiency {
            id: "DEF-G-SFR-AUTH-001".into(),
            layer: DiotimaLayer::Functional,
            category: "G-SFR".into(),
            description: "인증 기능 미구현".into(),
            severity: DeficiencySeverity::Must,
            status: DeficiencyStatus::Open,
            discovered_at: chrono::Utc::now(),
            resolved_at: None,
        },
        layer: DiotimaLayer::Functional,
        timestamp: chrono::Utc::now(),
        cycle: 1,
    };

    store.append_event(&event).unwrap();
    let events = store.load_events("auth").unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].event_id, "evt-001");
}

#[test]
fn test_rebuild_current_from_history() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    // Discovered 2건
    store.append_event(&make_event("evt-1", "spec", DeficiencyEventType::Discovered, "DEF-1")).unwrap();
    store.append_event(&make_event("evt-2", "spec", DeficiencyEventType::Discovered, "DEF-2")).unwrap();

    // DEF-1 해소
    store.append_event(&make_event("evt-3", "spec", DeficiencyEventType::Resolved, "DEF-1")).unwrap();

    let current = store.rebuild_current("spec").unwrap();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].id, "DEF-2");
}

#[test]
fn test_get_cycle_info() {
    let tmp = TempDir::new().unwrap();
    let store = DeficiencyStore::new(tmp.path().to_path_buf());

    store.append_event(&make_event_with_cycle("e1", "spec", DeficiencyEventType::Discovered, "D1", 1)).unwrap();
    store.append_event(&make_event_with_cycle("e2", "spec", DeficiencyEventType::Resolved, "D1", 1)).unwrap();
    store.append_event(&make_event_with_cycle("e3", "spec", DeficiencyEventType::Escalated, "D2", 1)).unwrap();

    let cycle = store.get_current_cycle("spec").unwrap();
    assert_eq!(cycle.cycle_number, 1);
    assert_eq!(cycle.resolved_count, 1);
    assert_eq!(cycle.escalated_count, 1);
}

#[test]
fn test_should_suggest_maintenance_diminishing_returns() {
    let cycles = vec![
        make_cycle(1, 10),  // cycle 1: 10건 해소
        make_cycle(2, 5),   // cycle 2: 5건 해소 (감소)
        make_cycle(3, 2),   // cycle 3: 2건 해소 (감소)
    ];
    assert!(DeficiencyStore::should_suggest_maintenance(&cycles));
}

#[test]
fn test_should_not_suggest_maintenance_when_improving() {
    let cycles = vec![
        make_cycle(1, 2),
        make_cycle(2, 5),
        make_cycle(3, 8),
    ];
    assert!(!DeficiencyStore::should_suggest_maintenance(&cycles));
}

// --- 테스트 헬퍼 ---
fn make_event(eid: &str, spec: &str, etype: DeficiencyEventType, def_id: &str) -> DeficiencyEvent {
    make_event_with_cycle(eid, spec, etype, def_id, 1)
}

fn make_event_with_cycle(eid: &str, spec: &str, etype: DeficiencyEventType, def_id: &str, cycle: u32) -> DeficiencyEvent {
    DeficiencyEvent {
        event_id: eid.into(),
        spec_name: spec.into(),
        event_type: etype,
        deficiency: Deficiency {
            id: def_id.into(),
            layer: DiotimaLayer::Functional,
            category: "G-SFR".into(),
            description: "test".into(),
            severity: DeficiencySeverity::Must,
            status: DeficiencyStatus::Open,
            discovered_at: chrono::Utc::now(),
            resolved_at: None,
        },
        layer: DiotimaLayer::Functional,
        timestamp: chrono::Utc::now(),
        cycle,
    }
}

fn make_cycle(num: u32, resolved: usize) -> ErosCycle {
    ErosCycle {
        spec_name: "spec".into(),
        cycle_number: num,
        started_at: chrono::Utc::now(),
        current_layer: DiotimaLayer::Functional,
        resolved_count: resolved,
        escalated_count: 0,
        total_deficiencies: resolved + 2,
    }
}
```

**Step 2: Run test to verify it fails**

Run: `cd GIDO && cargo test --test diotima_store_test 2>&1 | head -20`
Expected: FAIL - module `store` not found

**Step 3: Write minimal implementation**

```rust
// GIDO/src/diotima/store.rs
use super::types::*;
use std::fs;
use std::io::{BufRead, Write};
use std::path::PathBuf;

const MAX_CYCLES: u32 = 5;
const DIMINISHING_RETURNS_WINDOW: usize = 3;

pub struct DeficiencyStore {
    base_dir: PathBuf,
}

impl DeficiencyStore {
    pub fn new(base_dir: PathBuf) -> Self {
        fs::create_dir_all(&base_dir).ok();
        fs::create_dir_all(base_dir.join("cycles")).ok();
        Self { base_dir }
    }

    pub fn from_project() -> Self {
        let dir = crate::gido_paths::data_dir().join("deficiency");
        Self::new(dir)
    }

    fn history_path(&self) -> PathBuf {
        self.base_dir.join("history.jsonl")
    }

    pub fn append_event(&self, event: &DeficiencyEvent) -> Result<(), String> {
        let line = serde_json::to_string(event).map_err(|e| e.to_string())?;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.history_path())
            .map_err(|e| e.to_string())?;
        writeln!(file, "{}", line).map_err(|e| e.to_string())
    }

    pub fn load_events(&self, spec_name: &str) -> Result<Vec<DeficiencyEvent>, String> {
        let path = self.history_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let file = fs::File::open(&path).map_err(|e| e.to_string())?;
        let reader = std::io::BufReader::new(file);
        let mut events = Vec::new();
        for line in reader.lines() {
            let line = line.map_err(|e| e.to_string())?;
            if line.trim().is_empty() { continue; }
            let event: DeficiencyEvent =
                serde_json::from_str(&line).map_err(|e| e.to_string())?;
            if event.spec_name == spec_name {
                events.push(event);
            }
        }
        Ok(events)
    }

    /// history.jsonl에서 현재 열린 결핍 재구축 (Source of Truth)
    pub fn rebuild_current(&self, spec_name: &str) -> Result<Vec<Deficiency>, String> {
        let events = self.load_events(spec_name)?;
        let mut open: std::collections::HashMap<String, Deficiency> =
            std::collections::HashMap::new();
        for event in &events {
            match event.event_type {
                DeficiencyEventType::Discovered | DeficiencyEventType::Escalated => {
                    open.insert(event.deficiency.id.clone(), event.deficiency.clone());
                }
                DeficiencyEventType::Resolved => {
                    open.remove(&event.deficiency.id);
                }
            }
        }
        Ok(open.into_values().collect())
    }

    pub fn get_current_cycle(&self, spec_name: &str) -> Result<ErosCycle, String> {
        let events = self.load_events(spec_name)?;
        let max_cycle = events.iter().map(|e| e.cycle).max().unwrap_or(1);
        let cycle_events: Vec<_> = events.iter().filter(|e| e.cycle == max_cycle).collect();
        let resolved = cycle_events
            .iter()
            .filter(|e| matches!(e.event_type, DeficiencyEventType::Resolved))
            .count();
        let escalated = cycle_events
            .iter()
            .filter(|e| matches!(e.event_type, DeficiencyEventType::Escalated))
            .count();
        Ok(ErosCycle {
            spec_name: spec_name.into(),
            cycle_number: max_cycle,
            started_at: cycle_events
                .first()
                .map(|e| e.timestamp)
                .unwrap_or_else(chrono::Utc::now),
            current_layer: cycle_events
                .last()
                .map(|e| e.layer)
                .unwrap_or(DiotimaLayer::Functional),
            resolved_count: resolved,
            escalated_count: escalated,
            total_deficiencies: cycle_events.len(),
        })
    }

    pub fn should_suggest_maintenance(cycles: &[ErosCycle]) -> bool {
        if cycles.len() < DIMINISHING_RETURNS_WINDOW {
            return false;
        }
        let recent: Vec<_> = cycles.iter().rev().take(3).collect();
        recent[0].resolved_count <= recent[1].resolved_count
            && recent[1].resolved_count <= recent[2].resolved_count
    }

    pub fn max_cycles_reached(cycle_number: u32) -> bool {
        cycle_number >= MAX_CYCLES
    }
}
```

**Step 4: Run test to verify it passes**

Run: `cd GIDO && cargo test --test diotima_store_test -- --nocapture`
Expected: All 5 tests PASS

**Step 5: Commit**

```bash
cd GIDO && git add src/diotima/store.rs src/diotima/mod.rs tests/diotima_store_test.rs
git commit -m "feat(diotima): add DeficiencyStore with event sourcing and cycle tracking"
```

---

## Phase 4: Gap Analyze 통합

### Task 4: gap.rs에 DiotimaAnalyzer 통합

**Files:**
- Modify: `GIDO/src/commands/gap.rs:388-451` (analyze_spec 함수 확장)
- Modify: `GIDO/src/commands/gap.rs:15-37` (CLI에 --flat, --json 추가)
- Test: `GIDO/tests/diotima_gap_integration_test.rs`

**Step 1: Write the failing test**

```rust
// GIDO/tests/diotima_gap_integration_test.rs
use gido::diotima::types::DiotimaLayer;

#[test]
fn test_gap_analyze_returns_diotima_analysis() {
    // 테스트용 스펙 디렉토리 생성
    let tmp = tempfile::TempDir::new().unwrap();
    let spec_dir = tmp.path();

    // requirements.md 생성
    std::fs::write(
        spec_dir.join("requirements.md"),
        r#"
## 기능 요구사항

### 🟢 **[G-SFR-AUTH-001]** MVP
WHEN 사용자가 로그인하면,
시스템은 JWT 토큰을 **MUST** 발급한다

### 🟢 **[G-SER-AUTH-001]** MVP
시스템은 비밀번호를 **MUST** 해싱한다
"#,
    ).unwrap();

    // src/ 디렉토리 (빈 구현)
    std::fs::create_dir_all(spec_dir.join("src")).unwrap();
    std::fs::write(spec_dir.join("src/auth.rs"), "fn login() {}").unwrap();

    let result = gido::commands::gap::analyze_spec(spec_dir);
    assert!(result.is_ok());

    // DiotimaAnalysis가 포함되어야 함
    let gap = result.unwrap();
    assert!(gap.diotima.is_some());
    let diotima = gap.diotima.unwrap();
    assert_eq!(diotima.layers.len(), 6);
    assert_eq!(diotima.layers[0].layer, DiotimaLayer::Functional);
}
```

**Step 2: Run test to verify it fails**

Run: `cd GIDO && cargo test --test diotima_gap_integration_test 2>&1 | head -20`
Expected: FAIL - `diotima` field does not exist on `GapAnalysisResult`

**Step 3: Write minimal implementation**

`GIDO/src/commands/gap.rs`에서 수정할 부분:

1. `GapAnalysisResult` struct에 `diotima` 필드 추가 (line 40-51):
```rust
pub struct GapAnalysisResult {
    // ... 기존 필드 유지 ...
    pub diotima: Option<crate::diotima::types::DiotimaAnalysis>,
}
```

2. `analyze_spec()` 함수 끝에 DiotimaAnalyzer 호출 추가 (line 388-451):
```rust
// analyze_spec() 함수의 return 전에 추가:
let diotima_reqs: Vec<(String, String, bool)> = requirements
    .iter()
    .map(|r| {
        let id = r.id.clone().unwrap_or_default();
        let priority = r.priority.clone();
        let matched = check_requirement_match(r, &impl_keywords);
        (id, priority, matched)
    })
    .filter(|(id, _, _)| !id.is_empty())
    .collect();

let tier = detect_tier(spec_dir); // 스펙의 tier 읽기
let diotima = crate::diotima::analyzer::DiotimaAnalyzer::analyze(
    &spec_name, &tier, &diotima_reqs,
);

// 기존 result에 diotima 추가
result.diotima = Some(diotima);
```

3. CLI에 `--flat`과 `--json` 플래그 추가 (line 15-37):
```rust
Analyze {
    name: Option<String>,
    #[arg(short, long)]
    output: Option<String>,
    #[arg(short, long)]
    verbose: bool,
    /// 레거시 평면 분석 (사다리 없이)
    #[arg(long)]
    flat: bool,
    /// JSON 출력 (CI용)
    #[arg(long)]
    json: bool,
},
```

**Step 4: Run test to verify it passes**

Run: `cd GIDO && cargo test --test diotima_gap_integration_test -- --nocapture`
Expected: PASS

**Step 5: Commit**

```bash
cd GIDO && git add src/commands/gap.rs tests/diotima_gap_integration_test.rs
git commit -m "feat(gap): integrate DiotimaAnalyzer into gap analyze as default output"
```

---

## Phase 5: Web API 하위호환 확장

### Task 5: GapAnalysisResponse 확장 (additive)

**Files:**
- Modify: `GIDO/src/commands/web/types.rs:266-288` (응답 타입 확장)
- Modify: `GIDO/src/commands/web/handlers/analysis/gap.rs:10-70` (핸들러 수정)
- Test: `GIDO/tests/web_gap_api_test.rs` (기존 테스트가 깨지지 않는지 확인)

**Step 1: Write the failing test**

```rust
// GIDO/tests/web_gap_diotima_api_test.rs
#[test]
fn test_gap_response_has_optional_diotima_fields() {
    // 기존 필드가 여전히 있는지 확인
    let response = gido::commands::web::types::GapAnalysisResponse {
        overall_rate: 85.0,
        status: gido::commands::web::types::GapStatus {
            complete: 3,
            partial: 1,
            needs_work: 0,
        },
        specs: vec![],
        diotima: None,     // 새 필드 - Optional
        cycle: None,       // 새 필드 - Optional
        policy: None,      // 새 필드 - Optional
        suggestions: None, // 새 필드 - Optional
    };

    // JSON으로 직렬화했을 때 diotima/cycle/policy가 빠져야 함 (skip_serializing_if)
    let json = serde_json::to_string(&response).unwrap();
    assert!(!json.contains("diotima"));
    assert!(!json.contains("cycle"));
    assert!(json.contains("overall_rate"));
}
```

**Step 2: Run test to verify it fails**

Run: `cd GIDO && cargo test --test web_gap_diotima_api_test 2>&1 | head -20`
Expected: FAIL - field `diotima` not found

**Step 3: Write minimal implementation**

`GIDO/src/commands/web/types.rs`에서 `GapAnalysisResponse` 수정:
```rust
#[derive(Serialize)]
pub struct GapAnalysisResponse {
    pub overall_rate: f64,
    pub status: GapStatus,
    pub specs: Vec<SpecGap>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub diotima: Option<crate::diotima::types::DiotimaAnalysis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cycle: Option<crate::diotima::types::ErosCycle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<crate::diotima::types::ErosCyclePolicy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggestions: Option<Vec<crate::diotima::types::DeficiencySuggestion>>,
}
```

`gap.rs` 웹 핸들러에서 DiotimaAnalysis를 응답에 포함하도록 수정.

**Step 4: Run test to verify it passes + 기존 테스트도 통과**

Run: `cd GIDO && cargo test --test web_gap_diotima_api_test && cargo test --test web_spec_quality_api`
Expected: 모두 PASS

**Step 5: Commit**

```bash
cd GIDO && git add src/commands/web/types.rs src/commands/web/handlers/analysis/gap.rs tests/web_gap_diotima_api_test.rs
git commit -m "feat(web): extend GapAnalysisResponse with optional diotima fields (additive)"
```

---

## Phase 6: MUSE Domain 확장

### Task 6: SpecDeficiency 도메인 추가

**Files:**
- Modify: `GIDO/src/muse/domains.rs:20-85` (Domain enum + from_keyword + Display)
- Modify: `GIDO/src/muse/evolve.rs:23-33` (exhaustive match)
- Test: `GIDO/tests/muse_domains_test.rs` (기존 테스트 확장)

**Step 1: Write the failing test**

```rust
// 기존 muse_domains_test.rs 에 추가하거나 별도 파일
#[test]
fn test_spec_deficiency_domain_from_keyword() {
    use gido::muse::domains::Domain;
    assert_eq!(Domain::from_keyword("deficiency"), Domain::SpecDeficiency);
    assert_eq!(Domain::from_keyword("gap"), Domain::SpecDeficiency);
    assert_eq!(Domain::from_keyword("missing requirement"), Domain::SpecDeficiency);
}

#[test]
fn test_spec_deficiency_domain_display() {
    use gido::muse::domains::Domain;
    assert_eq!(format!("{}", Domain::SpecDeficiency), "spec-deficiency");
}
```

**Step 2: Run to verify fails**

**Step 3: Modify `domains.rs`**

Domain enum에 `SpecDeficiency` variant 추가, `from_keyword()`에 분기 추가, Display에 arm 추가.

`evolve.rs`의 exhaustive match에도 arm 추가:
```rust
Domain::SpecDeficiency => "Spec Deficiency Analysis Skill".to_string(),
```

**Step 4: Run all MUSE tests**

Run: `cd GIDO && cargo test muse_ -- --nocapture`
Expected: All PASS (기존 + 새 테스트)

**Step 5: Commit**

```bash
cd GIDO && git add src/muse/domains.rs src/muse/evolve.rs tests/
git commit -m "feat(muse): add SpecDeficiency domain with exhaustive match updates"
```

---

## Phase 7: DeficiencyLearner

### Task 7: MUSE 결핍 패턴 학습 파이프라인

**Files:**
- Create: `GIDO/src/diotima/learner.rs`
- Modify: `GIDO/src/diotima/mod.rs`
- Test: `GIDO/tests/diotima_learner_test.rs`

**Step 1: Write the failing test**

```rust
// GIDO/tests/diotima_learner_test.rs
use gido::diotima::learner::DeficiencyLearner;
use gido::diotima::types::*;

#[test]
fn test_learn_frequent_layer_deficiency() {
    // 5개 스펙 중 4개에서 Layer 3(보안) 결핍 반복
    let events = vec![
        make_discovered("spec-1", DiotimaLayer::Security, 1),
        make_discovered("spec-2", DiotimaLayer::Security, 1),
        make_discovered("spec-3", DiotimaLayer::Security, 1),
        make_discovered("spec-4", DiotimaLayer::Security, 1),
        make_discovered("spec-5", DiotimaLayer::Functional, 1), // 다른 레이어
    ];

    let learner = DeficiencyLearner::new();
    let instincts = learner.learn_from_events(&events);

    assert!(!instincts.is_empty());
    let security_instinct = instincts.iter().find(|i| i.action.contains("G-SER"));
    assert!(security_instinct.is_some());
    assert!(security_instinct.unwrap().confidence >= 0.7);
}

#[test]
fn test_no_instinct_for_rare_patterns() {
    // 단 1건의 결핍 → instinct 생성하지 않음
    let events = vec![
        make_discovered("spec-1", DiotimaLayer::Compliance, 1),
    ];

    let learner = DeficiencyLearner::new();
    let instincts = learner.learn_from_events(&events);
    assert!(instincts.is_empty());
}

fn make_discovered(spec: &str, layer: DiotimaLayer, cycle: u32) -> DeficiencyEvent {
    DeficiencyEvent {
        event_id: format!("evt-{}-{}", spec, layer.order()),
        spec_name: spec.into(),
        event_type: DeficiencyEventType::Discovered,
        deficiency: Deficiency {
            id: format!("DEF-{}-{}", spec, layer.order()),
            layer,
            category: match layer {
                DiotimaLayer::Security => "G-SER".into(),
                DiotimaLayer::Functional => "G-SFR".into(),
                _ => "G-OTHER".into(),
            },
            description: "test deficiency".into(),
            severity: DeficiencySeverity::Must,
            status: DeficiencyStatus::Open,
            discovered_at: chrono::Utc::now(),
            resolved_at: None,
        },
        layer,
        timestamp: chrono::Utc::now(),
        cycle,
    }
}
```

**Step 2-5: Standard RED→GREEN→COMMIT cycle**

Run: `cd GIDO && cargo test --test diotima_learner_test`

Commit: `feat(diotima): add DeficiencyLearner for MUSE instinct generation from gap history`

---

## Phase 8: CLI 출력 통합

### Task 8: gap analyze 기본 출력에 사다리 표시

**Files:**
- Modify: `GIDO/src/commands/gap.rs` (출력 포매팅)
- Create: `GIDO/src/diotima/display.rs` (사다리 렌더링)
- Test: 수동 확인 (`cargo run -- analyze gap <spec>`)

**Step 1: 사다리 렌더링 함수 작성**

```rust
// GIDO/src/diotima/display.rs
use super::types::*;

pub fn render_ladder(analysis: &DiotimaAnalysis, tier: &str) -> String {
    let threshold = CycleThreshold::from_tier(tier);
    let mut lines = Vec::new();

    lines.push(format!("📊 {} ({} 티어)", analysis.spec_name, tier));
    lines.push("━".repeat(40));

    for layer_result in analysis.layers.iter().rev() {
        let order = layer_result.layer.order();
        let label = layer_result.layer.label_kr();
        let in_scope = order <= threshold.min_layer.order();

        let status = if !in_scope {
            "⬜ 범위 외".to_string()
        } else if !layer_result.unlocked {
            "⬜ 잠김".to_string()
        } else if layer_result.is_empty {
            "🟢 100% (빈 레이어)".to_string()
        } else if layer_result.match_rate >= 90.0 {
            format!("🟢 {:.0}%", layer_result.match_rate)
        } else if layer_result.match_rate >= 70.0 {
            format!("🟡 {:.0}%", layer_result.match_rate)
        } else {
            format!("🔴 {:.0}% ← 여기서 막힘", layer_result.match_rate)
        };

        lines.push(format!("  Layer {}: {:12} {}", order, label, status));
    }

    // 결핍 목록
    let open_defs: Vec<_> = analysis.deficiencies
        .iter()
        .filter(|d| matches!(d.status, DeficiencyStatus::Open | DeficiencyStatus::NewlyDiscovered))
        .collect();

    if !open_defs.is_empty() {
        lines.push(String::new());
        lines.push(format!("🔍 결핍 {}건:", open_defs.len()));
        for def in open_defs.iter().take(10) {
            lines.push(format!("  ❌ {}: {}", def.id, def.description));
        }
    }

    lines.join("\n")
}
```

**Step 2: gap.rs 출력부에서 호출**

기존 `handle_gap()` 함수에서 `--flat`이 아닐 때 `render_ladder()` 호출.

**Step 3: 수동 확인**

Run: `cd GIDO && cargo run -- analyze gap user-auth`
Expected: 사다리 형태 출력

**Step 4: Commit**

```bash
cd GIDO && git add src/diotima/display.rs src/commands/gap.rs
git commit -m "feat(gap): render diotima ladder as default output"
```

---

## Phase 9: muse suggest 통합

### Task 9: muse suggest에 결핍 패턴 출력 추가

**Files:**
- Modify: `GIDO/src/commands/muse/mod.rs` (suggest 핸들러)
- Modify: `GIDO/src/diotima/mod.rs` (DeficiencyLearner 노출)

**Step 1: muse suggest 핸들러에서 DeficiencyLearner 호출**

기존 suggest 출력 뒤에:
```rust
// 결핍 패턴 분석 (history.jsonl이 있을 때만)
let store = DeficiencyStore::from_project();
let all_events = store.load_all_events().unwrap_or_default();
if !all_events.is_empty() {
    let learner = DeficiencyLearner::new();
    let instincts = learner.learn_from_events(&all_events);
    if !instincts.is_empty() {
        println!("\n📌 스펙 결핍 패턴:");
        for inst in &instincts {
            println!("  • {} ({:.0}%)", inst.action, inst.confidence * 100.0);
        }
    }
}
```

**Step 2: 수동 확인**

Run: `cd GIDO && cargo run -- muse suggest`

**Step 3: Commit**

```bash
cd GIDO && git add src/commands/muse/ src/diotima/
git commit -m "feat(muse): integrate deficiency pattern learning into suggest output"
```

---

## Phase 10: 빌드 검증 + 전체 테스트

### Task 10: 전체 빌드 및 테스트 통과 확인

**Step 1: cargo clippy**

Run: `cd GIDO && cargo clippy -- -D warnings 2>&1 | tail -20`
Expected: 0 warnings

**Step 2: cargo fmt**

Run: `cd GIDO && cargo fmt --check`
Expected: 0 formatting issues

**Step 3: 전체 테스트**

Run: `cd GIDO && cargo test 2>&1 | tail -30`
Expected: All tests pass, 0 failures

**Step 4: 최종 커밋**

```bash
cd GIDO && git add -A
git commit -m "chore(diotima): final cleanup and lint fixes"
git push
```

---

## 구현 순서 요약

| Phase | Task | 파일 | 의존 |
|-------|------|------|------|
| 1 | 코어 타입 | `diotima/types.rs` | 없음 |
| 2 | 사다리 분석기 | `diotima/analyzer.rs` | Phase 1 |
| 3 | 순환 저장소 | `diotima/store.rs` | Phase 1 |
| 4 | gap.rs 통합 | `commands/gap.rs` | Phase 2, 3 |
| 5 | Web API 확장 | `web/types.rs`, `web/handlers/` | Phase 4 |
| 6 | MUSE Domain | `muse/domains.rs`, `muse/evolve.rs` | 없음 |
| 7 | DeficiencyLearner | `diotima/learner.rs` | Phase 1, 3, 6 |
| 8 | CLI 출력 | `diotima/display.rs` | Phase 4 |
| 9 | muse suggest | `commands/muse/` | Phase 7 |
| 10 | 빌드 검증 | 전체 | Phase 1-9 |

Phase 1+6은 독립적이므로 병렬 가능.
Phase 2+3은 Phase 1 이후 병렬 가능.
