//! MUSE Command Handler
//!
//! MUSE 시스템 CLI 명령어 처리

use clap::Subcommand;
use colored::Colorize;

/// MUSE 명령어
#[derive(Debug, clap::Subcommand)]
pub enum MuseCommand {
    /// 패턴에서 제안 생성
    Suggest,

    /// 대기 중 제안 목록
    Suggestions,
}

impl MuseCommand {
    /// 명령어 실행
    pub async fn run(self) -> Result<(), String> {
        match self {
            MuseCommand::Suggest => {
                self.run_suggest().await
            }

            MuseCommand::Suggestions => {
                self.run_suggestions().await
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
        println!("{}", "  MUSE Pattern Generators".cyan().bold());
        println!("{}", "═══════════════════════════════════════════════════════════════".cyan());
        println!();

        println!("{} Loading patterns from observations...", "🔍".cyan());

        // 1. patterns.jsonl 로드 (관찰 데이터에서 패턴 분석)
        let observations_path = gido_paths::muse_dir().join("observations.jsonl");

        // 관찰 데이터가 없으면 안내 메시지
        if !observations_path.exists() {
            println!("{} No observations found.", "ℹ".blue());
            println!("{} Run 'gido analyze muse' first to generate observations.", "💡".yellow());
            println!();
            println!("Usage:");
            println!("  1. Record observations during development");
            println!("  2. Run: gido analyze muse");
            println!("  3. Run: gido muse suggest");
            return Ok(());
        }

        let storage = JsonlStorage::new(observations_path);
        let observations: Vec<serde_json::Value> = storage.load_all().await?;

        if observations.is_empty() {
            println!("{} No observations found.", "ℹ".blue());
            return Ok(());
        }

        println!("{} {} observations loaded", "✓".green(), observations.len());

        // 2. 패턴 분석 (AnalysisEngine 사용)
        println!("{} Analyzing patterns...", "🔬".cyan());
        let analysis_engine = gido::muse::analyzers::AnalysisEngine::new();
        let patterns_json = serde_json::to_value(&observations)
            .map_err(|e| format!("Failed to serialize observations: {}", e))?;

        let patterns: Vec<AnalyzerResult> = analysis_engine.analyze_all(&patterns_json);

        if patterns.is_empty() {
            println!("{} No patterns detected from observations.", "ℹ".blue());
            println!("{} Patterns need to occur {} times to be detected.", "💡".yellow(), "2+");
            return Ok(());
        }

        println!("{} {} patterns detected", "✓".green(), patterns.len());

        // 3. 생성기 실행
        println!("{} Generating suggestions...", "🎨".purple());
        let engine = GeneratorEngine::new();
        let suggestions = engine.generate_all(&patterns);

        if suggestions.is_empty() {
            println!("{} No suggestions generated.", "ℹ".blue());
            println!("{} Patterns may not meet thresholds (confidence >= 0.7).", "💡".yellow());
            return Ok(());
        }

        // 4. suggestions.jsonl에 저장
        println!("{} Saving suggestions...", "💾".yellow());
        engine.save_suggestions(&suggestions).await?;

        // 5. 결과 출력
        println!();
        println!("{}", "✅ Generated Suggestions:".green().bold());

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
}
