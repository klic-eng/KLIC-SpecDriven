//! MUSE Command Handler
//!
//! MUSE 시스템 CLI 명령어 처리

use colored::Colorize;

/// MUSE 명령어
#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    /// 패턴에서 제안 생성
    Suggest,

    /// 대기 중 제안 목록
    Suggestions,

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

    /// 진화 제안 생성
    Evolve {
        /// 특정 도메인만 (선택)
        #[arg(short, long)]
        domain: Option<String>,
    },

    /// MUSE 상태 확인
    Status,

    /// MUSE 통계
    Stats,

    /// 키워드 검색 (BM25)
    Search {
        /// 검색 쿼리
        query: String,
    },

    /// 시맨틱 검색 (Vector)
    Vsearch {
        /// 검색 쿼리
        query: String,
    },

    /// 하이브리드 검색 (Re-ranking)
    Query {
        /// 검색 쿼리
        query: String,
    },

    /// 컨텍스트 수집 실행
    Collect {
        /// 특정 레이어만 (선택)
        #[arg(short, long)]
        layer: Option<String>,

        /// 병렬 실행
        #[arg(short, long)]
        parallel: bool,

        /// 기존 컨텍스트 초기화 후 수집
        #[arg(short, long)]
        reset: bool,
    },
}

impl MuseCommand {
    /// 명령어 실행
    pub async fn run(self) -> Result<(), String> {
        match &self {
            MuseCommand::Suggest => {
                self.run_suggest().await
            }

            MuseCommand::Suggestions => {
                self.run_suggestions().await
            }

            MuseCommand::Accept { id } => {
                self.accept_suggestion(id, None).await
            }

            MuseCommand::Reject { id, reason } => {
                self.reject_suggestion(id, reason.clone()).await
            }

            MuseCommand::Evolve { domain } => {
                self.evolve(domain.clone()).await
            }

            MuseCommand::Status => {
                self.show_status().await
            }

            MuseCommand::Stats => {
                self.show_stats().await
            }

            MuseCommand::Search { query } => {
                self.run_search(query).await
            }

            MuseCommand::Vsearch { query } => {
                self.run_vsearch(query).await
            }

            MuseCommand::Query { query } => {
                self.run_query(query).await
            }

            MuseCommand::Collect { layer, parallel, reset } => {
                self.run_collect(layer.clone(), *parallel, *reset).await
            }
        }
    }

    /// 제안 생성 명령어
    async fn run_suggest(&self) -> Result<(), String> {
        use gido::muse::generators::GeneratorEngine;
        use gido::muse::storage::JsonlStorage;
        use gido::muse::analyzers::AnalyzerResult;
        use gido::gido_paths;

        println!("{}", "\n═══════════════════════════════════════════════════════════════".cyan());
        println!("{}", "  MUSE 패턴 생성기".cyan().bold());
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
        println!();

        println!("{} 관찰 데이터에서 패턴 로딩 중...", "🔍".cyan());

        // 1. patterns.jsonl 로드 (관찰 데이터에서 패턴 분석)
        let observations_path = gido_paths::muse_dir().join("observations.jsonl");

        // 관찰 데이터가 없으면 안내 메시지
        if !observations_path.exists() {
            println!("{} 관찰 데이터를 찾을 수 없습니다.", "ℹ".blue());
            println!("{} 관찰 데이터를 생성하려면 먼저 'gido analyze muse'를 실행하세요.", "💡".yellow());
            println!();
            println!("사용법:");
            println!("  1. 개발 중 관찰 데이터 기록");
            println!("  2. 실행: gido analyze muse");
            println!("  3. 실행: gido muse suggest");
            return Ok(());
        }

        let storage = JsonlStorage::new(observations_path);
        let observations: Vec<serde_json::Value> = storage.load_all().await?;

        if observations.is_empty() {
            println!("{} 관찰 데이터를 찾을 수 없습니다.", "ℹ".blue());
            return Ok(());
        }

        println!("{} {}개의 관찰 데이터 로드됨", "✓".green(), observations.len());

        // 2. 패턴 분석 (AnalysisEngine 사용)
        println!("{} 패턴 분석 중...", "🔬".cyan());
        let analysis_engine = gido::muse::analyzers::AnalysisEngine::new();
        let patterns_json = serde_json::to_value(&observations)
            .map_err(|e| format!("관찰 데이터 직렬화 실패: {}", e))?;

        let patterns: Vec<AnalyzerResult> = analysis_engine.analyze_all(&patterns_json);

        if patterns.is_empty() {
            println!("{} 관찰 데이터에서 패턴을 감지하지 못했습니다.", "ℹ".blue());
            println!("{} 패턴은 2+번 이상 발생해야 감지됩니다.", "💡".yellow());
            return Ok(());
        }

        println!("{} {}개의 패턴 감지됨", "✓".green(), patterns.len());

        // 2.5 패턴을 patterns.jsonl에 저장
        let patterns_path = gido_paths::muse_dir().join("patterns.jsonl");
        let pattern_storage = JsonlStorage::new(patterns_path);
        for pattern in &patterns {
            pattern_storage.append(pattern).await.ok();
        }

        // 3. 생성기 실행
        println!("{} 제안 생성 중...", "🎨".purple());
        let engine = GeneratorEngine::new();
        let suggestions = engine.generate_all(&patterns);

        if suggestions.is_empty() {
            println!("{} 생성된 제안이 없습니다.", "ℹ".blue());
            println!("{} 패턴이 임계값을 충족하지 않을 수 있습니다 (신뢰도 >= 0.7).", "💡".yellow());
            return Ok(());
        }

        // 4. suggestions.jsonl에 저장
        println!("{} 제안 저장 중...", "💾".yellow());
        engine.save_suggestions(&suggestions).await?;

        // 5. 결과 출력
        println!();
        println!("{}", "✅ 생성된 제안:".green().bold());

        for (i, suggestion) in suggestions.iter().enumerate() {
            let icon = match suggestion.suggestion_type {
                gido::muse::generators::SuggestionType::Skill => "📜",
                gido::muse::generators::SuggestionType::Rule => "📋",
                gido::muse::generators::SuggestionType::Hook => "🪝",
            };

            println!("  {} {}. {} (confidence: {:.2})",
                icon,
                i + 1,
                suggestion.title.bold(),
                suggestion.confidence
            );
        }

        println!();
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
        println!("{} Saved to {}", "💾".yellow(), ".gido/muse/suggestions.jsonl".cyan());
        println!("{} Run 'gido muse suggestions' to view details", "💡".yellow());
        println!("{} Run 'gido muse accept <id>' to apply a suggestion (Phase 5)", "💡".yellow());
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());

        Ok(())
    }

    /// 제안 목록 명령어
    async fn run_suggestions(&self) -> Result<(), String> {
        use gido::muse::generators::GeneratorEngine;

        println!("{}", "\n═══════════════════════════════════════════════════════════════".cyan());
        println!("{}", "  Pending Suggestions".cyan().bold());
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
        println!();

        let engine = GeneratorEngine::new();
        let suggestions = engine.load_suggestions().await?;

        if suggestions.is_empty() {
            println!("{} No pending suggestions.", "ℹ".blue());
            println!("{} Run 'gido muse suggest' to generate suggestions.", "💡".yellow());
            return Ok(());
        }

        for (i, suggestion) in suggestions.iter().enumerate() {
            let icon = match suggestion.suggestion_type {
                gido::muse::generators::SuggestionType::Skill => "📜",
                gido::muse::generators::SuggestionType::Rule => "📋",
                gido::muse::generators::SuggestionType::Hook => "🪝",
            };

            println!("{} {}. {}", icon, (i + 1).to_string().bold(), suggestion.title.bold());
            println!("   {} ID: {}", "📌".blue(), suggestion.id);
            println!("   {} Confidence: {:.2}", "📊".blue(), suggestion.confidence);
            println!("   {} Type: {:?}", "🏷️ ".blue(), suggestion.suggestion_type);
            println!();
        }

        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());

        Ok(())
    }

    /// 제안 수락 처리
    async fn accept_suggestion(&self, id: &str, comment: Option<String>) -> Result<(), String> {
        use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};
        use gido::muse::generators::Suggestion;
        use gido::muse::storage::JsonlStorage;
        use gido::gido_paths;

        println!("{} Accepting suggestion: {}", "✅".green(), id.bold());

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
        let new_confidence = FeedbackAction::Accept.update_confidence(suggestion.confidence);

        println!("   {} Confidence: {:.2} → {:.2}", "📊".blue(), suggestion.confidence, new_confidence);

        // 4. 제안 적용 (타입별)
        match suggestion.suggestion_type {
            gido::muse::generators::SuggestionType::Skill => {
                println!("   {} Skill applied!", "📜".purple());
                println!("   {} Run '/gido:muse' to use the learned skill", "💡".yellow());
            }
            gido::muse::generators::SuggestionType::Rule => {
                println!("   {} Rule added to CLAUDE.md", "📋".blue());
                // TODO: CLAUDE.md에 규칙 추가
            }
            gido::muse::generators::SuggestionType::Hook => {
                println!("   {} Hook installed", "🪝".cyan());
                // TODO: 훅 스크립트 설치
            }
        }

        println!();
        println!("{} Feedback saved. Continue using GIDO to improve suggestions!", "💾".yellow());

        Ok(())
    }

    /// 제안 거부 처리
    async fn reject_suggestion(&self, id: &str, reason: Option<String>) -> Result<(), String> {
        use gido::muse::feedback::{Feedback, FeedbackAction, FeedbackStore};
        use gido::muse::generators::Suggestion;
        use gido::muse::storage::JsonlStorage;
        use gido::gido_paths;

        println!("{} Rejecting suggestion: {}", "❌".red(), id.bold());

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
        let new_confidence = FeedbackAction::Reject.update_confidence(suggestion.confidence);

        println!("   {} Confidence: {:.2} → {:.2}", "📊".blue(), suggestion.confidence, new_confidence);

        if let Some(r) = reason {
            println!("   {} Reason: {}", "💬".blue(), r);
        }

        println!();
        println!("{} Feedback saved. Thanks for helping improve GIDO!", "💾".yellow());

        Ok(())
    }

    /// MUSE 상태 출력
    async fn show_status(&self) -> Result<(), String> {
        use gido::gido_paths;
        use std::path::Path;

        println!("{} MUSE System Status\n", "🔍".cyan());

        let muse_dir = gido_paths::muse_dir();

        // 파일 존재 확인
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

        // Instincts count (stored as individual JSON files)
        let instinct_count = {
            use gido::muse::instincts::InstinctStore;
            InstinctStore::from_project().list_all().unwrap_or_default().len()
        };

        println!("Data Files:");
        check_file("observations.jsonl", &muse_dir.join("observations.jsonl"));
        check_file("patterns.jsonl", &muse_dir.join("patterns.jsonl"));
        // Count instincts.jsonl separately for display
        let instincts_jsonl = muse_dir.join("instincts.jsonl");
        let jsonl_count = if instincts_jsonl.exists() {
            std::fs::read_to_string(&instincts_jsonl)
                .map(|c| c.lines().filter(|l| !l.trim().is_empty()).count())
                .unwrap_or(0)
        } else { 0 };
        // personal_count = total - jsonl (since list_all() includes both)
        let personal_count = if instinct_count > jsonl_count { instinct_count - jsonl_count } else { 0 };
        println!("  {} instincts ({} total: {} in jsonl, {} in personal/)",
            if instinct_count > 0 { "✅" } else { "⚪" },
            instinct_count, jsonl_count, personal_count
        );
        check_file("suggestions.jsonl", &muse_dir.join("suggestions.jsonl"));
        check_file("feedback.jsonl", &muse_dir.join("feedback.jsonl"));

        check_file("context.jsonl", &muse_dir.join("context.jsonl"));

        println!("\nMarkdown Files:");
        check_file("SOUL.md", &muse_dir.join("soul.md"));
        check_file("MEMORY.md", &muse_dir.join("memory.md"));
        check_file("HEARTBEAT.md", &muse_dir.join("heartbeat.md"));

        // 6계층 컨텍스트 현황
        let context_path = muse_dir.join("context.jsonl");
        if context_path.exists() {
            use gido::muse::context::{ContextCollectorService, ContextLayer};
            if let Ok(service) = ContextCollectorService::new() {
                if let Ok(status) = service.status() {
                    if status.total_items > 0 {
                        println!("\n6-Layer Context ({} items):", status.total_items);
                        for layer in ContextLayer::all() {
                            let count = status.items_per_layer.get(layer.as_str()).unwrap_or(&0);
                            let icon = if *count > 0 { "  ✅" } else { "  ❌" };
                            println!("{} Layer {}: {} - {} items", icon, layer.priority(), layer.korean_name(), count);
                        }
                        println!("\n  Run 'gido muse collect' to refresh context");
                    } else {
                        println!("\n6-Layer Context: ⚪ Empty");
                        println!("  Run 'gido muse collect' to populate context");
                    }
                }
            }
        } else {
            println!("\n6-Layer Context: ⚪ Not collected");
            println!("  Run 'gido muse collect' to start context collection");
        }

        Ok(())
    }

    /// MUSE 통계 출력
    async fn show_stats(&self) -> Result<(), String> {
        use gido::muse::feedback::{FeedbackAction, FeedbackStore};
        use gido::muse::generators::Suggestion;
        use gido::muse::storage::JsonlStorage;
        use gido::gido_paths;

        println!("{} MUSE Statistics\n", "📊".cyan());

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
        println!("  {} Accept: {}", "✅".green(), accept_count);
        println!("  {} Reject: {}", "❌".red(), reject_count);

        if !all_feedback.is_empty() {
            let rate = accept_count as f64 / all_feedback.len() as f64;
            println!("  Accept Rate: {:.1}%", rate * 100.0);
        }

        // 패턴/제안 수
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

    /// 진화 제안 생성
    async fn evolve(&self, domain_filter: Option<String>) -> Result<(), String> {
        use gido::muse::evolve::EvolutionGenerator;
        use gido::muse::instincts::InstinctStore;
        use gido::muse::domains::Domain;

        println!("{} Analyzing instincts for evolution...\n", "🧬".cyan());

        // 1. 본능 로드
        let store = InstinctStore::from_project();
        let instincts = store.list_all()?;

        if instincts.is_empty() {
            println!("{} No instincts found. Learn more patterns first!", "ℹ".blue());
            println!("   Run 'gido muse analyze' to detect patterns.");
            return Ok(());
        }

        println!("{} Loaded {} instincts\n", "📊".blue(), instincts.len());

        // 2. 진화 생성기 실행
        let generator = EvolutionGenerator::new();

        let proposals = if let Some(domain_name) = domain_filter {
            // 특정 도메인만
            let _domain = match domain_name.as_str() {
                "testing" => Domain::Testing,
                "code-style" => Domain::CodeStyle,
                "debugging" => Domain::Debugging,
                _ => return Err(format!("Unknown domain: {}", domain_name)),
            };

            let filtered: Vec<_> = instincts.iter()
                .filter(|i| i.domain == domain_name)
                .cloned()
                .collect();

            generator.generate(&filtered)
        } else {
            // 전체 도메인
            generator.generate(&instincts)
        };

        if proposals.is_empty() {
            println!("{} No domains ready for evolution.", "ℹ".blue());
            println!("   Requirements: 5+ instincts, 0.6+ avg confidence\n");

            // 도메인별 현황
            let clusters = generator.clusterer.cluster(&instincts);

            for (domain, instincts) in clusters {
                println!("  {} ({} instincts)", domain, instincts.len());
            }

            return Ok(());
        }

        // 3. 제안 출력
        println!("{} Found {} evolution proposals:\n", "✅".green(), proposals.len());

        for (i, proposal) in proposals.iter().enumerate() {
            println!("{}. {}", i + 1, proposal.suggested_skill_name);
            println!("   {}", proposal.description());
            println!("   Instincts: {}", proposal.instincts.join(", "));
            println!();
        }

        // 4. 저장
        generator.save_proposals(&proposals).await?;

        println!("{} Proposals saved to .gido/muse/proposals.jsonl", "💾".yellow());
        println!("{} Review proposals and accept applicable ones", "💡".yellow());

        Ok(())
    }

    /// 키워드 검색 (BM25)
    async fn run_search(&self, query: &str) -> Result<(), String> {
        use gido::muse::search::{HybridSearch, QmdClient};

        println!("{}", "\n═══════════════════════════════════════════════════════════════".cyan());
        println!("{}", "  MUSE Search (BM25)".cyan().bold());
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
        println!();

        let client = QmdClient::from_project();
        let mut search = HybridSearch::new(client);

        println!("{} Searching for: {}", "🔍".cyan(), query);
        println!();

        match search.search(query).await {
            Ok(results) => {
                if results.is_empty() {
                    println!("{} No results found", "ℹ".blue());
                } else {
                    println!("{} Found {} results:\n", "✅".green(), results.len());
                    for (i, result) in results.iter().enumerate() {
                        println!("{}. [{}]", i + 1, match result.source {
                            gido::muse::search::SearchSource::Qmd => "QMD",
                            gido::muse::search::SearchSource::Fallback => "Fallback",
                        });
                        println!("   Score: {:.2}", result.score);
                        println!("   Content: {}", result.content.chars().take(100).collect::<String>());
                        println!();
                    }
                }
            }
            Err(e) => {
                println!("{} Search failed: {}", "✗".red(), e);
            }
        }

        Ok(())
    }

    /// 시맨틱 검색 (Vector)
    async fn run_vsearch(&self, query: &str) -> Result<(), String> {
        use gido::muse::search::{HybridSearch, QmdClient};

        println!("{}", "\n═══════════════════════════════════════════════════════════════".cyan());
        println!("{}", "  MUSE Vector Search".cyan().bold());
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
        println!();

        let client = QmdClient::from_project();
        let mut search = HybridSearch::new(client);

        println!("{} Vector searching for: {}", "🔍".cyan(), query);
        println!();

        match search.vsearch(query).await {
            Ok(results) => {
                if results.is_empty() {
                    println!("{} No results found", "ℹ".blue());
                } else {
                    println!("{} Found {} results:\n", "✅".green(), results.len());
                    for (i, result) in results.iter().enumerate() {
                        println!("{}. {}", i + 1, result.id);
                        println!("   Score: {:.2}", result.score);
                        println!("   Content: {}", result.content.chars().take(100).collect::<String>());
                        println!();
                    }
                }
            }
            Err(e) => {
                println!("{} Vector search failed: {}", "✗".red(), e);
                println!("{} Note: Vector search requires QMD to be available", "💡".yellow());
                println!("{} Start QMD: docker-compose up -d qmd", "💡".yellow());
            }
        }

        Ok(())
    }

    /// 하이브리드 검색 (Re-ranking)
    async fn run_query(&self, query: &str) -> Result<(), String> {
        use gido::muse::search::{HybridSearch, QmdClient};

        println!("{}", "\n═══════════════════════════════════════════════════════════════".cyan());
        println!("{}", "  MUSE Hybrid Search (Re-ranking)".cyan().bold());
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
        println!();

        let client = QmdClient::from_project();
        let mut search = HybridSearch::new(client);

        println!("{} Hybrid searching for: {}", "🔍".cyan(), query);
        println!();

        match search.query(query).await {
            Ok(results) => {
                if results.is_empty() {
                    println!("{} No results found", "ℹ".blue());
                } else {
                    println!("{} Found {} results:\n", "✅".green(), results.len());
                    for (i, result) in results.iter().enumerate() {
                        println!("{}. {}", i + 1, result.id);
                        println!("   Score: {:.2}", result.score);
                        println!("   Content: {}", result.content.chars().take(100).collect::<String>());
                        println!();
                    }
                }
            }
            Err(e) => {
                println!("{} Hybrid search failed: {}", "✗".red(), e);
                println!("{} Note: Hybrid search requires QMD to be available", "💡".yellow());
                println!("{} Start QMD: docker-compose up -d qmd", "💡".yellow());
            }
        }

        Ok(())
    }

    /// 컨텍스트 수집 명령어
    async fn run_collect(&self, layer: Option<String>, parallel: bool, reset: bool) -> Result<(), String> {
        use gido::muse::context::{ContextCollectorService, ContextLayer};

        println!("{}", "\n═══════════════════════════════════════════════════════════════".cyan());
        println!("{}", "  MUSE Context Collector".cyan().bold());
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
        println!();

        let service = ContextCollectorService::new()?;

        // Reset if requested
        if reset {
            println!("{} Clearing existing context...", "[INFO]".yellow());
            service.clear()?;
            println!();
        }

        let summary = if let Some(layer_name) = layer {
            // Collect specific layer
            let layer_enum = ContextLayer::parse(&layer_name)
                .ok_or_else(|| format!("Unknown layer: {}", layer_name))?;

            println!("{} Collecting layer: {}", "[INFO]".cyan(), layer_enum.korean_name());
            println!();

            let mut items_per_layer = std::collections::HashMap::new();
            let count = service.collect_layer(layer_enum).await?;
            items_per_layer.insert(layer_enum.as_str().to_string(), count);

            gido::muse::context::ContextCollectionSummary::new(items_per_layer)
        } else if parallel {
            // Collect all layers in parallel
            service.collect_layers_parallel(ContextLayer::all()).await?
        } else {
            // Collect all layers sequentially
            service.collect_all().await?
        };

        println!();
        println!("{}", "Collection Summary:".bold());
        println!("  Total Items: {}", summary.total_items);
        println!("  Layers Collected: {}", summary.layers_collected.len());
        for layer in &summary.layers_collected {
            let count = summary.items_per_layer.get(layer).unwrap_or(&0);
            println!("    - {}: {} items", layer, count);
        }
        println!();
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
        println!("{} Saved to {}", "💾".yellow(), ".gido/muse/context.jsonl".cyan());
        println!("{} Run 'gido muse status' to view collection status", "💡".yellow());
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());

        Ok(())
    }
}
