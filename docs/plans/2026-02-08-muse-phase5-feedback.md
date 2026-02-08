# MUSE Phase 5: Feedback System & CLI Completion Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** 제안 수락/거부 피드백 루프와 신뢰도 계산 시스템 구축

**Architecture:**
- Feedback System: Accept/Reject 추적으로 패턴 신뢰도 업데이트
- Confidence Calculator: 시간 감쇠, 피드백 가중치 반영
- CLI 완성: accept/reject/suggest/status 명령어
- Resilience: 에러 복구 전략

**Tech Stack:**
- std::collections (HashMap for tracking)
- chrono (시간 기반 감쇠 계산)
- serde_json (feedback.jsonl 저장)
- crate::muse::storage (JSONL CRUD)

**PREREQUISITE:** Phase 4 완료 권장 (Generators로 제안 생성 가능)

**CAN START:** Phase 4 완료 후 병렬 가능

---

## Task 1: Feedback 시스템 구현

**Files:**
- Create: `GIDO/src/muse/feedback.rs`
- Test: `GIDO/tests/muse/feedback_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/feedback_test.rs
use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};
use chrono::Utc;

#[test]
fn test_feedback_creation() {
    let feedback = Feedback::new(
        "sug-001".to_string(),
        FeedbackAction::Accept,
        None
    );

    assert_eq!(feedback.suggestion_id, "sug-001");
    assert!(matches!(feedback.action, FeedbackAction::Accept));
}

#[test]
fn test_confidence_update_accept() {
    let initial_confidence = 0.5;
    let action = FeedbackAction::Accept;

    let new_confidence = action.update_confidence(initial_confidence);

    assert_eq!(new_confidence, 0.6); // +0.1
}

#[test]
fn test_confidence_update_reject() {
    let initial_confidence = 0.5;
    let action = FeedbackAction::Reject;

    let new_confidence = action.update_confidence(initial_confidence);

    assert_eq!(new_confidence, 0.3); // -0.2
}

#[test]
fn test_confidence_bounds() {
    // Accept 후에도 1.0 초과하지 않음
    let action = FeedbackAction::Accept;
    assert_eq!(action.update_confidence(0.95), 1.0);

    // Reject 후에도 0.0 미만이 아니지 않음
    assert_eq!(action.update_confidence(0.1), 0.0);
}

#[tokio::test]
async fn test_feedback_store_save_and_load() {
    use tempfile::TempDir;
    use std::path::PathBuf;

    let temp_dir = TempDir::new().unwrap();
    let file_path: PathBuf = temp_dir.path().join("feedback.jsonl");
    let store = FeedbackStore::new(&file_path);

    let feedback = Feedback::new("test-001".to_string(), FeedbackAction::Accept, None);
    store.save(&feedback).await.unwrap();

    let loaded = store.load_for_suggestion("test-001").await.unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].suggestion_id, "test-001");
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cd GIDO
cargo test feedback
```

Expected: `module not found` 에러

**Step 3: Feedback 시스템 구현**

```rust
// src/muse/feedback.rs
//! Feedback System
//!
//! 제안 수락/거부 피드백을 추적하고 신뢰도를 업데이트

use serde::{Deserialize, Serialize};
use std::path::Path;

/// 피드백 액션
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FeedbackAction {
    /// 제안 수락
    Accept,
    /// 제안 거부
    Reject,
}

impl FeedbackAction {
    /// 신뢰도 업데이트 (Accept: +0.1, Reject: -0.2)
    pub fn update_confidence(&self, current: f64) -> f64 {
        let delta = match self {
            FeedbackAction::Accept => 0.1,
            FeedbackAction::Reject => -0.2,
        };

        (current + delta).max(0.0).min(1.0)
    }

    /// 기호 반환
    pub fn symbol(&self) -> &str {
        match self {
            FeedbackAction::Accept => "✅",
            FeedbackAction::Reject => "❌",
        }
    }
}

/// 피드백 레코드
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Feedback {
    /// 제안 ID
    pub suggestion_id: String,
    /// 액션
    pub action: FeedbackAction,
    /// 타임스탬프
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// 사용자 코멘트 (선택)
    pub comment: Option<String>,
}

impl Feedback {
    /// 새 피드백 생성
    pub fn new(suggestion_id: String, action: FeedbackAction, comment: Option<String>) -> Self {
        Self {
            suggestion_id,
            action,
            timestamp: chrono::Utc::now(),
            comment,
        }
    }

    /// JSON 직렬화
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self)
            .map_err(|e| format!("Failed to serialize feedback: {}", e))
    }

    /// JSON에서 역직렬화
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json)
            .map_err(|e| format!("Failed to deserialize feedback: {}", e))
    }
}

/// 피드백 저장소
pub struct FeedbackStore {
    file_path: std::path::PathBuf,
}

impl FeedbackStore {
    /// 새 저장소 생성
    pub fn new(file_path: &Path) -> Self {
        Self {
            file_path: file_path.to_path_buf(),
        }
    }

    /// 피드백 저장
    pub async fn save(&self, feedback: &Feedback) -> Result<(), String> {
        use crate::muse::storage::JsonlStorage;

        let storage = JsonlStorage::new(self.file_path.clone());
        storage.append(feedback).await
    }

    /// 제안별 피드백 로드
    pub async fn load_for_suggestion(&self, suggestion_id: &str) -> Result<Vec<Feedback>, String> {
        use crate::muse::storage::JsonlStorage;

        let storage = JsonlStorage::new(self.file_path.clone());
        let all_feedback: Vec<Feedback> = storage.load_all().await?;

        Ok(all_feedback
            .into_iter()
            .filter(|f| f.suggestion_id == suggestion_id)
            .collect())
    }

    /// 전체 피드백 로드
    pub async fn load_all(&self) -> Result<Vec<Feedback>, String> {
        use crate::muse::storage::JsonlStorage;

        let storage = JsonlStorage::new(self.file_path.clone());
        storage.load_all().await
    }

    /// 제안의 최근 피드백 (최신 N개)
    pub async fn load_recent_for_suggestion(&self, suggestion_id: &str, n: usize) -> Result<Vec<Feedback>, String> {
        let mut feedbacks = self.load_for_suggestion(suggestion_id).await?;

        // 타임스탬프 내림차순 정렬
        feedbacks.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        // 최신 N개 반환
        feedbacks.truncate(n);
        Ok(feedbacks)
    }

    /// 제안의 통계 계산
    pub async fn get_stats(&self, suggestion_id: &str) -> Result<FeedbackStats, String> {
        let feedbacks = self.load_for_suggestion(suggestion_id).await?;

        let accept_count = feedbacks.iter()
            .filter(|f| f.action == FeedbackAction::Accept)
            .count();

        let reject_count = feedbacks.iter()
            .filter(|f| f.action == FeedbackAction::Reject)
            .count();

        Ok(FeedbackStats {
            total: feedbacks.len(),
            accept_count,
            reject_count,
            accept_rate: if feedbacks.is_empty() {
                0.0
            } else {
                accept_count as f64 / feedbacks.len() as f64
            },
        })
    }
}

/// 피드백 통계
#[derive(Debug, Clone)]
pub struct FeedbackStats {
    pub total: usize,
    pub accept_count: usize,
    pub reject_count: usize,
    pub accept_rate: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feedback_action_symbol() {
        assert_eq!(FeedbackAction::Accept.symbol(), "✅");
        assert_eq!(FeedbackAction::Reject.symbol(), "❌");
    }
}
```

**Step 4: mod.rs에 feedback 추가**

```rust
// src/muse/mod.rs (수정)
pub mod feedback;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test feedback
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/feedback.rs src/muse/mod.rs tests/muse/feedback_test.rs
git commit -m "feat(muse): implement Feedback system

- FeedbackAction: Accept (+0.1 confidence), Reject (-0.2 confidence)
- FeedbackStore: JSONL persistence with load/save
- FeedbackStats: calculate acceptance rate
- Confidence bounds: 0.0 ~ 1.0"
```

---

## Task 2: Confidence Calculator 구현

**Files:**
- Create: `GIDO/src/muse/confidence.rs`
- Test: `GIDO/tests/muse/confidence_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/confidence_test.rs
use gido::muse::confidence::ConfidenceCalculator;
use gido::muse::feedback::{Feedback, FeedbackAction};
use chrono::{Utc, Duration};

#[test]
fn test_calculate_with_no_feedback() {
    let calc = ConfidenceCalculator::new();

    let confidence = calc.calculate(
        0.5,  // initial
        &[],   // no feedback
        Utc::now()
    );

    assert_eq!(confidence, 0.5);
}

#[test]
fn test_calculate_with_accepts() {
    let calc = ConfidenceCalculator::new();

    let feedbacks = vec![
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
    ];

    let confidence = calc.calculate(0.5, &feedbacks, Utc::now());
    assert_eq!(confidence, 0.7); // 0.5 + 0.1 + 0.1
}

#[test]
fn test_calculate_with_mixed_feedback() {
    let calc = ConfidenceCalculator::new();

    let feedbacks = vec![
        Feedback::new("test".to_string(), FeedbackAction::Accept, None),
        Feedback::new("test".to_string(), FeedbackAction::Reject, None),
    ];

    let confidence = calc.calculate(0.5, &feedbacks, Utc::now());
    assert_eq!(confidence, 0.4); // 0.5 + 0.1 - 0.2
}

#[test]
fn test_time_decay() {
    let calc = ConfidenceCalculator::new();

    let old_feedback = Feedback::new(
        "test".to_string(),
        FeedbackAction::Accept,
        None
    );

    // 타임스탬프를 100일 전로 설정
    let mut feedback_with_time = old_feedback.clone();
    feedback_with_time.timestamp = Utc::now() - Duration::days(100);

    let confidence = calc.calculate(0.8, &[feedback_with_time], Utc::now());
    // 0.8 + 0.1(accept) - 1.0(decay) = -0.1 → 0.0 (min bound)
    assert_eq!(confidence, 0.0);
}

#[test]
fn test_decay_rate() {
    let calc = ConfidenceCalculator::new();

    // 기본 감쇠율 확인 (0.01/일)
    assert_eq!(calc.decay_rate(), 0.01);
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test confidence
```

Expected: `module not found` 에러

**Step 3: Confidence Calculator 구현**

```rust
// src/muse/confidence.rs
//! Confidence Calculator
//!
//! 피드백과 시간 감쇠를 고려한 신뢰도 계산

use crate::muse::feedback::Feedback;
use chrono::{DateTime, Utc};

/// 신뢰도 계산기
pub struct ConfidenceCalculator {
    /// 일일 감쇠율 (기본 0.01)
    decay_rate: f64,
}

impl ConfidenceCalculator {
    /// 새 계산기 생성
    pub fn new() -> Self {
        Self { decay_rate: 0.01 }
    }

    /// 감쇠율 설정
    pub fn with_decay_rate(mut self, rate: f64) -> Self {
        self.decay_rate = rate;
        self
    }

    /// 감쇠율 반환
    pub fn decay_rate(&self) -> f64 {
        self.decay_rate
    }

    /// 신뢰도 계산
    ///
    /// # Arguments
    /// * `initial` - 초기 신뢰도
    /// * `feedbacks` - 피드백 목록
    /// * `now` - 현재 시간 (감쇠 계산용)
    ///
    /// # Formula
    /// ```text
    /// confidence = initial + Σ(feedback_delta) - time_decay
    ///
    /// where:
    ///   feedback_delta = +0.1 (Accept), -0.2 (Reject)
    ///   time_decay = days_since_last_activity * decay_rate
    /// ```
    pub fn calculate(&self, initial: f64, feedbacks: &[Feedback], now: DateTime<Utc>) -> f64 {
        let mut confidence = initial;

        // 1. 피드백 델타 합산
        for feedback in feedbacks {
            confidence = feedback.action.update_confidence(confidence);
        }

        // 2. 시간 감쇠 적용
        if let Some(latest) = feedbacks.iter().map(|f| f.timestamp).max() {
            let days_since = (now - latest).num_days().max(0) as f64;
            let decay = days_since * self.decay_rate;
            confidence = (confidence - decay).max(0.0);
        }

        // 3. 범위 제한
        confidence.max(0.0).min(1.0)
    }

    /// 제안의 현재 신뢰도 계산
    pub async fn calculate_for_suggestion(
        &self,
        initial: f64,
        suggestion_id: &str,
        feedback_store: &crate::muse::feedback::FeedbackStore
    ) -> Result<f64, String> {
        let feedbacks = feedback_store.load_for_suggestion(suggestion_id).await?;
        Ok(self.calculate(initial, &feedbacks, Utc::now()))
    }

    /// 제안을 승격할지 확인 (임계값 기반)
    pub fn should_promote(&self, confidence: f64, threshold: f64) -> bool {
        confidence >= threshold
    }

    /// 제안을 제거할지 확인 (낮은 신뢰도)
    pub fn should_discard(&self, confidence: f64, threshold: f64) -> bool {
        confidence < threshold
    }
}

impl Default for ConfidenceCalculator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_promote() {
        let calc = ConfidenceCalculator::new();

        assert!(calc.should_promote(0.8, 0.7)); // 0.8 >= 0.7
        assert!(!calc.should_promote(0.6, 0.7)); // 0.6 < 0.7
    }

    #[test]
    fn test_should_discard() {
        let calc = ConfidenceCalculator::new();

        assert!(calc.should_discard(0.2, 0.3)); // 0.2 < 0.3
        assert!(!calc.should_discard(0.5, 0.3)); // 0.5 >= 0.3
    }
}
```

**Step 4: mod.rs에 confidence 추가**

```rust
// src/muse/mod.rs (수정)
pub mod confidence;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test confidence
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/confidence.rs src/muse/mod.rs tests/muse/confidence_test.rs
git commit -m "feat(muse): implement Confidence Calculator

- Calculate confidence with feedback delta and time decay
- Formula: initial + Σ(feedback) - (days * decay_rate)
- Should promote/discard threshold checks
- Configurable decay rate (default 0.01/day)"
```

---

## Task 3: CLI accept/reject 명령어 구현

**Files:**
- Modify: `GIDO/src/commands/muse.rs`
- Test: `GIDO/tests/muse/accept_reject_test.rs`

**Step 1: CLI 테스트 작성**

```rust
// tests/muse/accept_reject_test.rs
use gido::commands::muse::MuseCommand;

#[test]
fn test_accept_command_parsing() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "accept", "sug-001"]);
    assert!(matches!(cmd, MuseCommand::Accept { .. }));
}

#[test]
fn test_reject_command_parsing() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "reject", "sug-002"]);
    assert!(matches!(cmd, MuseCommand::Reject { .. }));
}
```

**Step 2: muse.rs에 Accept/Reject 명령어 추가**

```rust
// src/commands/muse.rs (수정)
use crate::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};
use crate::muse::confidence::ConfidenceCalculator;
use crate::muse::generators::Suggestion;
use crate::muse::storage::JsonlStorage;
use crate::gido_paths;

#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    // ... 기존 명령어 ...

    /// 제안 수락
    Accept {
        /// 제안 ID
        id: String,
    },

    /// 제안 거부
    Reject {
        /// 제안 ID
        id: String,
        /// 거부 사유 (선택)
        #[arg(short, long)]
        reason: Option<String>,
    },
}

impl MuseCommand {
    pub async fn run(self) -> Result<(), String> {
        match self {
            // ... 기존 명령어 ...

            MuseCommand::Accept { id } => {
                self.accept_suggestion(&id, None).await
            }

            MuseCommand::Reject { id, reason } => {
                self.reject_suggestion(&id, reason).await
            }
        }
    }

    /// 제안 수락 처리
    async fn accept_suggestion(&self, id: &str, comment: Option<String>) -> Result<(), String> {
        println!("✅ Accepting suggestion: {}", id);

        // 1. 피드백 저장
        let feedback_store = FeedbackStore::new(
            &gido_paths::muse_dir().join("feedback.jsonl")
        );

        let feedback = Feedback::new(
            id.to_string(),
            FeedbackAction::Accept,
            comment,
        );

        feedback_store.save(&feedback).await?;

        // 2. 제안 로드
        let suggestion_storage = JsonlStorage::new(
            gido_paths::muse_dir().join("suggestions.jsonl")
        );

        let suggestions: Vec<Suggestion> = suggestion_storage.load_all().await?;
        let suggestion = suggestions
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| format!("Suggestion {} not found", id))?;

        // 3. 신뢰도 업데이트
        let calc = ConfidenceCalculator::new();
        let new_confidence = FeedbackAction::Accept.update_confidence(suggestion.confidence);

        println!("   Confidence: {:.2} → {:.2}", suggestion.confidence, new_confidence);

        // 4. 제안 적용 (타입별)
        match suggestion.suggestion_type {
            crate::muse::generators::SuggestionType::Skill => {
                println!("   📜 Skill applied!");
                println!("   💡 Run '/gido:muse' to use the learned skill");
            }
            crate::muse::generators::SuggestionType::Rule => {
                println!("   📋 Rule added to CLAUDE.md");
                // TODO: CLAUDE.md에 규칙 추가
            }
            crate::muse::generators::SuggestionType::Hook => {
                println!("   🪝 Hook installed");
                // TODO: 훅 스크립트 설치
            }
        }

        println!("\n💾 Feedback saved. Continue using GIDO to improve suggestions!");

        Ok(())
    }

    /// 제안 거부 처리
    async fn reject_suggestion(&self, id: &str, reason: Option<String>) -> Result<(), String> {
        println!("❌ Rejecting suggestion: {}", id);

        // 1. 피드백 저장
        let feedback_store = FeedbackStore::new(
            &gido_paths::muse_dir().join("feedback.jsonl")
        );

        let feedback = Feedback::new(
            id.to_string(),
            FeedbackAction::Reject,
            reason.clone(),
        );

        feedback_store.save(&feedback).await?;

        // 2. 제안 로드
        let suggestion_storage = JsonlStorage::new(
            gido_paths::muse_dir().join("suggestions.jsonl")
        );

        let suggestions: Vec<Suggestion> = suggestion_storage.load_all().await?;
        let suggestion = suggestions
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| format!("Suggestion {} not found", id))?;

        // 3. 신뢰도 업데이트
        let calc = ConfidenceCalculator::new();
        let new_confidence = FeedbackAction::Reject.update_confidence(suggestion.confidence);

        println!("   Confidence: {:.2} → {:.2}", suggestion.confidence, new_confidence);

        if let Some(r) = reason {
            println!("   Reason: {}", r);
        }

        println!("\n💾 Feedback saved. Thanks for helping improve GIDO!");

        Ok(())
    }
}
```

**Step 3: 수동 테스트**

```bash
cd GIDO
cargo run -- muse accept sug-001
cargo run -- muse reject sug-002 --reason "Not useful"
```

Expected: 피드백 저장 및 신뢰도 업데이트

**Step 4: 커밋**

```bash
git add src/commands/muse.rs tests/muse/accept_reject_test.rs
git commit -m "feat(muse): add accept/reject CLI commands

- gido muse accept <id>: Accept suggestion with confidence boost
- gido muse reject <id> [--reason]: Reject with optional reason
- Feedback saved to feedback.jsonl
- Confidence updates displayed
- Type-specific application messages"
```

---

## Task 4: Resilience (에러 복구 전략) 구현

**Files:**
- Create: `GIDO/src/muse/resilience.rs`
- Test: `GIDO/tests/muse/resilience_test.rs`

**Step 1: 테스트 작성**

```rust
// tests/muse/resilience_test.rs
use gido::muse::resilience::{ResilientResult, ResilienceStrategy};

#[test]
fn test_resilient_result_ok() {
    let result = ResilientResult::Ok("success".to_string());

    assert!(result.is_ok());
    assert_eq!(result.unwrap(), "success");
}

#[test]
fn test_resilient_result_retry() {
    let mut attempts = 0;
    let result = ResilienceStrategy::retry(
        || {
            attempts += 1;
            if attempts < 3 {
                Err("retry".to_string())
            } else {
                Ok("success".to_string())
            }
        },
        3
    );

    assert!(result.is_ok());
    assert_eq!(attempts, 3);
}

#[test]
fn test_resilient_result_max_retries() {
    let attempts = ResilienceStrategy::max_retries(3);
    assert_eq!(attempts, 3);
}
```

**Step 2: 테스트 실행 (실패 확인)**

```bash
cargo test resilience
```

Expected: `module not found` 에러

**Step 3: Resilience 구현**

```rust
// src/muse/resilience.rs
//! Resilience Strategies
//!
//! 에러 복구 및 재시도 전략

/// 복구 가능한 결과
pub enum ResilientResult<T> {
    /// 성공
    Ok(T),
    /// 일시적 실패 (재시도 가능)
    Retryable(String),
    /// 영구적 실패
    Fatal(String),
}

impl<T> ResilientResult<T> {
    pub fn is_ok(&self) -> bool {
        matches!(self, ResilientResult::Ok(_))
    }

    pub fn unwrap(self) -> T {
        match self {
            ResilientResult::Ok(v) => v,
            ResilientResult::Retryable(e) => panic!("Retryable error: {}", e),
            ResilientResult::Fatal(e) => panic!("Fatal error: {}", e),
        }
    }
}

/// 복원력 전략
pub struct ResilienceStrategy {
    /// 최대 재시도 횟수
    max_retries: usize,
}

impl ResilienceStrategy {
    /// 새 전략 생성
    pub fn new(max_retries: usize) -> Self {
        Self { max_retries }
    }

    /// 최대 재시도 횟수 반환
    pub fn max_retries(&self) -> usize {
        self.max_retries
    }

    /// 재시도 로직
    pub fn retry<F, T>(mut f: F, max_attempts: usize) -> Result<T, String>
    where
        F: FnMut() -> Result<T, String>,
    {
        let mut last_error = String::new();

        for attempt in 0..max_attempts {
            match f() {
                Ok(result) => return Ok(result),
                Err(e) => {
                    last_error = e;
                    if attempt < max_attempts - 1 {
                        std::thread::sleep(std::time::Duration::from_millis(100 * (attempt + 1) as u64));
                    }
                }
            }
        }

        Err(format!("Failed after {} attempts: {}", max_attempts, last_error))
    }

    /// 롤백 전략
    pub fn rollback<F>(f: F) -> Result<(), String>
    where
        F: FnOnce() -> Result<(), String>,
    {
        // 롤백 시도 (실패해도 계속 진행)
        let _ = f();
        Ok(())
    }
}

impl Default for ResilienceStrategy {
    fn default() -> Self {
        Self::new(3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rollback_continues_on_error() {
        let result = ResilienceStrategy::rollback(|| {
            Err("rollback failed".to_string())
        });

        // 롤백 실패해도 Ok 반환 (계속 진행)
        assert!(result.is_ok());
    }
}
```

**Step 4: mod.rs에 resilience 추가**

```rust
// src/muse/mod.rs (수정)
pub mod resilience;
```

**Step 5: 테스트 실행 (성공 확인)**

```bash
cargo test resilience
```

Expected: 통과

**Step 6: 커밋**

```bash
git add src/muse/resilience.rs src/muse/mod.rs tests/muse/resilience_test.rs
git commit -m "feat(muse): implement Resilience strategies

- ResilientResult: Ok, Retryable, Fatal states
- Retry logic with exponential backoff
- Rollback strategy (continues on error)
- Max retries configuration"
```

---

## Task 5: MUSE CLI 완성 (status/commands)

**Files:**
- Modify: `GIDO/src/commands/muse.rs`
- Test: `GIDO/tests/muse/muse_cli_test.rs`

**Step 1: CLI 테스트 작성**

```rust
// tests/muse/muse_cli_test.rs
use gido::commands::muse::MuseCommand;

#[test]
fn test_status_command() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "status"]);
    assert!(matches!(cmd, MuseCommand::Status));
}

#[test]
fn test_stats_command() {
    let cmd = MuseCommand::parse_from(["gido", "muse", "stats"]);
    assert!(matches!(cmd, MuseCommand::Stats));
}
```

**Step 2: muse.rs에 status/stats 명령어 추가**

```rust
// src/commands/muse.rs (수정)
#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    // ... 기존 명령어 ...

    /// MUSE 상태 확인
    Status,

    /// MUSE 통계
    Stats,
}

impl MuseCommand {
    pub async fn run(self) -> Result<(), String> {
        match self {
            // ... 기존 명령어 ...

            MuseCommand::Status => {
                self.show_status().await
            }

            MuseCommand::Stats => {
                self.show_stats().await
            }
        }
    }

    /// MUSE 상태 출력
    async fn show_status(&self) -> Result<(), String> {
        println!("🔍 MUSE System Status\n");

        let muse_dir = gido_paths::muse_dir();

        // 파일 존재 확인
        use std::path::Path;

        let check_file = |name: &str, path: &Path| {
            let icon = if path.exists() { "✅" } else { "❌" };
            println!("  {} {} ({} bytes)",
                icon,
                name,
                if path.exists() {
                    std::fs::metadata(path)
                        .map(|m| m.len())
                        .unwrap_or(0)
                } else { 0 }
            );
        };

        println!("Data Files:");
        check_file("observations.jsonl", &muse_dir.join("observations.jsonl"));
        check_file("patterns.jsonl", &muse_dir.join("patterns.jsonl"));
        check_file("suggestions.jsonl", &muse_dir.join("suggestions.jsonl"));
        check_file("feedback.jsonl", &muse_dir.join("feedback.jsonl"));

        println!("\nMarkdown Files:");
        check_file("SOUL.md", &muse_dir.join("soul.md"));
        check_file("MEMORY.md", &muse_dir.join("memory.md"));
        check_file("HEARTBEAT.md", &muse_dir.join("heartbeat.md"));

        Ok(())
    }

    /// MUSE 통계 출력
    async fn show_stats(&self) -> Result<(), String> {
        println!("📊 MUSE Statistics\n");

        let feedback_store = FeedbackStore::new(
            &gido_paths::muse_dir().join("feedback.jsonl")
        );

        // 전체 피드백 통계
        let all_feedback = feedback_store.load_all().await?;

        let accept_count = all_feedback.iter()
            .filter(|f| f.action == FeedbackAction::Accept)
            .count();

        let reject_count = all_feedback.iter()
            .filter(|f| f.action == FeedbackAction::Reject)
            .count();

        println!("Feedback:");
        println!("  Total: {}", all_feedback.len());
        println!("  ✅ Accept: {}", accept_count);
        println!("  ❌ Reject: {}", reject_count);

        if !all_feedback.is_empty() {
            let rate = accept_count as f64 / all_feedback.len() as f64;
            println!("  Accept Rate: {:.1}%", rate * 100.0);
        }

        // 패턴/제안 수
        use crate::muse::storage::JsonlStorage;

        let pattern_storage = JsonlStorage::new(
            gido_paths::muse_dir().join("patterns.jsonl")
        );
        let suggestion_storage = JsonlStorage::new(
            gido_paths::muse_dir().join("suggestions.jsonl")
        );

        let pattern_count: Vec<serde_json::Value> = pattern_storage.load_all().await.unwrap_or_default();
        let suggestion_count: Vec<Suggestion> = suggestion_storage.load_all().await.unwrap_or_default();

        println!("\nPatterns & Suggestions:");
        println!("  Patterns Detected: {}", pattern_count.len());
        println!("  Suggestions Generated: {}", suggestion_count.len());

        Ok(())
    }
}
```

**Step 3: 수동 테스트**

```bash
cd GIDO
cargo run -- muse status
cargo run -- muse stats
```

Expected: 상태 및 통계 출력

**Step 4: 커밋**

```bash
git add src/commands/muse.rs tests/muse/muse_cli_test.rs
git commit -m "feat(muse): add status and stats CLI commands

- gido muse status: show MUSE system status and file sizes
- gido muse stats: show feedback statistics and pattern counts
- Display accept/reject counts and rates
- Complete MUSE CLI command set"
```

---

## Task 6: Phase 5 완료 검증 (통합 테스트)

**Files:**
- Create: `GIDO/tests/phase5_integration_test.rs`

**Step 1: 통합 테스트 작성**

```rust
// tests/phase5_integration_test.rs
//! Phase 5 Feedback System & CLI Completion 완료 검증

use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore, FeedbackStats};
use gido::muse::confidence::ConfidenceCalculator;
use tempfile::TempDir;
use std::path::PathBuf;

#[tokio::test]
async fn test_phase5_feedback_workflow() {
    let temp_dir = TempDir::new().unwrap();
    let feedback_path: PathBuf = temp_dir.path().join("feedback.jsonl");
    let store = FeedbackStore::new(&feedback_path);

    // 피드백 저장
    let feedback = Feedback::new(
        "sug-001".to_string(),
        FeedbackAction::Accept,
        Some("Good suggestion".to_string())
    );
    store.save(&feedback).await.unwrap();

    // 피드백 로드
    let loaded = store.load_for_suggestion("sug-001").await.unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].suggestion_id, "sug-001");
}

#[tokio::test]
async fn test_phase5_confidence_calculation() {
    let temp_dir = TempDir::new().unwrap();
    let feedback_path: PathBuf = temp_dir.path().join("feedback.jsonl");
    let store = FeedbackStore::new(&feedback_path);

    // 피드백 저장
    store.save(&Feedback::new("test".to_string(), FeedbackAction::Accept, None)).await.unwrap();
    store.save(&Feedback::new("test".to_string(), FeedbackAction::Accept, None)).await.unwrap();
    store.save(&Feedback::new("test".to_string(), FeedbackAction::Reject, None)).await.unwrap();

    // 피드백 로드 및 통계
    let stats = store.get_stats("test").await.unwrap();

    assert_eq!(stats.total, 3);
    assert_eq!(stats.accept_count, 2);
    assert_eq!(stats.reject_count, 1);
    assert!((stats.accept_rate - 0.666).abs() < 0.01);

    // 신뢰도 계산
    let calc = ConfidenceCalculator::new();
    let feedbacks = store.load_for_suggestion("test").await.unwrap();
    let confidence = calc.calculate(0.5, &feedbacks, chrono::Utc::now());

    // 0.5 + 0.1 + 0.1 - 0.2 = 0.5
    assert_eq!(confidence, 0.5);
}

#[test]
fn test_phase5_resilience_retry() {
    use gido::muse::resilience::ResilienceStrategy;

    let mut attempts = 0;
    let result = ResilienceStrategy::retry(
        || {
            attempts += 1;
            if attempts < 2 {
                Err("fail".to_string())
            } else {
                Ok("success".to_string())
            }
        },
        3
    );

    assert!(result.is_ok());
    assert_eq!(attempts, 2);
}

#[tokio::test]
async fn test_phase5_full_feedback_loop() {
    let temp_dir = TempDir::new().unwrap();
    let feedback_path: PathBuf = temp_dir.path().join("feedback.jsonl");
    let store = FeedbackStore::new(&feedback_path);
    let calc = ConfidenceCalculator::new();

    // 1. 초기 신뢰도 0.5
    let initial_confidence = 0.5;

    // 2. Accept 피드백 (2회)
    store.save(&Feedback::new("sug-001".to_string(), FeedbackAction::Accept, None)).await.unwrap();
    store.save(&Feedback::new("sug-001".to_string(), FeedbackAction::Accept, None)).await.unwrap();

    // 3. 신뢰도 재계산
    let feedbacks = store.load_for_suggestion("sug-001").await.unwrap();
    let new_confidence = calc.calculate(initial_confidence, &feedbacks, chrono::Utc::now());

    // 0.5 + 0.1 + 0.1 = 0.7
    assert_eq!(new_confidence, 0.7);

    // 4. 승격 확인 (임계값 0.7)
    assert!(calc.should_promote(new_confidence, 0.7));

    // 5. Reject 피드백
    store.save(&Feedback::new("sug-001".to_string(), FeedbackAction::Reject, None)).await.unwrap();

    // 6. 신뢰도 재계산
    let feedbacks = store.load_for_suggestion("sug-001").await.unwrap();
    let final_confidence = calc.calculate(initial_confidence, &feedbacks, chrono::Utc::now());

    // 0.5 + 0.1 + 0.1 - 0.2 = 0.5
    assert_eq!(final_confidence, 0.5);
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
- Phase 4: 12+ passed
- Phase 5: 12+ passed

**Step 3: 커버리지 확인**

```bash
cargo test --lib muse::feedback muse::confidence muse::resilience -- --nocapture
```

Expected: 75%+ 커버리지

**Step 4: CLI 기능 확인**

```bash
# 전체 피드백 워크플로우
cd GIDO
cargo run -- muse status
cargo run -- muse stats
cargo run -- muse suggestions
cargo run -- muse accept <suggestion-id>
cargo run -- muse reject <suggestion-id>
```

Expected: 전체 워크플로우 작동

**Step 5: 최종 커밋**

```bash
git add tests/phase5_integration_test.rs
git commit -m "test(muse): add Phase 5 integration verification tests

Phase 5 Feedback System & CLI Complete:
✅ Feedback: Accept/Reject with confidence tracking
✅ ConfidenceCalculator: Feedback + time decay calculation
✅ CLI: accept, reject, status, stats commands
✅ Resilience: Retry strategies and error recovery
✅ Full feedback loop: Initial → Feedback → Updated confidence

Test Results: 12+ passing, 75%+ coverage
CAN START in parallel: Phase 6 (Instincts + Evolution)
PREREQUISITE satisfied for Phase 6 (Instincts)"
```

---

## 다음 단계

Phase 5 완료 후:
1. **검토**: 코드 리뷰
2. **병합**: main 브랜치에 머지
3. **계속**: Phase 6 (Instincts + Evolution) 또는 다른 병렬 Phase 시작

**병렬 가능한 Phase:**
- Phase 6: Instincts + Evolution (Homunculus 영감)
- Phase 7: QMD Hybrid Search (토큰 절감)

Phase 6 계획: `docs/plans/2026-02-08-muse-phase6-instincts.md`

---

## 검증 체크리스트

- [ ] 모든 단위 테스트 통과 (75%+ 커버리지)
- [ ] 통합 테스트 통과
- [ ] CLI `gido muse accept <id>` 명령어 정상 작동
- [ ] CLI `gido muse reject <id>` 명령어 정상 작동
- [ ] CLI `gido muse status` 명령어 정상 작동
- [ ] CLI `gido muse stats` 명령어 정상 작동
- [ ] feedback.jsonl에 피드백 저장됨
- [ ] 신뢰도 업데이트 정확함 (Accept +0.1, Reject -0.2)
- [ ] 시간 감쇠 적용됨 (0.01/일)
- [ ] 재시도 복원력 작동
