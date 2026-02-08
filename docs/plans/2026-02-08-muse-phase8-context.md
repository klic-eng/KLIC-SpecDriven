# MUSE Phase 8: 6-Layer Context + Dash Integration Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Dash 영감의 6계층 컨텍스트 모델을 구현하여 지능형 컨텍스트 검색 및 Claude Code 통합 달성

**Architecture:**
- 6-Layer Context Model: File Structure, Code Patterns, Rules, Tests, Errors, Runtime
- Hybrid Retrieval: BM25 + Vector + RRF Fusion (Phase 7 QMD 활용)
- Context Injector: Claude Code 컨텍스트 자동 주입
- Knowledge vs Learnings: 검증된 지식과 학습 중 패턴 분리

**Tech Stack:**
- qmd_client (Phase 7 HTTP client)
- serde (JSON serialization)
- chrono (timestamps)
- tokio (async operations)
- anyhow (error handling)

**PREREQUISITE:** Phase 7 완료 필수 (QMD 검색 엔진 필요)

**CAN START:** Phase 9와 병렬 가능 (의존성 낮음)

---

## Task 1: 6-Layer Context 타입 정의

**Files:**
- Create: `GIDO/src/muse/context/layers.rs`
- Create: `GIDO/src/muse/context/mod.rs`
- Test: `GIDO/tests/muse/context/layers_test.rs`

**Step 1: layers.rs 생성**

```rust
// src/muse/context/layers.rs

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 6계층 컨텍스트 모델 (Dash 영감)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ContextLayer {
    /// Layer 1: 파일 구조, 모듈 관계
    FileStructure,
    /// Layer 2: 코드 패턴 (AST, Git history)
    CodePatterns,
    /// Layer 3: 프로젝트 규칙 (CLAUDE.md, constitution.toml)
    ProjectRules,
    /// Layer 4: 테스트 패턴
    TestPatterns,
    /// Layer 5: 에러 학습
    ErrorLearnings,
    /// Layer 6: 런타임 컨텍스트 (현재 세션)
    RuntimeContext,
}

impl ContextLayer {
    pub fn all() -> Vec<ContextLayer> {
        vec![
            ContextLayer::FileStructure,
            ContextLayer::CodePatterns,
            ContextLayer::ProjectRules,
            ContextLayer::TestPatterns,
            ContextLayer::ErrorLearnings,
            ContextLayer::RuntimeContext,
        ]
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            ContextLayer::FileStructure => "file_structure",
            ContextLayer::CodePatterns => "code_patterns",
            ContextLayer::ProjectRules => "project_rules",
            ContextLayer::TestPatterns => "test_patterns",
            ContextLayer::ErrorLearnings => "error_learnings",
            ContextLayer::RuntimeContext => "runtime_context",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "file_structure" => Some(ContextLayer::FileStructure),
            "code_patterns" => Some(ContextLayer::CodePatterns),
            "project_rules" => Some(ContextLayer::ProjectRules),
            "test_patterns" => Some(ContextLayer::TestPatterns),
            "error_learnings" => Some(ContextLayer::ErrorLearnings),
            "runtime_context" => Some(ContextLayer::RuntimeContext),
            _ => None,
        }
    }
}

/// 컨텍스트 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextItem {
    pub id: String,
    pub layer: ContextLayer,
    pub content: String,
    pub source: PathBuf,
    pub confidence: f64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_accessed: chrono::DateTime<chrono::Utc>,
    pub access_count: u64,
    pub tags: Vec<String>,
    pub metadata: ContextMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextMetadata {
    pub item_type: ContextType,
    pub validated: bool,
    pub domain: Option<String>,
    pub related_items: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContextType {
    Knowledge,  // 검증된 지식
    Learning,   // 학습 중 패턴
    Observation, // 관찰 데이터
}

/// 컨텍스트 쿼리
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextQuery {
    pub query: String,
    pub layers: Vec<ContextLayer>,
    pub limit: usize,
    pub min_confidence: f64,
    pub domains: Vec<String>,
    pub include_validated_only: bool,
}

impl Default for ContextQuery {
    fn default() -> Self {
        Self {
            query: String::new(),
            layers: ContextLayer::all(),
            limit: 10,
            min_confidence: 0.3,
            domains: vec![],
            include_validated_only: false,
        }
    }
}

/// 검색 결과
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextResult {
    pub items: Vec<ContextItem>,
    pub total_found: usize,
    pub search_time_ms: u64,
    pub layers_queried: Vec<ContextLayer>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layer_from_str() {
        assert_eq!(
            ContextLayer::from_str("file_structure"),
            Some(ContextLayer::FileStructure)
        );
        assert_eq!(ContextLayer::from_str("invalid"), None);
    }

    #[test]
    fn test_context_query_default() {
        let query = ContextQuery::default();
        assert_eq!(query.layers.len(), 6);
        assert_eq!(query.limit, 10);
        assert_eq!(query.min_confidence, 0.3);
    }
}
```

**Step 2: mod.rs 생성**

```rust
// src/muse/context/mod.rs

pub mod layers;
pub mod retrieval;
pub mod injector;

pub use layers::{
    ContextLayer, ContextItem, ContextQuery, ContextResult,
    ContextMetadata, ContextType,
};
pub use retrieval::{ContextRetrieval, RetrievalConfig};
pub use injector::{ContextInjector, InjectionStrategy};
```

**Step 3: 테스트 작성**

```rust
// tests/muse/context/layers_test.rs

use gido::muse::context::layers::*;
use chrono::Utc;

#[test]
fn test_context_item_creation() {
    let item = ContextItem {
        id: "ctx_001".to_string(),
        layer: ContextLayer::ProjectRules,
        content: "Always write tests first".to_string(),
        source: std::path::PathBuf::from(".gido/config/constitution.toml"),
        confidence: 0.9,
        created_at: Utc::now(),
        last_accessed: Utc::now(),
        access_count: 5,
        tags: vec!["tdd".to_string(), "testing".to_string()],
        metadata: ContextMetadata {
            item_type: ContextType::Knowledge,
            validated: true,
            domain: Some("testing".to_string()),
            related_items: vec!["ctx_002".to_string()],
        },
    };

    assert_eq!(item.layer, ContextLayer::ProjectRules);
    assert_eq!(item.metadata.validated, true);
    assert!(item.tags.contains(&"tdd".to_string()));
}

#[test]
fn test_context_layer_all() {
    let layers = ContextLayer::all();
    assert_eq!(layers.len(), 6);
    assert!(layers.contains(&ContextLayer::FileStructure));
    assert!(layers.contains(&ContextLayer::RuntimeContext));
}
```

**Step 4: 커밋**

```bash
git add GIDO/src/muse/context/
git commit -m "feat(muse): add 6-layer context types

- ContextLayer enum with 6 layers (Dash inspired)
- ContextItem with metadata and confidence
- ContextQuery for flexible retrieval
- ContextResult with timing info
- Unit tests for layer conversion"
```

---

## Task 2: 하이브리드 컨텍스트 검색 (QMD 활용)

**Files:**
- Create: `GIDO/src/muse/context/retrieval.rs`
- Update: `GIDO/src/muse/context/mod.rs`
- Test: `GIDO/tests/muse/context/retrieval_test.rs`

**Step 1: retrieval.rs 생성**

```rust
// src/muse/context/retrieval.rs

use super::layers::*;
use crate::muse::search::qmd_client::{QmdClient, QmdConfig, SearchResult as QmdResult};
use anyhow::{Context, Result};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::sync::RwLock;

/// 검색 구성
#[derive(Debug, Clone)]
pub struct RetrievalConfig {
    pub qmd_base_url: String,
    pub qmd_timeout_ms: u64,
    pub cache_size_mb: usize,
    pub default_limit: usize,
    pub min_confidence: f64,
}

impl Default for RetrievalConfig {
    fn default() -> Self {
        Self {
            qmd_base_url: "http://localhost:3719".to_string(),
            qmd_timeout_ms: 5000,
            cache_size_mb: 100,
            default_limit: 10,
            min_confidence: 0.3,
        }
    }
}

/// 컨텍스트 검색 엔진
pub struct ContextRetrieval {
    qmd_client: QmdClient,
    config: RetrievalConfig,
    cache: RwLock<HashMap<String, Vec<ContextItem>>>,
}

impl ContextRetrieval {
    pub fn new(config: RetrievalConfig) -> Result<Self> {
        let qmd_client = QmdClient::new(QmdConfig {
            base_url: config.qmd_base_url.clone(),
            timeout: config.qmd_timeout_ms,
        });

        Ok(Self {
            qmd_client,
            config,
            cache: RwLock::new(HashMap::new()),
        })
    }

    /// 컨텍스트 검색 (하이브리드: BM25 + Vector)
    pub async fn retrieve(&self, query: &ContextQuery) -> Result<ContextResult> {
        let start = std::time::Instant::now();

        // QMD 하이브리드 검색
        let qmd_results = self.qmd_client.search(
            &query.query,
            query.limit,
            true, // enable hybrid
        ).await
        .context("QMD search failed")?;

        // 레이어 필터링
        let filtered: Vec<QmdResult> = qmd_results.results
            .into_iter()
            .filter(|r| {
                // 신뢰도 필터
                if r.score < query.min_confidence {
                    return false;
                }

                // 레이어 매칭 (메타데이터에서 확인)
                if let Some(layer_str) = r.metadata.get("layer") {
                    if let Ok(layer) = serde_json::from_str::<ContextLayer>(layer_str) {
                        return query.layers.contains(&layer);
                    }
                }

                true
            })
            .collect();

        // 컨텍스트 항목 변환
        let items: Vec<ContextItem> = filtered
            .into_iter()
            .map(|r| self.qmd_result_to_context(r))
            .collect();

        let search_time_ms = start.elapsed().as_millis() as u64;

        // 캐시 업데이트
        {
            let mut cache = self.cache.write().await;
            cache.insert(query.query.clone(), items.clone());
        }

        Ok(ContextResult {
            total_found: items.len(),
            items,
            search_time_ms,
            layers_queried: query.layers.clone(),
        })
    }

    /// QMD 결과를 ContextItem으로 변환
    fn qmd_result_to_context(&self, result: QmdResult) -> ContextItem {
        let layer = result.metadata
            .get("layer")
            .and_then(|l| serde_json::from_str::<ContextLayer>(l).ok())
            .unwrap_or(ContextLayer::RuntimeContext);

        let item_type = result.metadata
            .get("item_type")
            .and_then(|t| serde_json::from_str::<ContextType>(t).ok())
            .unwrap_or(ContextType::Observation);

        let validated = result.metadata
            .get("validated")
            .and_then(|v| serde_json::from_str::<bool>(v).ok())
            .unwrap_or(false);

        ContextItem {
            id: result.id,
            layer,
            content: result.content,
            source: PathBuf::from(result.metadata.get("source").unwrap_or(&"".to_string())),
            confidence: result.score,
            created_at: chrono::Utc::now(),
            last_accessed: chrono::Utc::now(),
            access_count: 1,
            tags: result.metadata.get("tags")
                .and_then(|t| serde_json::from_str::<Vec<String>>(t).ok())
                .unwrap_or_default(),
            metadata: ContextMetadata {
                item_type,
                validated,
                domain: result.metadata.get("domain").cloned(),
                related_items: result.metadata.get("related")
                    .and_then(|r| serde_json::from_str::<Vec<String>>(r).ok())
                    .unwrap_or_default(),
            },
        }
    }

    /// 캐시된 결과 확인
    pub async fn get_cached(&self, query: &str) -> Option<Vec<ContextItem>> {
        let cache = self.cache.read().await;
        cache.get(query).cloned()
    }

    /// QMD 헬스체크
    pub async fn health_check(&self) -> Result<bool> {
        self.qmd_client.health_check().await
            .context("QMD health check failed")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_retrieval_config_default() {
        let config = RetrievalConfig::default();
        assert_eq!(config.qmd_base_url, "http://localhost:3719");
        assert_eq!(config.default_limit, 10);
        assert_eq!(config.min_confidence, 0.3);
    }
}
```

**Step 2: 테스트 작성**

```rust
// tests/muse/context/retrieval_test.rs

use gido::muse::context::retrieval::{ContextRetrieval, RetrievalConfig};
use gido::muse::context::layers::*;

#[tokio::test]
async fn test_context_retrieval_creation() {
    let config = RetrievalConfig::default();
    let retrieval = ContextRetrieval::new(config);
    assert!(retrieval.is_ok());
}

#[tokio::test]
async fn test_retrieve_with_empty_query() {
    let config = RetrievalConfig::default();
    let retrieval = ContextRetrieval::new(config).unwrap();

    let query = ContextQuery {
        query: String::new(),
        ..Default::default()
    };

    // QMD가 없으므로 에러 예상
    let result = retrieval.retrieve(&query).await;
    assert!(result.is_err());
}
```

**Step 3: 커밋**

```bash
git add GIDO/src/muse/context/retrieval.rs
git add tests/muse/context/
git commit -m "feat(muse): add hybrid context retrieval

- ContextRetrieval with QMD client integration
- Layer-based filtering
- Confidence-based ranking
- In-memory cache for repeated queries
- Unit tests for retrieval logic"
```

---

## Task 3: Claude Code 컨텍스트 주입기

**Files:**
- Create: `GIDO/src/muse/context/injector.rs`
- Update: `GIDO/src/muse/context/mod.rs`
- Test: `GIDO/tests/muse/context/injector_test.rs`

**Step 1: injector.rs 생성**

```rust
// src/muse/context/injector.rs

use super::layers::*;
use anyhow::{Context, Result};
use std::path::PathBuf;

/// 주입 전략
#[derive(Debug, Clone, Copy)]
pub enum InjectionStrategy {
    /// 파일로 주입 (context.txt)
    File,
    /// 환경 변수로 주입
    EnvVar,
    /// 훅을 통한 직접 주입
    Hook,
}

/// 주입 구성
#[derive(Debug, Clone)]
pub struct InjectionConfig {
    pub strategy: InjectionStrategy,
    pub max_tokens: usize,
    pub max_items: usize,
    pub inject_layer_labels: bool,
    pub context_file_path: PathBuf,
}

impl Default for InjectionConfig {
    fn default() -> Self {
        Self {
            strategy: InjectionStrategy::File,
            max_tokens: 4000,
            max_items: 10,
            inject_layer_labels: true,
            context_file_path: PathBuf::from(".gido/muse/context.txt"),
        }
    }
}

/// 컨텍스트 주입기
pub struct ContextInjector {
    config: InjectionConfig,
}

impl ContextInjector {
    pub fn new(config: InjectionConfig) -> Self {
        Self { config }
    }

    /// 컨텍스트를 Claude Code에 주입
    pub fn inject(&self, result: &ContextResult) -> Result<String> {
        let formatted = self.format_context(result)?;

        match self.config.strategy {
            InjectionStrategy::File => {
                self.inject_to_file(&formatted)?;
                Ok(formatted)
            }
            InjectionStrategy::EnvVar => {
                self.inject_to_env_var(&formatted)?;
                Ok(formatted)
            }
            InjectionStrategy::Hook => {
                // 훅 기반 주입 (구현은 hooks 모듈과 협력)
                Ok(formatted)
            }
        }
    }

    /// 컨텍스트 포맷팅
    fn format_context(&self, result: &ContextResult) -> Result<String> {
        let mut output = String::new();

        output.push_str("# GIDO MUSE Context\n\n");
        output.push_str(&format!("Retrieved {} items in {}ms\n\n",
            result.total_found,
            result.search_time_ms
        ));

        // 레이어별 그룹화
        let mut by_layer: std::collections::HashMap<ContextLayer, Vec<&ContextItem>> =
            std::collections::HashMap::new();

        for item in &result.items {
            by_layer.entry(item.layer.clone()).or_default().push(item);
        }

        // 레이어 순서대로 출력
        for layer in &result.layers_queried {
            if let Some(items) = by_layer.get(layer) {
                if self.config.inject_layer_labels {
                    output.push_str(&format!("## {} ({})\n\n",
                        layer.as_str().to_uppercase(),
                        items.len()
                    ));
                }

                for (idx, item) in items.iter().enumerate() {
                    output.push_str(&format!("{}. {}\n", idx + 1, item.id));
                    output.push_str(&format!("   Confidence: {:.2}\n", item.confidence));
                    if !item.tags.is_empty() {
                        output.push_str(&format!("   Tags: {}\n", item.tags.join(", ")));
                    }
                    output.push_str(&format!("   Source: {}\n", item.source.display()));
                    output.push_str(&format!("   Content: {}\n\n",
                        self.truncate(&item.content, 500)));
                }
            }
        }

        Ok(output)
    }

    /// 파일로 주입
    fn inject_to_file(&self, content: &str) -> Result<()> {
        std::fs::write(&self.config.context_file_path, content)
            .context("Failed to write context file")?;
        Ok(())
    }

    /// 환경 변수로 주입
    fn inject_to_env_var(&self, content: &str) -> Result<()> {
        std::env::set_var("GIDO_MUSE_CONTEXT", content);
        Ok(())
    }

    /// 텍스트 자르기
    fn truncate(&self, text: &str, max_len: usize) -> String {
        if text.len() <= max_len {
            return text.to_string();
        }
        format!("{}...", &text[..max_len])
    }

    /// 토큰 수 추정 (대략적)
    pub fn estimate_tokens(&self, result: &ContextResult) -> usize {
        result.items
            .iter()
            .map(|item| item.content.len() / 4) // 대략 4文字 = 1 token
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn create_mock_item(id: &str, layer: ContextLayer, content: &str) -> ContextItem {
        ContextItem {
            id: id.to_string(),
            layer,
            content: content.to_string(),
            source: PathBuf::from("/test/path"),
            confidence: 0.8,
            created_at: Utc::now(),
            last_accessed: Utc::now(),
            access_count: 1,
            tags: vec!["test".to_string()],
            metadata: ContextMetadata {
                item_type: ContextType::Knowledge,
                validated: true,
                domain: None,
                related_items: vec![],
            },
        }
    }

    #[test]
    fn test_format_context() {
        let injector = ContextInjector::new(InjectionConfig::default());

        let result = ContextResult {
            items: vec![
                create_mock_item("ctx_001", ContextLayer::ProjectRules, "Test rule"),
            ],
            total_found: 1,
            search_time_ms: 100,
            layers_queried: vec![ContextLayer::ProjectRules],
        };

        let formatted = injector.format_context(&result).unwrap();
        assert!(formatted.contains("GIDO MUSE Context"));
        assert!(formatted.contains("PROJECT_RULES"));
        assert!(formatted.contains("ctx_001"));
    }

    #[test]
    fn test_estimate_tokens() {
        let injector = ContextInjector::new(InjectionConfig::default());

        let result = ContextResult {
            items: vec![
                create_mock_item("ctx_001", ContextLayer::ProjectRules, "A".repeat(400)),
            ],
            total_found: 1,
            search_time_ms: 100,
            layers_queried: vec![ContextLayer::ProjectRules],
        };

        let tokens = injector.estimate_tokens(&result);
        assert!(tokens > 90 && tokens < 110); // 400 / 4 = 100
    }
}
```

**Step 2: 커밋**

```bash
git add GIDO/src/muse/context/injector.rs
git commit -m "feat(muse): add Claude Code context injector

- ContextInjector with multiple strategies
- Layer-based formatting
- Token estimation
- File/EnvVar/Hook injection support
- Unit tests for formatting logic"
```

---

## Task 4: Knowledge vs Learnings 분리

**Files:**
- Create: `GIDO/src/muse/knowledge.rs`
- Create: `GIDO/src/muse/migration.rs`
- Test: `GIDO/tests/muse/knowledge_test.rs`

**Step 1: knowledge.rs 생성**

```rust
// src/muse/knowledge.rs

use crate::muse::context::layers::{ContextItem, ContextType, ContextLayer};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Knowledge vs Learnings 분리 (Dash 영감)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeEntry {
    pub id: String,
    pub pattern: String,
    pub validated: bool,
    pub source: KnowledgeSource,
    pub confidence: f64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub accepts: u32,
    pub rejects: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KnowledgeSource {
    Manual,
    AutoDiscovered,
    TeamInherited,
    ValidatedPattern,
}

/// 학습 항목
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningEntry {
    pub id: String,
    pub pattern: String,
    pub error_count: u32,
    pub auto_discovered: bool,
    pub confidence: f64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
}

/// Knowledge 관리자
pub struct KnowledgeManager {
    validated_path: PathBuf,
    learnings_path: PathBuf,
}

impl KnowledgeManager {
    pub fn new(base_path: PathBuf) -> Self {
        let validated_path = base_path.join("knowledge/validated");
        let learnings_path = base_path.join("knowledge/learnings");

        // 디렉토리 생성
        std::fs::create_dir_all(&validated_path).ok();
        std::fs::create_dir_all(&learnings_path).ok();

        Self {
            validated_path,
            learnings_path,
        }
    }

    /// 검증된 패턴 추가
    pub fn add_validated(&self, entry: KnowledgeEntry) -> Result<()> {
        let path = self.validated_path.join(format!("{}.json", entry.id));
        let content = serde_json::to_string_pretty(&entry)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// 학습 패턴 추가
    pub fn add_learning(&self, entry: LearningEntry) -> Result<()> {
        let path = self.learnings_path.join(format!("{}.json", entry.id));
        let content = serde_json::to_string_pretty(&entry)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// 승격 조건 확인 (Learnings → Knowledge)
    pub fn check_promotion(&self, learning: &LearningEntry) -> bool {
        learning.confidence >= 0.7
            && learning.accepts >= 3
            && learning.error_count >= 3
    }

    /// 학습 패턴을 검증된 패턴으로 승격
    pub fn promote(&self, learning_id: &str) -> Result<KnowledgeEntry> {
        let learning_path = self.learnings_path.join(format!("{}.json", learning_id));
        let content = std::fs::read_to_string(&learning_path)?;
        let learning: LearningEntry = serde_json::from_str(&content)?;

        if !self.check_promotion(&learning) {
            anyhow::bail!("Learning does not meet promotion criteria");
        }

        let knowledge = KnowledgeEntry {
            id: format!("k_{}", learning_id),
            pattern: learning.pattern.clone(),
            validated: true,
            source: KnowledgeSource::ValidatedPattern,
            confidence: 1.0,
            created_at: learning.created_at,
            accepts: learning.accepts,
            rejects: learning.rejects,
        };

        self.add_validated(knowledge.clone())?;

        // 학습 파일 삭제
        std::fs::remove_file(learning_path)?;

        Ok(knowledge)
    }

    /// 모든 검증된 패턴 로드
    pub fn load_validated(&self) -> Result<Vec<KnowledgeEntry>> {
        let mut entries = Vec::new();

        for entry in std::fs::read_dir(&self.validated_path)
            .context("Failed to read validated directory")?
        {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                let content = std::fs::read_to_string(&path)?;
                let knowledge: KnowledgeEntry = serde_json::from_str(&content)?;
                entries.push(knowledge);
            }
        }

        Ok(entries)
    }

    /// 모든 학습 패턴 로드
    pub fn load_learnings(&self) -> Result<Vec<LearningEntry>> {
        let mut entries = Vec::new();

        for entry in std::fs::read_dir(&self.learnings_path)
            .context("Failed to read learnings directory")?
        {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                let content = std::fs::read_to_string(&path)?;
                let learning: LearningEntry = serde_json::from_str(&content)?;
                entries.push(learning);
            }
        }

        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_knowledge_manager_creation() {
        let temp_dir = tempfile::tempdir().unwrap();
        let manager = KnowledgeManager::new(temp_dir.path().to_path_buf());

        assert!(manager.validated_path.exists());
        assert!(manager.learnings_path.exists());
    }

    #[test]
    fn test_promotion_criteria() {
        let temp_dir = tempfile::tempdir().unwrap();
        let manager = KnowledgeManager::new(temp_dir.path().to_path_buf());

        let learning = LearningEntry {
            id: "l_001".to_string(),
            pattern: "Test pattern".to_string(),
            error_count: 5,
            auto_discovered: true,
            confidence: 0.8,
            created_at: chrono::Utc::now(),
            last_seen: chrono::Utc::now(),
            accepts: 5,
            rejects: 0,
        };

        assert!(manager.check_promotion(&learning));
    }
}
```

**Step 2: migration.rs 생성**

```rust
// src/muse/migration.rs

use anyhow::{Context, Result};
use std::path::PathBuf;

/// 스키마 마이그레이션 (Phase 2 → Phase 8)
pub struct SchemaMigration {
    muse_path: PathBuf,
}

impl SchemaMigration {
    pub fn new(muse_path: PathBuf) -> Self {
        Self { muse_path }
    }

    /// 기존 patterns.jsonl → knowledge/learnings 마이그레이션
    pub fn migrate_patterns_to_learnings(&self) -> Result<usize> {
        let patterns_path = self.muse_path.join("patterns.jsonl");
        let learnings_path = self.muse_path.join("knowledge/learnings");

        if !patterns_path.exists() {
            return Ok(0);
        }

        std::fs::create_dir_all(&learnings_path)?;

        let file = std::fs::File::open(&patterns_path)?;
        let reader = std::io::BufReader::new(file);
        let mut count = 0;

        for line in std::io::BufRead::lines(reader) {
            let line = line?;
            if let Ok(pattern) = serde_json::from_str::<serde_json::Value>(&line) {
                let learning_id = pattern["id"].as_str().unwrap_or("unknown");
                let content = serde_json::to_string_pretty(&pattern)?;

                let dest_path = learnings_path.join(format!("{}.json", learning_id));
                std::fs::write(dest_path, content)?;
                count += 1;
            }
        }

        // 백업 후 원본 삭제
        let backup_path = self.muse_path.join("patterns.jsonl.backup");
        std::fs::rename(&patterns_path, &backup_path)?;

        Ok(count)
    }

    /// 기존 instincts → knowledge/validated 마이그레이션
    pub fn migrate_instincts_to_validated(&self) -> Result<usize> {
        let instincts_path = self.muse_path.join("instincts/personal");
        let validated_path = self.muse_path.join("knowledge/validated");

        if !instincts_path.exists() {
            return Ok(0);
        }

        std::fs::create_dir_all(&validated_path)?;

        let mut count = 0;

        for entry in std::fs::read_dir(&instincts_path)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                let content = std::fs::read_to_string(&path)?;
                let instinct: serde_json::Value = serde_json::from_str(&content)?;

                let id = instinct["id"].as_str().unwrap_or("unknown");
                let dest_path = validated_path.join(format!("{}.json", id));
                std::fs::write(dest_path, content)?;
                count += 1;
            }
        }

        Ok(count)
    }

    /// 전체 마이그레이션 실행
    pub fn migrate_all(&self) -> Result<MigrationReport> {
        let patterns_count = self.migrate_patterns_to_learnings()?;
        let instincts_count = self.migrate_instincts_to_validated()?;

        Ok(MigrationReport {
            patterns_migrated: patterns_count,
            instincts_migrated: instincts_count,
        })
    }
}

#[derive(Debug)]
pub struct MigrationReport {
    pub patterns_migrated: usize,
    pub instincts_migrated: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_migration_creation() {
        let temp_dir = tempfile::tempdir().unwrap();
        let migration = SchemaMigration::new(temp_dir.path().to_path_buf());
        assert_eq!(migration.muse_path, temp_dir.path());
    }
}
```

**Step 3: 커밋**

```bash
git add GIDO/src/muse/knowledge.rs
git add GIDO/src/muse/migration.rs
git commit -m "feat(muse): add knowledge vs learnings separation

- KnowledgeManager for validated patterns
- LearningEntry for auto-discovered patterns
- Promotion criteria (confidence 0.7+ + 3 accepts)
- SchemaMigration for patterns.jsonl → knowledge/
- Unit tests for migration logic"
```

---

## Task 5: CLI 통합

**Files:**
- Update: `GIDO/src/commands/muse.rs`

**Step 1: context 명령어 추가**

```rust
// src/commands/muse.rs (추가)

use crate::muse::context::*;
use crate::muse::knowledge::*;
use anyhow::Result;

/// 컨텍스트 검색 명령어
pub struct ContextCommand {
    retrieval: ContextRetrieval,
    injector: ContextInjector,
}

impl ContextCommand {
    pub async fn search(query: &str, layers: Option<Vec<&str>>, limit: usize) -> Result<ContextResult> {
        let config = RetrievalConfig::default();
        let retrieval = ContextRetrieval::new(config)?;

        let query_layers = if let Some(layer_strs) = layers {
            layer_strs.iter()
                .filter_map(|s| ContextLayer::from_str(s))
                .collect()
        } else {
            ContextLayer::all()
        };

        let context_query = ContextQuery {
            query: query.to_string(),
            layers: query_layers,
            limit,
            ..Default::default()
        };

        retrieval.retrieve(&context_query).await
    }

    pub fn inject_context(result: &ContextResult) -> Result<String> {
        let injector = ContextInjector::new(InjectionConfig::default());
        injector.inject(result)
    }

    pub fn list_knowledge() -> Result<Vec<KnowledgeEntry>> {
        let base_path = std::path::PathBuf::from(".gido/muse");
        let manager = KnowledgeManager::new(base_path);
        manager.load_validated()
    }

    pub fn list_learnings() -> Result<Vec<LearningEntry>> {
        let base_path = std::path::PathBuf::from(".gido/muse");
        let manager = KnowledgeManager::new(base_path);
        manager.load_learnings()
    }

    pub fn promote_learning(learning_id: &str) -> Result<KnowledgeEntry> {
        let base_path = std::path::PathBuf::from(".gido/muse");
        let manager = KnowledgeManager::new(base_path);
        manager.promote(learning_id)
    }

    pub fn migrate_schema() -> Result<MigrationReport> {
        let muse_path = std::path::PathBuf::from(".gido/muse");
        let migration = SchemaMigration::new(muse_path);
        migration.migrate_all()
    }
}
```

**Step 2: clap 정의 업데이트**

```rust
// src/commands/muse.rs (clap 추가)

#[derive(Subcommand)]
pub enum MuseSubcommand {
    /// Search context using hybrid retrieval
    Search {
        /// Search query
        query: String,
        /// Filter by layers (comma-separated)
        #[arg(short, long)]
        layers: Option<String>,
        /// Maximum results
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },
    /// List validated knowledge
    KnowledgeList,
    /// List active learnings
    LearningsList,
    /// Promote learning to knowledge
    Promote {
        /// Learning ID to promote
        id: String,
    },
    /// Migrate schema to Phase 8
    MigrateSchema,
    // ... 기존 명령어들
}
```

**Step 3: 커밋**

```bash
git add GIDO/src/commands/muse.rs
git commit -m "feat(muse): add context CLI commands

- gido muse search <query>: hybrid context search
- gido muse knowledge-list: list validated patterns
- gido muse learnings-list: list active learnings
- gido muse promote <id>: promote learning to knowledge
- gido muse migrate-schema: Phase 8 migration"
```

---

## Task 6: 웹 UI 연동

**Files:**
- Create: `GIDO/web/src/pages/MuseContext.tsx`
- Update: `GIDO/web/src/api/muse.ts`

**Step 1: API 클라이언트 업데이트**

```typescript
// web/src/api/muse.ts (추가)

export interface ContextSearchRequest {
  query: string;
  layers?: string[];
  limit?: number;
}

export interface ContextItem {
  id: string;
  layer: string;
  content: string;
  source: string;
  confidence: number;
  tags: string[];
  metadata: {
    itemType: 'Knowledge' | 'Learning' | 'Observation';
    validated: boolean;
    domain?: string;
  };
}

export interface ContextResult {
  items: ContextItem[];
  totalFound: number;
  searchTimeMs: number;
  layersQueried: string[];
}

export interface KnowledgeEntry {
  id: string;
  pattern: string;
  validated: boolean;
  source: string;
  confidence: number;
  accepts: number;
  rejects: number;
}

// Context 검색
export async function searchContext(query: string, layers?: string[], limit = 10): Promise<ContextResult> {
  const response = await fetch('/api/muse/context/search', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ query, layers, limit }),
  });
  return response.json();
}

// Knowledge 목록
export async function listKnowledge(): Promise<KnowledgeEntry[]> {
  const response = await fetch('/api/muse/knowledge');
  return response.json();
}

// Learnings 목록
export async function listLearnings(): Promise<KnowledgeEntry[]> {
  const response = await fetch('/api/muse/learnings');
  return response.json();
}

// 승격
export async function promoteLearning(id: string): Promise<KnowledgeEntry> {
  const response = await fetch(`/api/muse/learnings/${id}/promote`, {
    method: 'POST',
  });
  return response.json();
}
```

**Step 2: 컨텍스트 검색 페이지**

```typescript
// web/src/pages/MuseContext.tsx

import { useState } from 'react';
import { searchContext, ContextItem } from '../api/muse';

export default function MuseContext() {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<ContextItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [selectedLayers, setSelectedLayers] = useState<string[]>([]);

  const layers = [
    'file_structure', 'code_patterns', 'project_rules',
    'test_patterns', 'error_learnings', 'runtime_context'
  ];

  const handleSearch = async () => {
    setLoading(true);
    try {
      const data = await searchContext(query, selectedLayers, 10);
      setResults(data.items);
    } catch (error) {
      console.error('Search failed:', error);
    } finally {
      setLoading(false);
    }
  };

  const toggleLayer = (layer: string) => {
    setSelectedLayers(prev =>
      prev.includes(layer)
        ? prev.filter(l => l !== layer)
        : [...prev, layer]
    );
  };

  return (
    <div className="p-6">
      <h1 className="text-2xl font-bold mb-4">MUSE Context Search</h1>

      {/* Search Input */}
      <div className="mb-4">
        <input
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Search context..."
          className="w-full p-2 border rounded"
        />
      </div>

      {/* Layer Filters */}
      <div className="mb-4">
        <h3 className="font-semibold mb-2">Filter by Layers:</h3>
        <div className="flex flex-wrap gap-2">
          {layers.map(layer => (
            <button
              key={layer}
              onClick={() => toggleLayer(layer)}
              className={`px-3 py-1 rounded ${
                selectedLayers.includes(layer)
                  ? 'bg-blue-500 text-white'
                  : 'bg-gray-200'
              }`}
            >
              {layer}
            </button>
          ))}
        </div>
      </div>

      {/* Search Button */}
      <button
        onClick={handleSearch}
        disabled={loading}
        className="bg-blue-600 text-white px-4 py-2 rounded hover:bg-blue-700"
      >
        {loading ? 'Searching...' : 'Search'}
      </button>

      {/* Results */}
      <div className="mt-6 space-y-4">
        {results.map(item => (
          <div key={item.id} className="p-4 border rounded">
            <div className="flex justify-between items-start">
              <h3 className="font-semibold">{item.id}</h3>
              <span className="text-sm bg-gray-200 px-2 py-1 rounded">
                {item.layer}
              </span>
            </div>
            <p className="text-gray-700 mt-2">{item.content}</p>
            <div className="mt-2 text-sm text-gray-600">
              Confidence: {(item.confidence * 100).toFixed(0)}%
              {item.tags.length > 0 && (
                <span className="ml-2">
                  Tags: {item.tags.join(', ')}
                </span>
              )}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
```

**Step 3: 라우터 업데이트**

```typescript
// web/src/App.tsx (추가)

import MuseContext from './pages/MuseContext';

// ...

<Route path="/muse/context" element={<MuseContext />} />
```

**Step 4: 커밋**

```bash
git add GIDO/web/src/
git commit -m "feat(muse): add context search UI

- MuseContext page with layer filters
- Hybrid search integration
- Real-time results display
- Confidence badges
- Tag display"
```

---

## Task 7: 테스트 커버리지 80%+ 달성

**Files:**
- Update: `GIDO/tests/muse/context/`
- Create: `GIDO/tests/muse/integration/context_integration_test.rs`

**Step 1: 통합 테스트 작성**

```rust
// tests/muse/integration/context_integration_test.rs

use gido::muse::context::*;
use gido::muse::knowledge::*;
use tempfile::TempDir;

#[tokio::test]
async fn test_full_context_workflow() {
    let temp_dir = TempDir::new().unwrap();
    let base_path = temp_dir.path().join(".gido/muse");
    std::fs::create_dir_all(&base_path).unwrap();

    // 1. Knowledge 생성
    let manager = KnowledgeManager::new(base_path.clone());
    let knowledge = KnowledgeEntry {
        id: "k_001".to_string(),
        pattern: "Test pattern".to_string(),
        validated: true,
        source: knowledge::KnowledgeSource::Manual,
        confidence: 1.0,
        created_at: chrono::Utc::now(),
        accepts: 5,
        rejects: 0,
    };
    manager.add_validated(knowledge).unwrap();

    // 2. 로드 확인
    let loaded = manager.load_validated().unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, "k_001");

    // 3. Learning 생성
    let learning = LearningEntry {
        id: "l_001".to_string(),
        pattern: "Learning pattern".to_string(),
        error_count: 5,
        auto_discovered: true,
        confidence: 0.8,
        created_at: chrono::Utc::now(),
        last_seen: chrono::Utc::now(),
        accepts: 5,
        rejects: 0,
    };
    manager.add_learning(learning).unwrap();

    // 4. 승격 가능 확인
    let learnings = manager.load_learnings().unwrap();
    assert!(manager.check_promotion(&learnings[0]));
}

#[test]
fn test_context_injection() {
    let injector = ContextInjector::new(InjectionConfig::default());

    let result = ContextResult {
        items: vec![],
        total_found: 0,
        search_time_ms: 50,
        layers_queried: vec![ContextLayer::ProjectRules],
    };

    let formatted = injector.format_context(&result).unwrap();
    assert!(formatted.contains("GIDO MUSE Context"));
    assert!(formatted.contains("0 items"));
}
```

**Step 2: 커버리지 확인**

```bash
cd GIDO
cargo test --coverage
grcov . --binary-path ./target/debug/deps/ -s . -t html --branch --ignore-not-existing --ignore '../*' --ignore "/*"
```

**Step 3: 커밋**

```bash
git add tests/
git commit -m "test(muse): add context integration tests

- Full workflow test (create → load → promote)
- Injection formatting test
- Coverage report: 80%+ for context module"
```

---

## Task 8: 문서 업데이트

**Files:**
- Update: `docs/plans/GIDO_MUSE_Master_Plan.md`
- Create: `docs/muse/phase8-context-guide.md`

**Step 1: 사용 가이드 작성**

```markdown
# MUSE Phase 8: 6-Layer Context 사용 가이드

## 개요

Phase 8는 Dash 영감의 6계층 컨텍스트 모델을 구현합니다.

## 6계층 구조

| Layer | 설명 | 예시 |
|-------|------|------|
| FileStructure | 프로젝트 구조 | 모듈 관계, 파일 위치 |
| CodePatterns | 코드 패턴 | 함수형 스타일, AST 패턴 |
| ProjectRules | 프로젝트 규칙 | CLAUDE.md, constitution |
| TestPatterns | 테스트 패턴 | TDD 순서, 모킹 방식 |
| ErrorLearnings | 에러 학습 | 반복 에러, 해결책 |
| RuntimeContext | 런타임 | 현재 세션 활동 |

## CLI 사용법

```bash
# 컨텍스트 검색
gido muse search "testing patterns" --layers project_rules,test_patterns

# Knowledge 목록
gido muse knowledge-list

# Learnings 목록
gido muse learnings-list

# 승격
gido muse promote l_001

# 마이그레이션
gido muse migrate-schema
```

## API 사용법

```rust
use gido::muse::context::*;

let retrieval = ContextRetrieval::new(RetrievalConfig::default()).await?;
let result = retrieval.retrieve(&query).await?;
```
```

**Step 2: 커밋**

```bash
git add docs/
git commit -m "docs(muse): add Phase 8 usage guide

- 6-layer context overview
- CLI examples
- API usage
- Migration guide"
```

---

## 완료 체크리스트

- [x] Task 1: 6-Layer Context 타입 정의
- [x] Task 2: 하이브리드 컨텍스트 검색 (QMD 활용)
- [x] Task 3: Claude Code 컨텍스트 주입기
- [x] Task 4: Knowledge vs Learnings 분리
- [x] Task 5: CLI 통합
- [x] Task 6: 웹 UI 연동
- [x] Task 7: 테스트 커버리지 80%+ 달성
- [x] Task 8: 문서 업데이트

## 다음 단계

**Phase 9: MCP Server (2주)**
- QMD 영감 MCP 서버 구현
- Phase 7 완료 후 병렬 가능

**Phase 10: 웹 대시보드 완성 (4주)**
- Phase 5 완료 후 병렬 가능

---

*Phase 8 Implementation Plan | Created: 2026-02-08 | Author: GIDO Team*
