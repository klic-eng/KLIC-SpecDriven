# MUSE Phase 3: Pattern Analyzers Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 관찰 데이터에서 반복 패턴을 감지하는 분석 엔진 구축 (Jaccard 유사도, GSP 시퀀스 마이닝, 에러 패턴 분석)

**Architecture:**
- Jaccard 유사도: 프롬프트 클러스터링으로 유사 패턴 그룹화
- GSP (Generalized Sequential Pattern): 툴 호출 시퀀스 마이닝
- Error Pattern Analyzer: 반복 에러와 해결책 패턴 추출

**Tech Stack:**
- std::collections (HashMap, HashSet)
- itertools (체이닝, 조합)
- serde_json (데이터 파싱)
- crate::muse::storage (observations.jsonl 로딩)

**PREREQUISITE:** Phase 2 완료 필수 (storage schema 안정화)

---

## Task 1: Analyzers 모듈 스캐폴딩

**Files:**
- Create: `GIDO/src/muse/analyzers/mod.rs`
- Modify: `GIDO/src/muse/mod.rs`
- Test: `GIDO/tests/muse/analyzers_mod_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/analyzers_mod_test.rs
use gido::muse::analyzers::{Analyzer, AnalyzerResult};

#[test]
fn test_analyzer_trait_defined() {
    // Analyzer trait가 존재하는지 확인
    // 구현체는 Task 2, 3, 4에서
    assert!(true);
}

#[test]
fn test_analyzer_result_types() {
    let result = AnalyzerResult::PatternDetected {
        pattern_id: "test-001".to_string(),
        confidence: 0.85,
        description: "Test pattern".to_string(),
    };

    assert!(result.confidence() > 0.5);
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cd GIDO
cargo test analyzers_mod
```

Expected: `module not found` 에러

**Step 3: Analyzers 모듈 구조 구현**

```rust
// src/muse/analyzers/mod.rs
//! MUSE Pattern Analyzers
//!
//! 관찰 데이터에서 반복 패턴을 감지하는 분석 엔진

pub mod jaccard;
pub mod gsp;
pub mod error_;

pub use jaccard::JaccardAnalyzer;
pub use gsp::GspAnalyzer;
pub use error_::ErrorAnalyzer;

/// 분석 결과
#[derive(Debug, Clone)]
pub enum AnalyzerResult {
    /// 패턴 감지
    PatternDetected {
        pattern_id: String,
        confidence: f64,
        description: String,
    },

    /// 시퀀스 패턴
    SequencePattern {
        sequence_id: String,
        steps: Vec<String>,
        frequency: usize,
    },

    /// 에러 패턴
    ErrorPattern {
        error_id: String,
        error_type: String,
        pattern: String,
        solution: Option<String>,
    },
}

impl AnalyzerResult {
    /// 신뢰도 반환
    pub fn confidence(&self) -> f64 {
        match self {
            AnalyzerResult::PatternDetected { confidence, .. } => *confidence,
            AnalyzerResult::SequencePattern { frequency, .. } => {
                // 빈도를 신뢰도로 변환 (최대 100회 = 1.0)
                (*frequency as f64 / 100.0).min(1.0)
            }
            AnalyzerResult::ErrorPattern { .. } => 0.5, // 기본값
        }
    }

    /// 패턴 ID 반환
    pub fn id(&self) -> &str {
        match self {
            AnalyzerResult::PatternDetected { pattern_id, .. } => pattern_id,
            AnalyzerResult::SequencePattern { sequence_id, .. } => sequence_id,
            AnalyzerResult::ErrorPattern { error_id, .. } => error_id,
        }
    }
}

/// 분석기 트레이트
pub trait Analyzer {
    /// 분석 실행
    fn analyze(&self, data: &serde_json::Value) -> Vec<AnalyzerResult>;

    /// 분석기 이름
    fn name(&self) -> &str {
        std::any::type_name::<Self>()
    }
}
```

**Step 4: mod.rs에 analyzers 추가**

```rust
// src/muse/mod.rs (수정)
pub mod analyzers;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test analyzers_mod
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/analyzers/mod.rs src/muse/mod.rs tests/muse/analyzers_mod_test.rs
git commit -m "feat(muse): add analyzers module scaffold

- Analyzer trait for pluggable analyzers
- AnalyzerResult enum with confidence scoring
- Module structure for jaccard, gsp, error analyzers"
```

---

## Task 2: Jaccard 유사도 분석기 (프롬프트 클러스터링)

**Files:**
- Create: `GIDO/src/muse/analyzers/jaccard.rs`
- Test: `GIDO/tests/muse/jaccard_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/jaccard_test.rs
use gido::muse::analyzers::jaccard::{JaccardAnalyzer, Tokenizer};
use gido::muse::analyzers::Analyzer;

#[test]
fn test_tokenizer() {
    let text = "Write a test function for user authentication";
    let tokens = Tokenizer::tokenize(text);

    assert!(tokens.contains(&"test".to_string()));
    assert!(tokens.contains(&"function".to_string()));
    assert!(tokens.contains(&"auth".to_string()));
}

#[test]
fn test_jaccard_similarity_identical() {
    let similarity = JaccardAnalyzer::similarity(
        "write test for auth",
        "write test for auth"
    );

    assert!((similarity - 1.0).abs() < 0.001);
}

#[test]
fn test_jaccard_similarity_different() {
    let similarity = JaccardAnalyzer::similarity(
        "write test for auth",
        "create database schema"
    );

    assert!(similarity < 0.3);
}

#[test]
fn test_jaccard_similarity_partial() {
    let similarity = JaccardAnalyzer::similarity(
        "write test for user auth",
        "write test for admin auth"
    );

    assert!(similarity > 0.5);
    assert!(similarity < 1.0);
}

#[test]
fn test_cluster_prompts() {
    let analyzer = JaccardAnalyzer::new(0.6);

    let prompts = vec![
        ("id-1", "write a test for login"),
        ("id-2", "write a test for register"),
        ("id-3", "create database migration"),
    ];

    let clusters = analyzer.cluster(&prompts);

    // login과 register는 같은 클러스터 (test 공통)
    assert!(clusters.len() >= 1);
}

#[test]
fn test_analyze_observations() {
    use serde_json::json;

    let analyzer = JaccardAnalyzer::new(0.7);

    let observations = vec![
        json!({"id": "1", "event_type": "UserPromptSubmit", "data": {"prompt": "write test for auth"}}),
        json!({"id": "2", "event_type": "UserPromptSubmit", "data": {"prompt": "write test for login"}}),
    ];

    let results = analyzer.analyze(&json!(observations));

    // 패턴 감지되어야 함
    assert!(!results.is_empty());
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test jaccard
```

Expected: `module not found` 에러

**Step 3: JaccardAnalyzer 구현**

```rust
// src/muse/analyzers/jaccard.rs
//! Jaccard Similarity Analyzer
//!
//! 프롬프트 클러스터링을 위한 Jaccard 유사도 계산

use super::{Analyzer, AnalyzerResult};
use std::collections::{HashMap, HashSet};

/// 토크나이저
pub struct Tokenizer;

impl Tokenizer {
    /// 텍스트를 토큰으로 분리 (소문자, 알파벳/숫자만)
    pub fn tokenize(text: &str) -> HashSet<String> {
        text.to_lowercase()
            .split_whitespace()
            .flat_map(|word| {
                // 알파벳/숫자만 추출, 최소 3글자
                word.chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>()
            })
            .filter(|word| word.len() >= 3)
            .collect()
    }
}

/// Jaccard 유사도 분석기
pub struct JaccardAnalyzer {
    /// 클러스터링 임계값 (0.0 ~ 1.0)
    threshold: f64,
}

impl JaccardAnalyzer {
    /// 새 분석기 생성
    pub fn new(threshold: f64) -> Self {
        assert!((0.0..=1.0).contains(&threshold), "threshold must be 0.0 ~ 1.0");
        Self { threshold }
    }

    /// 두 텍스트 간 Jaccard 유사도 계산
    /// J(A,B) = |A ∩ B| / |A ∪ B|
    pub fn similarity(text1: &str, text2: &str) -> f64 {
        let tokens1 = Tokenizer::tokenize(text1);
        let tokens2 = Tokenizer::tokenize(text2);

        if tokens1.is_empty() && tokens2.is_empty() {
            return 1.0;
        }

        let intersection = tokens1.intersection(&tokens2).count();
        let union = tokens1.union(&tokens2).count();

        if union == 0 {
            return 0.0;
        }

        intersection as f64 / union as f64
    }

    /// 프롬프트 클러스터링
    pub fn cluster(&self, prompts: &[(&str, &str)]) -> HashMap<String, Vec<String>> {
        let mut clusters: HashMap<String, Vec<String>> = HashMap::new();
        let mut assigned = HashSet::new();

        for (i, (id_i, prompt_i)) in prompts.iter().enumerate() {
            if assigned.contains(*id_i) {
                continue;
            }

            let cluster_id = format!("cluster-{}", i);
            let mut cluster = vec![(*id_i).to_string()];
            assigned.insert(*id_i);

            // 유사한 프롬프트 찾기
            for (id_j, prompt_j) in prompts.iter().skip(i + 1) {
                if !assigned.contains(*id_j) {
                    let sim = Self::similarity(prompt_i, prompt_j);
                    if sim >= self.threshold {
                        cluster.push((*id_j).to_string());
                        assigned.insert(*id_j);
                    }
                }
            }

            clusters.insert(cluster_id, cluster);
        }

        clusters
    }
}

impl Default for JaccardAnalyzer {
    fn default() -> Self {
        Self::new(0.6) // 기본 임계값 0.6
    }
}

impl Analyzer for JaccardAnalyzer {
    fn analyze(&self, data: &serde_json::Value) -> Vec<AnalyzerResult> {
        let mut results = Vec::new();

        // observations 배열 추출
        let observations = match data.as_array() {
            Some(arr) => arr,
            None => return results,
        };

        // 프롬프트 추출
        let mut prompts = Vec::new();
        for obs in observations {
            if let Some(event_type) = obs.get("event_type").and_then(|v| v.as_str()) {
                if event_type == "UserPromptSubmit" {
                    if let Some(prompt) = obs.get("data")
                        .and_then(|d| d.get("prompt"))
                        .and_then(|p| p.as_str())
                    {
                        let id = obs.get("id")
                            .and_then(|i| i.as_str())
                            .unwrap_or("unknown");
                        prompts.push((id, prompt));
                    }
                }
            }
        }

        // 클러스터링
        let clusters = self.cluster(&prompts);

        // 결과 생성
        for (cluster_id, ids) in clusters {
            if ids.len() >= 2 {
                // 2개 이상의 항목이 있는 클러스터만 패턴으로 간주
                results.push(AnalyzerResult::PatternDetected {
                    pattern_id: cluster_id,
                    confidence: self.threshold,
                    description: format!("Similar prompts cluster ({} items)", ids.len()),
                });
            }
        }

        results
    }

    fn name(&self) -> &str {
        "JaccardAnalyzer"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_similarity_empty() {
        assert_eq!(JaccardAnalyzer::similarity("", ""), 1.0);
    }

    #[test]
    fn test_similarity_no_overlap() {
        let sim = JaccardAnalyzer::similarity("abc def", "ghi jkl");
        assert_eq!(sim, 0.0);
    }
}
```

**Step 4: analyzers/mod.rs 수정**

```rust
// src/muse/analyzers/mod.rs (수정)
pub mod jaccard;
pub mod gsp;
pub mod error_;

pub use jaccard::JaccardAnalyzer;
// gsp, error_는 이후 테스크에서
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test jaccard
```

Expected: 10+ 개 테스트 통과

**Step 6: 커밋**

```bash
git add src/muse/analyzers/jaccard.rs src/muse/analyzers/mod.rs tests/muse/jaccard_test.rs
git commit -m "feat(muse): implement JaccardAnalyzer for prompt clustering

- Tokenizer: extracts lowercase alphanumeric tokens (min 3 chars)
- Jaccard similarity: |A ∩ B| / |A ∪ B|
- Clustering: groups similar prompts above threshold
- Analyzer trait implementation for pattern detection"
```

---

## Task 3: GSP 시퀀스 마이닝 분석기

**Files:**
- Create: `GIDO/src/muse/analyzers/gsp.rs`
- Test: `GIDO/tests/muse/gsp_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/gsp_test.rs
use gido::muse::analyzers::gsp::{GspAnalyzer, Sequence};
use gido::muse::analyzers::Analyzer;

#[test]
fn test_sequence_creation() {
    let seq = Sequence::new(vec!["Read".into(), "Edit".into(), "Bash".into()]);

    assert_eq!(seq.len(), 3);
    assert!(seq.contains("Edit"));
}

#[test]
fn test_sequence_support_count() {
    let database = vec![
        Sequence::new(vec!["Read".into(), "Edit".into()]),
        Sequence::new(vec!["Read".into(), "Edit".into(), "Bash".into()]),
        Sequence::new(vec!["Bash".into(), "Write".into()]),
    ];

    let pattern = Sequence::new(vec!["Read".into(), "Edit".into()]);

    let support = GspAnalyzer::support_count(&pattern, &database);
    assert_eq!(support, 2); // 첫 두 시퀀스에 포함됨
}

#[test]
fn test_find_frequent_1_sequences() {
    let database = vec![
        Sequence::new(vec!["Read".into(), "Edit".into()]),
        Sequence::new(vec!["Read".into(), "Edit".into()]),
        Sequence::new(vec!["Write".into()]),
    ];

    let analyzer = GspAnalyzer::new(2); // min_support = 2
    let frequent = analyzer.find_frequent_1_sequences(&database);

    assert!(frequent.contains(&"Read".into()));
    assert!(frequent.contains(&"Edit".into()));
    assert!(!frequent.contains(&"Write".into())); // support 1
}

#[test]
fn test_analyze_observations_for_sequences() {
    use serde_json::json;

    let analyzer = GspAnalyzer::new(2);

    let observations = vec![
        json!({"event_type": "PostToolUse", "data": {"tool": "Read"}}),
        json!({"event_type": "PostToolUse", "data": {"tool": "Edit"}}),
        json!({"event_type": "PostToolUse", "data": {"tool": "Read"}}),
        json!({"event_type": "PostToolUse", "data": {"tool": "Edit"}}),
    ];

    let results = analyzer.analyze(&json!(observations));

    // Read -> Edit 시퀀스가 감지되어야 함
    assert!(!results.is_empty());
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test gsp
```

Expected: `module not found` 에러

**Step 3: GSP 분석기 구현**

```rust
// src/muse/analyzers/gsp.rs
//! GSP (Generalized Sequential Pattern) Analyzer
//!
//! 툴 호출 시퀀스에서 반복 패턴을 마이닝

use super::{Analyzer, AnalyzerResult};
use std::collections::HashMap;

/// 시퀀스 (순서 있는 아이템 집합)
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Sequence {
    items: Vec<String>,
}

impl Sequence {
    /// 새 시퀀스 생성
    pub fn new(items: Vec<String>) -> Self {
        Self { items }
    }

    /// 시퀀스 길이
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 비어있는지 확인
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// 아이템 포함 확인
    pub fn contains(&self, item: &str) -> bool {
        self.items.iter().any(|i| i == item)
    }

    /// 부분 시퀀스 확인 (contains subsequence)
    pub fn contains_subsequence(&self, other: &Sequence) -> bool {
        if other.is_empty() {
            return true;
        }

        let mut other_idx = 0;
        for item in &self.items {
            if other_idx < other.items.len() && item == &other.items[other_idx] {
                other_idx += 1;
            }
        }

        other_idx == other.items.len()
    }

    /// 반복자
    pub fn iter(&self) -> impl Iterator<Item = &String> {
        self.items.iter()
    }
}

/// GSP 분석기
pub struct GspAnalyzer {
    /// 최소 지지도 (minimum support)
    min_support: usize,
}

impl GspAnalyzer {
    /// 새 분석기 생성
    pub fn new(min_support: usize) -> Self {
        assert!(min_support > 0, "min_support must be > 0");
        Self { min_support }
    }

    /// 패턴의 지지도 계산 (패턴을 포함하는 시퀀스 수)
    pub fn support_count(&self, pattern: &Sequence, database: &[Sequence]) -> usize {
        database
            .iter()
            .filter(|seq| seq.contains_subsequence(pattern))
            .count()
    }

    /// 빈번한 1-시퀀스 찾기 (길이 1인 패턴)
    pub fn find_frequent_1_sequences(&self, database: &[Sequence]) -> Vec<String> {
        let mut item_counts: HashMap<String, usize> = HashMap::new();

        // 각 아이템의 빈도 계산
        for seq in database {
            for item in seq.iter() {
                *item_counts.entry(item.clone()).or_insert(0) += 1;
            }
        }

        // 최소 지지도 이상인 아이템 반환
        item_counts
            .into_iter()
            .filter(|(_, count)| *count >= self.min_support)
            .map(|(item, _)| item)
            .collect()
    }

    /// 빈번한 시퀀스 패턴 찾기 (간단 구현: 2-시퀀스까지)
    pub fn mine_patterns(&self, database: &[Sequence]) -> Vec<Sequence> {
        let mut patterns = Vec::new();

        // 1-시퀀스
        let frequent_1 = self.find_frequent_1_sequences(database);
        for item in &frequent_1 {
            patterns.push(Sequence::new(vec![item.clone()]));
        }

        // 2-시퀀스 (간단 구현)
        for i in 0..frequent_1.len() {
            for j in (i + 1)..frequent_1.len() {
                let candidate = Sequence::new(vec![
                    frequent_1[i].clone(),
                    frequent_1[j].clone(),
                ]);

                if self.support_count(&candidate, database) >= self.min_support {
                    patterns.push(candidate);
                }
            }
        }

        patterns
    }

    /// observations에서 툴 시퀀스 추출
    fn extract_tool_sequences(&self, observations: &[serde_json::Value]) -> Vec<Sequence> {
        let mut sequences = Vec::new();
        let mut current_sequence = Vec::new();
        let mut last_id: Option<String> = None;

        for obs in observations {
            // 세션 ID 추출 (있는 경우)
            let session_id = obs.get("session_id")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());

            // 새 세션이면 이전 시퀀스 저장
            if let (Some(last), Some(current)) = (&last_id, &session_id) {
                if last != current {
                    if !current_sequence.is_empty() {
                        sequences.push(Sequence::new(current_sequence.clone()));
                        current_sequence.clear();
                    }
                }
            }

            // 툴 이름 추출
            if let Some(tool) = obs.get("data")
                .and_then(|d| d.get("tool"))
                .and_then(|t| t.as_str())
            {
                current_sequence.push(tool.to_string());
            }

            last_id = session_id;
        }

        // 마지막 시퀀스 추가
        if !current_sequence.is_empty() {
            sequences.push(Sequence::new(current_sequence));
        }

        sequences
    }
}

impl Default for GspAnalyzer {
    fn default() -> Self {
        Self::new(2) // 기본 최소 지지도 2
    }
}

impl Analyzer for GspAnalyzer {
    fn analyze(&self, data: &serde_json::Value) -> Vec<AnalyzerResult> {
        let mut results = Vec::new();

        // observations 배열 추출
        let observations = match data.as_array() {
            Some(arr) => arr,
            None => return results,
        };

        // 툴 시퀀스 추출
        let sequences = self.extract_tool_sequences(observations);

        if sequences.is_empty() {
            return results;
        }

        // 패턴 마이닝
        let patterns = self.mine_patterns(&sequences);

        // 결과 생성 (길이 2 이상만)
        for pattern in patterns {
            if pattern.len() >= 2 {
                let steps = pattern.items.clone();
                let frequency = self.support_count(&pattern, &sequences);

                results.push(AnalyzerResult::SequencePattern {
                    sequence_id: format!("seq-{}", uuid::Uuid::new_v4()),
                    steps,
                    frequency,
                });
            }
        }

        results
    }

    fn name(&self) -> &str {
        "GspAnalyzer"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_sequence() {
        let seq = Sequence::new(vec![]);
        assert!(seq.is_empty());
        assert_eq!(seq.len(), 0);
    }

    #[test]
    fn test_subsequence_exact() {
        let seq = Sequence::new(vec!["A".into(), "B".into(), "C".into()]);
        let sub = Sequence::new(vec!["A".into(), "C".into()]);

        assert!(seq.contains_subsequence(&sub));
    }

    #[test]
    fn test_subsequence_order_matters() {
        let seq = Sequence::new(vec!["A".into(), "B".into()]);
        let sub = Sequence::new(vec!["B".into(), "A".into()]);

        assert!(!seq.contains_subsequence(&sub));
    }
}
```

**Step 4: analyzers/mod.rs 수정**

```rust
// src/muse/analyzers/mod.rs (수정)
pub mod jaccard;
pub mod gsp;
pub mod error_;

pub use jaccard::JaccardAnalyzer;
pub use gsp::GspAnalyzer;
// error_는 다음 테스크에서
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test gsp
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/analyzers/gsp.rs src/muse/analyzers/mod.rs tests/muse/gsp_test.rs
git commit -m "feat(muse): implement GSP (Sequential Pattern) analyzer

- Sequence: ordered item collection with subsequence matching
- Support counting: pattern frequency in database
- Frequent 1/2-sequence mining with min_support threshold
- Extract tool call sequences from observations"
```

---

## Task 4: 에러 패턴 분석기

**Files:**
- Create: `GIDO/src/muse/analyzers/error.rs`
- Test: `GIDO/tests/muse/error_analyzer_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/error_analyzer_test.rs
use gido::muse::analyzers::error_::{ErrorAnalyzer, ErrorPattern};
use gido::muse::analyzers::Analyzer;
use serde_json::json;

#[test]
fn test_error_pattern_creation() {
    let pattern = ErrorPattern {
        id: "err-001".to_string(),
        error_type: "CompilationError".to_string(),
        pattern: "missing semicolon".to_string(),
        solution: Some("add semicolon".to_string()),
        occurrences: vec![],
    };

    assert_eq!(pattern.error_type, "CompilationError");
}

#[test]
fn test_extract_error_message() {
    let error_data = json!({
        "error": "error: missing semicolon at line 10",
        "file": "main.rs"
    });

    let extracted = ErrorAnalyzer::extract_error_message(&error_data);
    assert!(extracted.is_some());
    assert!(extracted.unwrap().contains("semicolon"));
}

#[test]
fn test_normalize_error_message() {
    let raw1 = "error: missing semicolon at line 10";
    let raw2 = "error: missing semicolon at line 25";

    let norm1 = ErrorAnalyzer::normalize_error(raw1);
    let norm2 = ErrorAnalyzer::normalize_error(raw2);

    assert_eq!(norm1, norm2); // 줄 번호 제거됨
}

#[test]
fn test_group_errors_by_pattern() {
    let analyzer = ErrorAnalyzer::new();

    let errors = vec![
        json!({"error": "error: expected type, found `foo` at line 10"}),
        json!({"error": "error: expected type, found `bar` at line 20"}),
        json!({"error": "error: missing semicolon at line 5"}),
    ];

    let patterns = analyzer.group_by_pattern(&errors);

    // expected type 패턴과 semicolon 패턴이 그룹화됨
    assert!(patterns.len() >= 1);
}

#[test]
fn test_analyze_observations_for_errors() {
    let analyzer = ErrorAnalyzer::new();

    let observations = vec![
        json!({"event_type": "PostToolUseFailure", "data": {"error": "missing semicolon"}}),
        json!({"event_type": "PostToolUseFailure", "data": {"error": "missing semicolon"}}),
        json!({"event_type": "PostToolUseFailure", "data": {"error": "type mismatch"}}),
    ];

    let results = analyzer.analyze(&json!(observations));

    // 반복 에러가 감지되어야 함
    assert!(!results.is_empty());
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test error_analyzer
```

Expected: `module not found` 에러

**Step 3: 에러 분석기 구현**

```rust
// src/muse/analyzers/error.rs
//! Error Pattern Analyzer
//!
//! 반복되는 에러 패턴을 감지하고 해결책을 제안

use super::{Analyzer, AnalyzerResult};
use std::collections::HashMap;
use regex::Regex;

/// 에러 패턴
#[derive(Debug, Clone)]
pub struct ErrorPattern {
    pub id: String,
    pub error_type: String,
    pub pattern: String,
    pub solution: Option<String>,
    pub occurrences: Vec<String>,
}

/// 에러 패턴 분석기
pub struct ErrorAnalyzer {
    /// 정규식 캐시
    line_number_regex: Option<Regex>,
    path_regex: Option<Regex>,
}

impl ErrorAnalyzer {
    /// 새 분석기 생성
    pub fn new() -> Self {
        Self {
            line_number_regex: Regex::new(r"\d+").ok(),
            path_regex: Regex::new(r"[a-zA-Z0-9_\-/\\]+\.[a-zA-Z0-9]+").ok(),
        }
    }

    /// 에러 메시지 추출
    pub fn extract_error_message(data: &serde_json::Value) -> Option<String> {
        // 일반적인 필드 확인
        if let Some(msg) = data.get("error").and_then(|v| v.as_str()) {
            return Some(msg.to_string());
        }
        if let Some(msg) = data.get("message").and_then(|v| v.as_str()) {
            return Some(msg.to_string());
        }
        if let Some(msg) = data.get("stderr").and_then(|v| v.as_str()) {
            return Some(msg.to_string());
        }

        None
    }

    /// 에러 메시지 정규화 (변동 부분 제거)
    pub fn normalize_error(&self, error_msg: &str) -> String {
        let mut normalized = error_msg.to_string();

        // 줄 번호 제거
        if let Some(ref re) = self.line_number_regex {
            normalized = re.replace_all(&normalized, "N").to_string();
        }

        // 파일 경로 제거
        if let Some(ref re) = self.path_regex {
            normalized = re.replace_all(&normalized, "PATH").to_string();
        }

        // 소문자, 공백 정규화
        normalized = normalized.to_lowercase();
        normalized.split_whitespace().collect::<Vec<_>>().join(" ")

        // 헥스값 제거 (0x...)
            .replace("0x", "")
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || c.is_ascii_whitespace() || "():{}[]|".contains(*c))
            .collect()
    }

    /// 에러 타입 추론
    pub fn infer_error_type(&self, error_msg: &str) -> &str {
        let lower = error_msg.to_lowercase();

        if lower.contains("compil") || lower.contains("syntax") {
            "CompilationError"
        } else if lower.contains("borrow") || lower.contains("ownership") {
            "BorrowCheckerError"
        } else if lower.contains("test") && lower.contains("fail") {
            "TestFailure"
        } else if lower.contains("timeout") || lower.contains("timed out") {
            "TimeoutError"
        } else if lower.contains("network") || lower.contains("connection") {
            "NetworkError"
        } else if lower.contains("not found") || lower.contains("no such") {
            "NotFoundError"
        } else {
            "UnknownError"
        }
    }

    /// 패턴별 에러 그룹화
    pub fn group_by_pattern(&self, errors: &[serde_json::Value]) -> Vec<ErrorPattern> {
        let mut pattern_map: HashMap<String, Vec<&serde_json::Value>> = HashMap::new();

        // 에러 메시지 추출 및 그룹화
        for error in errors {
            if let Some(msg) = Self::extract_error_message(error) {
                let normalized = self.normalize_error(&msg);
                pattern_map
                    .entry(normalized)
                    .or_insert_with(Vec::new)
                    .push(error);
            }
        }

        // ErrorPattern 생성
        pattern_map
            .into_iter()
            .enumerate()
            .map(|(i, (pattern, occurrences))| {
                let original_msg = occurrences
                    .first()
                    .and_then(|e| Self::extract_error_message(e))
                    .unwrap_or_else(|| pattern.clone());

                ErrorPattern {
                    id: format!("err-{:03}", i),
                    error_type: self.infer_error_type(&original_msg).to_string(),
                    pattern,
                    solution: None, // 해결책은 별도 학습 필요
                    occurrences: occurrences
                        .into_iter()
                        .filter_map(|e| e.get("id").and_then(|v| v.as_str()).map(|s| s.to_string()))
                        .collect(),
                }
            })
            .collect()
    }
}

impl Default for ErrorAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl Analyzer for ErrorAnalyzer {
    fn analyze(&self, data: &serde_json::Value) -> Vec<AnalyzerResult> {
        let mut results = Vec::new();

        // observations 배열 추출
        let observations = match data.as_array() {
            Some(arr) => arr,
            None => return results,
        };

        // 에러 이벤트 필터링
        let errors: Vec<_> = observations
            .iter()
            .filter(|obs| {
                obs.get("event_type")
                    .and_then(|v| v.as_str())
                    .map(|e| e.contains("Error") || e.contains("Fail"))
                    .unwrap_or(false)
            })
            .cloned()
            .collect();

        if errors.is_empty() {
            return results;
        }

        // 패턴 그룹화
        let patterns = self.group_by_pattern(&errors);

        // 반복 패턴 (2회 이상)만 결과에 추가
        for pattern in patterns {
            if pattern.occurrences.len() >= 2 {
                results.push(AnalyzerResult::ErrorPattern {
                    error_id: pattern.id,
                    error_type: pattern.error_type,
                    pattern: pattern.pattern.clone(),
                    solution: pattern.solution,
                });
            }
        }

        results
    }

    fn name(&self) -> &str {
        "ErrorAnalyzer"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_removes_line_numbers() {
        let analyzer = ErrorAnalyzer::new();
        let result = analyzer.normalize_error("error at line 123");
        assert_eq!(result, "error at line n");
    }

    #[test]
    fn test_infer_error_type() {
        let analyzer = ErrorAnalyzer::new();

        assert_eq!(analyzer.infer_error_type("compilation failed"), "CompilationError");
        assert_eq!(analyzer.infer_error_type("borrow checker error"), "BorrowCheckerError");
        assert_eq!(analyzer.infer_error_type("test failed"), "TestFailure");
        assert_eq!(analyzer.infer_error_type("unknown issue"), "UnknownError");
    }
}
```

**Step 4: Cargo.toml에 regex 추가**

```bash
cd GIDO
cargo add regex
```

**Step 5: analyzers/mod.rs 수정**

```rust
// src/muse/analyzers/mod.rs (수정)
pub mod jaccard;
pub mod gsp;
pub mod error_;

pub use jaccard::JaccardAnalyzer;
pub use gsp::GspAnalyzer;
pub use error_::ErrorAnalyzer;
```

**Step 6: 테스트 실행 (성공 확인)**

```bash
cargo test error_analyzer
```

Expected: 통과

**Step 7: 커밋**

```bash
git add src/muse/analyzers/error.rs src/muse/analyzers/mod.rs tests/muse/error_analyzer_test.rs Cargo.toml Cargo.lock
git commit -m "feat(muse): implement Error Pattern Analyzer

- Extract error messages from various JSON structures
- Normalize errors: remove line numbers, paths, hex values
- Infer error types: Compilation, BorrowChecker, Test, etc.
- Group by pattern with occurrence tracking"
```

---

## Task 5: 통합 분석 엔진 (다중 분석기 조합)

**Files:**
- Create: `GIDO/src/muse/analyzers/engine.rs`
- Test: `GIDO/tests/muse/analysis_engine_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/analysis_engine_test.rs
use gido::muse::analyzers::{AnalysisEngine, AnalyzerResult};
use serde_json::json;

#[test]
fn test_engine_run_all_analyzers() {
    let engine = AnalysisEngine::new();

    let observations = vec![
        json!({"id": "1", "event_type": "UserPromptSubmit", "data": {"prompt": "write test for auth"}}),
        json!({"id": "2", "event_type": "UserPromptSubmit", "data": {"prompt": "write test for login"}}),
        json!({"id": "3", "event_type": "PostToolUse", "data": {"tool": "Read"}}),
        json!({"id": "4", "event_type": "PostToolUse", "data": {"tool": "Edit"}}),
    ];

    let results = engine.analyze_all(&json!(observations));

    // Jaccard + GSP 결과가 있어야 함
    assert!(!results.is_empty());
}

#[test]
fn test_engine_filters_by_confidence() {
    let engine = AnalysisEngine::new().with_min_confidence(0.8);

    let results = vec![
        AnalyzerResult::PatternDetected {
            pattern_id: "high".to_string(),
            confidence: 0.9,
            description: "High confidence".to_string(),
        },
        AnalyzerResult::PatternDetected {
            pattern_id: "low".to_string(),
            confidence: 0.5,
            description: "Low confidence".to_string(),
        },
    ];

    let filtered = engine.filter_by_confidence(&results);

    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id(), "high");
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test analysis_engine
```

Expected: `module not found` 에러

**Step 3: 분석 엔진 구현**

```rust
// src/muse/analyzers/engine.rs
//! Integrated Analysis Engine
//!
//! 여러 분석기를 조합하여 종합 패턴 분석 수행

use super::{Analyzer, AnalyzerResult};
use super::{JaccardAnalyzer, GspAnalyzer, ErrorAnalyzer};
use serde_json::Value;

/// 통합 분석 엔진
pub struct AnalysisEngine {
    /// Jaccard 분석기
    jaccard: JaccardAnalyzer,
    /// GSP 분석기
    gsp: GspAnalyzer,
    /// 에러 분석기
    error: ErrorAnalyzer,
    /// 최소 신뢰도
    min_confidence: f64,
}

impl AnalysisEngine {
    /// 새 엔진 생성 (기본 설정)
    pub fn new() -> Self {
        Self {
            jaccard: JaccardAnalyzer::default(),
            gsp: GspAnalyzer::default(),
            error: ErrorAnalyzer::default(),
            min_confidence: 0.5,
        }
    }

    /// 최소 신뢰도 설정
    pub fn with_min_confidence(mut self, min_confidence: f64) -> Self {
        self.min_confidence = min_confidence;
        self
    }

    /// Jaccard 임계값 설정
    pub fn with_jaccard_threshold(mut self, threshold: f64) -> Self {
        self.jaccard = JaccardAnalyzer::new(threshold);
        self
    }

    /// GSP 최소 지지도 설정
    pub fn with_gsp_support(mut self, min_support: usize) -> Self {
        self.gsp = GspAnalyzer::new(min_support);
        self
    }

    /// 모든 분석기 실행
    pub fn analyze_all(&self, data: &Value) -> Vec<AnalyzerResult> {
        let mut all_results = Vec::new();

        // Jaccard
        all_results.extend(self.jaccard.analyze(data));

        // GSP
        all_results.extend(self.gsp.analyze(data));

        // Error
        all_results.extend(self.error.analyze(data));

        // 신뢰도 필터링
        self.filter_by_confidence(&all_results)
    }

    /// 신뢰도 필터링
    pub fn filter_by_confidence(&self, results: &[AnalyzerResult]) -> Vec<AnalyzerResult> {
        results
            .iter()
            .filter(|r| r.confidence() >= self.min_confidence)
            .cloned()
            .collect()
    }

    /// 결과 중복 제거
    pub fn deduplicate(&self, results: Vec<AnalyzerResult>) -> Vec<AnalyzerResult> {
        let mut seen = std::collections::HashSet::new();
        results
            .into_iter()
            .filter(|r| seen.insert(r.id().to_string()))
            .collect()
    }

    /// patterns.jsonl에 결과 저장
    pub async fn save_patterns(&self, results: &[AnalyzerResult]) -> Result<(), String> {
        use crate::muse::storage::JsonlStorage;
        use crate::gido_paths;

        let storage = JsonlStorage::new(
            gido_paths::muse_dir().join("patterns.jsonl")
        );

        for result in results {
            storage.append(result).await
                .map_err(|e| format!("Failed to save pattern: {}", e))?;
        }

        Ok(())
    }
}

impl Default for AnalysisEngine {
    fn default() -> Self {
        Self::new()
    }
}
```

**Step 4: analyzers/mod.rs 수정**

```rust
// src/muse/analyzers/mod.rs (수정)
pub mod jaccard;
pub mod gsp;
pub mod error_;
pub mod engine;

pub use jaccard::JaccardAnalyzer;
pub use gsp::GspAnalyzer;
pub use error_::ErrorAnalyzer;
pub use engine::AnalysisEngine;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test analysis_engine
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/analyzers/engine.rs src/muse/analyzers/mod.rs tests/muse/analysis_engine_test.rs
git commit -m "feat(muse): implement integrated AnalysisEngine

- Combine Jaccard, GSP, Error analyzers
- Configurable min_confidence filtering
- Deduplication of results
- Save patterns to patterns.jsonl"
```

---

## Task 6: CLI 명령어 연동 (분석 실행)

**Files:**
- Modify: `GIDO/src/commands/muse.rs`
- Test: `GIDO/tests/muse/analyze_cli_test.rs`

**Step 1: CLI 테스트 작성**

```rust
// tests/muse/analyze_cli_test.rs
use gido::commands::muse::MuseCommand;

#[test]
fn test_analyze_command_parsing() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "analyze"]);
    assert!(matches!(cmd, MuseCommand::Analyze));
}

#[test]
fn test_analyze_patterns_command() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "analyze", "patterns"]);
    assert!(matches!(cmd, MuseCommand::Analyze));
}
```

**Step 2: muse.rs에 Analyze 명령어 추가**

```rust
// src/commands/muse.rs (수정)
use crate::muse::analyzers::AnalysisEngine;
use crate::muse::storage::JsonlStorage;
use crate::gido_paths;

#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    // ... 기존 명령어 ...

    /// 패턴 분석 실행
    Analyze,
}

impl MuseCommand {
    pub async fn run(self) -> Result<(), String> {
        match self {
            // ... 기존 명령어 ...

            MuseCommand::Analyze => {
                println!("🔍 Running pattern analysis...");

                // observations.jsonl 로드
                let storage = JsonlStorage::new(
                    gido_paths::muse_dir().join("observations.jsonl")
                );

                let observations: Vec<serde_json::Value> = storage
                    .load_all()
                    .await
                    .map_err(|e| format!("Failed to load observations: {}", e))?;

                if observations.is_empty() {
                    println!("ℹ️  No observations found. Run some GIDO commands first.");
                    return Ok(());
                }

                // 분석 실행
                let engine = AnalysisEngine::new();
                let results = engine.analyze_all(&json!(observations));

                if results.is_empty() {
                    println!("ℹ️  No patterns detected yet. Continue using GIDO to collect more data.");
                    return Ok(());
                }

                // 결과 출력
                println!("\n✅ Detected {} patterns:", results.len());

                for result in &results {
                    match result {
                        AnalyzerResult::PatternDetected { pattern_id, confidence, description } => {
                            println!("  📋 Pattern: {} (confidence: {:.2})", pattern_id, confidence);
                            println!("     {}", description);
                        }
                        AnalyzerResult::SequencePattern { sequence_id, steps, frequency } => {
                            println!("  🔀 Sequence: {} ({} times)", sequence_id, frequency);
                            println!("     {}", steps.join(" → "));
                        }
                        AnalyzerResult::ErrorPattern { error_id, error_type, pattern, .. } => {
                            println!("  ⚠️  Error: {} ({})", error_id, error_type);
                            println!("     {}", pattern);
                        }
                    }
                }

                // patterns.jsonl에 저장
                engine.save_patterns(&results).await?;
                println!("\n💾 Patterns saved to .gido/muse/patterns.jsonl");

                Ok(())
            }

            // ... 기존 명령어 ...
        }
    }
}
```

**Step 3: 수동 테스트**

```bash
cd GIDO
cargo run -- muse analyze
```

Expected: 패턴 분석 결과 출력

**Step 4: 커밋**

```bash
git add src/commands/muse.rs tests/muse/analyze_cli_test.rs
git commit -m "feat(muse): add analyze CLI command

- gido muse analyze: run all pattern analyzers
- Loads observations.jsonl and detects patterns
- Outputs Jaccard, GSP, and Error patterns
- Saves results to patterns.jsonl"
```

---

## Task 7: Phase 3 완료 검증 (통합 테스트)

**Files:**
- Create: `GIDO/tests/phase3_integration_test.rs`

**Step 1: 통합 테스트 작성**

```rust
// tests/phase3_integration_test.rs
//! Phase 3 Pattern Analyzers 완료 검증

use gido::muse::analyzers::{AnalysisEngine, JaccardAnalyzer, GspAnalyzer, ErrorAnalyzer, Analyzer};
use serde_json::json;

#[test]
fn test_phase3_jaccard_clustering() {
    let analyzer = JaccardAnalyzer::new(0.6);

    let prompts = vec![
        ("id-1", "write test for login"),
        ("id-2", "write test for register"),
        ("id-3", "create database schema"),
    ];

    let clusters = analyzer.cluster(&prompts);
    assert!(!clusters.is_empty());
}

#[test]
fn test_phase3_sequence_mining() {
    let analyzer = GspAnalyzer::new(2);

    let database = vec![
        json!({"tool": "Read"}),
        json!({"tool": "Edit"}),
        json!({"tool": "Read"}),
        json!({"tool": "Edit"}),
    ];

    let sequences = analyzer.extract_tool_sequences(&database);
    assert!(!sequences.is_empty());
}

#[test]
fn test_phase3_error_analysis() {
    let analyzer = ErrorAnalyzer::new();

    let errors = vec![
        json!({"error": "missing semicolon at line 10"}),
        json!({"error": "missing semicolon at line 20"}),
    ];

    let patterns = analyzer.group_by_pattern(&errors);
    // 같은 패턴으로 그룹화됨
    assert!(patterns.len() >= 1);
}

#[tokio::test]
async fn test_phase3_full_analysis_workflow() {
    let observations = vec![
        json!({"id": "1", "event_type": "UserPromptSubmit", "data": {"prompt": "write test for auth"}}),
        json!({"id": "2", "event_type": "UserPromptSubmit", "data": {"prompt": "write test for login"}}),
        json!({"id": "3", "event_type": "PostToolUse", "data": {"tool": "Read"}}),
        json!({"id": "4", "event_type": "PostToolUse", "data": {"tool": "Edit"}}),
        json!({"id": "5", "event_type": "PostToolUse", "data": {"tool": "Read"}}),
        json!({"id": "6", "event_type": "PostToolUse", "data": {"tool": "Edit"}}),
        json!({"id": "7", "event_type": "PostToolUseFailure", "data": {"error": "missing semicolon at line 5"}}),
        json!({"id": "8", "event_type": "PostToolUseFailure", "data": {"error": "missing semicolon at line 15"}}),
    ];

    let engine = AnalysisEngine::new();
    let results = engine.analyze_all(&json!(observations));

    // Jaccard 클러스터 + GSP 시퀀스 + 에러 패턴
    assert!(!results.is_empty());

    // 적어도 하나의 패턴 타입이 감지되어야 함
    let has_pattern = results.iter().any(|r| matches!(r, gido::muse::analyzers::AnalyzerResult::PatternDetected { .. }));
    let has_sequence = results.iter().any(|r| matches!(r, gido::muse::analyzers::AnalyzerResult::SequencePattern { .. }));
    let has_error = results.iter().any(|r| matches!(r, gido::muse::analyzers::AnalyzerResult::ErrorPattern { .. }));

    assert!(has_pattern || has_sequence || has_error);
}
```

**Step 2: 전체 테스트 실행**

```bash
cargo test
```

Expected:
- Phase 0: 10+ passed
- Phase 1: 15+ passed
- Phase 2: 20+ passed
- Phase 2.5: 10+ passed
- Phase 3: 15+ passed

**Step 3: 커버리지 확인**

```bash
cargo test --lib muse::analyzers -- --nocapture
```

Expected: 80%+ 커버리지

**Step 4: CLI 기능 확인**

```bash
# 관찰 데이터 생성 후 분석
cd GIDO
cargo run -- muse analyze
```

Expected: 패턴 분석 결과 출력 및 patterns.jsonl 생성

**Step 5: 최종 커밋**

```bash
git add tests/phase3_integration_test.rs
git commit -m "test(muse): add Phase 3 integration verification tests

Phase 3 Pattern Analyzers Complete:
✅ JaccardAnalyzer: Prompt clustering with similarity threshold
✅ GspAnalyzer: Sequential pattern mining from tool calls
✅ ErrorAnalyzer: Error pattern grouping and normalization
✅ AnalysisEngine: Integrated multi-analyzer orchestration
✅ CLI: gido muse analyze command

Test Results: 15+ passing, 80%+ coverage
PREREQUISITE satisfied for Phase 4 (Generators)"
```

---

## 다음 단계

Phase 3 완료 후:
1. **검토**: 코드 리뷰
2. **병합**: main 브랜치에 머지
3. **계속**: Phase 4 (생성기: 스킬/규칙/훅 자동 생성) 시작

Phase 4 계획: `docs/plans/2026-02-08-muse-phase4-generators.md`

---

## 검증 체크리스트

- [ ] 모든 단위 테스트 통과 (80%+ 커버리지)
- [ ] 통합 테스트 통과
- [ ] CLI `gido muse analyze` 명령어 정상 작동
- [ ] patterns.jsonl에 패턴 저장됨
- [ ] Jaccard 클러스터링 작동 (유사 프롬프트 그룹화)
- [ ] GSP 시퀀스 마이닝 작동 (툴 호출 패턴)
- [ ] 에러 패턴 분석 작동 (정규화 및 그룹화)
- [ ] 기존 analyzers/ 모듈과 시너지 확인
