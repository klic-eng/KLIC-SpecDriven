//! Analyze 명령어 - 분석 (new hierarchical command)
//!
//! gap/impact → analyze migration target

use clap::Subcommand;
use colored::Colorize;

// MUSE analyzer imports
use gido::muse::analyzers::{AnalysisEngine, AnalyzerResult};

/// Analyze 액션
#[derive(Subcommand, Clone)]
pub enum AnalyzeAction {
    /// 갭 분석
    Gap {
        /// 스펙 이름
        spec: String,

        /// 분석 결과 파일 저장 경로
        #[arg(short, long)]
        output: Option<String>,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,

        /// 사다리 없이 평면 리스트 출력 (레거시 호환)
        #[arg(long)]
        flat: bool,

        /// JSON 형식 출력 (CI/CD용)
        #[arg(long)]
        json: bool,
    },
    /// 영향 분석
    Impact {
        /// 스펙 이름
        spec: String,

        /// 시뮬레이션 모드 (실제 파일 수정 없이 분석만)
        #[arg(long)]
        simulate: bool,

        /// Git 비교 대상 (기본: HEAD)
        #[arg(long, default_value = "HEAD")]
        compare: String,

        /// 현재 상태만 분석 (Git 비교 없이)
        #[arg(long)]
        no_diff: bool,

        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 동기화 상태 분석
    Sync {
        /// 스펙 이름
        spec: String,
    },
    /// diff 비교
    Diff {
        /// 스펙 이름
        spec: String,

        /// 비교 대상 (기본: HEAD)
        #[arg(short, long, default_value = "HEAD")]
        base: String,

        /// 컬러 출력 (기본: true)
        #[arg(long, default_value = "true")]
        color: bool,
    },
    /// 매핑 조회
    Mapping {
        /// 하위 명령어
        #[command(subcommand)]
        action: Option<super::mapping::MappingAction>,

        /// Legacy shorthand: spec ID to show
        #[arg(value_name = "SPEC")]
        spec_arg: Option<String>,

        /// Legacy option: show mappings for a spec
        #[arg(long)]
        spec: Option<String>,

        /// Legacy option: show requirements implemented by a code file
        #[arg(long)]
        code: Option<String>,

        /// Legacy option: show implementation for a requirement ID
        #[arg(long)]
        requirement: Option<String>,

        /// Legacy option: output format (text or json)
        #[arg(long, default_value = "text")]
        format: String,

        /// Legacy option: write output to a file
        #[arg(long)]
        output: Option<String>,
    },
    /// 리버스 엔지니어링
    Reverse {
        /// 스캔할 경로
        #[arg(default_value = "src")]
        path: String,
    },
    /// 프로젝트 컨텍스트 생성 (code-mapper)
    Context {
        /// 스캔할 경로 (기본: 현재 디렉토리)
        #[arg(default_value = ".")]
        path: String,

        /// 출력 파일 경로 (기본: PROJECT_CONTEXT.md)
        #[arg(short, long)]
        output: Option<String>,

        /// stdout으로 출력
        #[arg(long)]
        stdout: bool,
    },
    /// MUSE 패턴 분석 (Phase 3)
    Muse {
        /// 관찰 데이터 파일 경로 (JSONL 형식)
        #[arg(short, long)]
        input: Option<String>,

        /// 최소 신뢰도 (0.0 ~ 1.0)
        #[arg(short, long, default_value = "0.5")]
        confidence: f64,

        /// Jaccard 유사도 임계값 (0.0 ~ 1.0)
        #[arg(long, default_value = "0.6")]
        jaccard_threshold: f64,

        /// GSP 최소 지지도
        #[arg(long, default_value = "2")]
        min_support: usize,

        /// JSON 출력
        #[arg(long)]
        json: bool,
    },
    /// 스펙 전체를 대상으로 한 선제적 교차 이슈 발견 (TIDE 기반)
    Discover {
        /// LLM 발견 라운드 수 (0 = 결정적 탐지만)
        #[arg(long, default_value = "1")]
        rounds: usize,

        /// JSON 형식 출력
        #[arg(long)]
        json: bool,

        /// 상세 출력 (프롬프트·라운드 로그 포함)
        #[arg(short, long)]
        verbose: bool,
    },
}

/// Analyze 명령어 핸들러
pub fn handle_analyze(action: AnalyzeAction) -> Result<(), String> {
    match action {
        AnalyzeAction::Gap {
            spec,
            output,
            verbose,
            flat,
            json,
        } => super::gap::handle_gap(super::gap::GapAction::Analyze {
            name: Some(spec),
            output,
            verbose,
            flat,
            json,
        }),
        AnalyzeAction::Impact {
            spec,
            simulate,
            compare,
            no_diff,
            verbose,
        } => super::impact::handle_impact(super::impact::ImpactAction::Spec {
            name: spec,
            simulate,
            compare,
            no_diff,
            verbose,
        }),
        AnalyzeAction::Sync { spec } => {
            println!("  {} 동기화 분석: {}", "🔄".cyan(), spec);
            println!("  {} 이 기능은 추후 구현 예정입니다.", "ℹ".blue());
            Ok(())
        }
        AnalyzeAction::Diff { spec, base, color } => {
            super::diff::handle_diff(super::diff::DiffAction::Show {
                name: spec,
                base,
                color,
            })
        }
        AnalyzeAction::Mapping {
            action,
            spec_arg,
            spec,
            code,
            requirement,
            format,
            output,
        } => {
            if let Some(action) = action {
                super::mapping::handle_mapping(action)
            } else {
                super::mapping::handle_mapping_query(
                    spec.or(spec_arg),
                    code,
                    requirement,
                    &format,
                    output,
                )
            }
        }
        AnalyzeAction::Context {
            path,
            output,
            stdout,
        } => handle_context(path, output, stdout),
        AnalyzeAction::Reverse { path } => {
            super::reverse::handle_reverse(super::reverse::ReverseAction::Scan {
                path,
                name: None,
                output: None,
                min_confidence: 0.5,
                english: false,
                verbose: false,
                extract_only: false,
                merge: false,
                show_domains: false,
                detailed_confidence: false,
            })
        }
        AnalyzeAction::Muse {
            input,
            confidence,
            jaccard_threshold,
            min_support,
            json,
        } => handle_muse_analyze(input, confidence, jaccard_threshold, min_support, json),
        AnalyzeAction::Discover {
            rounds,
            json,
            verbose,
        } => handle_discover(rounds, json, verbose),
    }
}

fn handle_discover(rounds: usize, json: bool, verbose: bool) -> Result<(), String> {
    use gido::discover::detect::detect_deterministic;
    use gido::discover::filter::apply_veritas_filter;
    use gido::discover::index::SpecIndex;
    use gido::discover::loop_runner::run_discovery_loop;
    use gido::discover::report::DiscoverReport;
    use gido::discover::template::load_templates;
    use gido::gido_paths;
    use gido::llm::LlmClient;

    if !json {
        println!(
            "{}",
            "\n═══════════════════════════════════════════════════════════════".cyan()
        );
        println!(
            "{}",
            "  gido analyze discover — TIDE 기반 스펙 교차 발견"
                .cyan()
                .bold()
        );
        println!(
            "{}",
            "═══════════════════════════════════════════════════════════════".cyan()
        );
        println!();
    }

    // 1. 전체 스펙 인덱스 빌드
    let specs_dir = gido_paths::specs_dir();
    if verbose && !json {
        println!("  {} 스펙 인덱싱: {:?}", "→".cyan(), specs_dir);
    }
    let index = SpecIndex::build(&specs_dir)?;
    if !json {
        println!("  {} {} 스펙 로드 완료", "✓".green(), index.entries.len());
    }

    // 2. Thought Template 로드
    let template_dir = gido_paths::gido_dir().join("plugins/gido/templates/tide");
    let templates = if template_dir.exists() {
        let t = load_templates(&template_dir)?;
        if !json {
            println!("  {} {} 템플릿 로드 완료", "✓".green(), t.len());
        }
        t
    } else {
        if !json {
            println!(
                "  {} 템플릿 디렉토리 없음 ({:?}), 결정적 탐지만 수행",
                "⚠".yellow(),
                template_dir
            );
        }
        Vec::new()
    };

    // 3. 결정적 선행 탐지 (LLM 없음)
    let deterministic = detect_deterministic(&index);
    if !json {
        println!(
            "  {} 결정적 탐지: {}개 이슈",
            "✓".green(),
            deterministic.len()
        );
    }

    // 4. LLM 반복 발견 + veritas 필터
    let mut report = DiscoverReport::from_deterministic(deterministic.clone());
    if rounds > 0 {
        match LlmClient::from_env() {
            Ok(client) => {
                if verbose && !json {
                    println!("  {} LLM 반복 발견 (최대 {} 라운드)", "→".cyan(), rounds);
                }
                let loop_result =
                    run_discovery_loop(&client, &index, &templates, &report.issues, rounds)?;
                if verbose && !json {
                    for summary in &loop_result.round_summaries {
                        println!(
                            "    round {}: prior {}개 주입, 새 발견 {}개",
                            summary.round, summary.prior_count, summary.found_count
                        );
                    }
                }
                let filtered = apply_veritas_filter(loop_result.issues);
                let confirmed = filtered
                    .iter()
                    .filter(|i| matches!(i.verdict, gido::discover::report::Verdict::Confirmed))
                    .count();
                let discarded = filtered.len() - confirmed;
                if !json {
                    println!(
                        "  {} LLM 발견: {}개 confirmed, {}개 discarded ({} 라운드)",
                        "✓".green(),
                        confirmed,
                        discarded,
                        loop_result.rounds_run
                    );
                }
                report.issues.extend(filtered);
                report.round_count = loop_result.rounds_run;
            }
            Err(e) => {
                if !json {
                    println!(
                        "  {} LLM 사용 불가 ({}) — 결정적 탐지 결과만 출력",
                        "⚠".yellow(),
                        e
                    );
                }
            }
        }
    }

    // 5. 출력
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&report.to_json_values()).unwrap_or_default()
        );
    } else {
        println!("\n{}", report.render_text());
    }

    Ok(())
}

/// 프로젝트 컨텍스트 생성 핸들러
fn handle_context(path: String, output: Option<String>, to_stdout: bool) -> Result<(), String> {
    use crate::analyzers::ProjectContextGenerator;
    use std::path::Path;

    println!(
        "{}",
        "\n═══════════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "  Project Context Generator".cyan().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    let root = Path::new(&path);
    if !root.exists() {
        return Err(format!("경로가 존재하지 않습니다: {}", path));
    }

    println!("{} 스캔 중: {}", "→".cyan(), root.display());

    let generator = ProjectContextGenerator::new(root);
    let ctx = generator.generate();

    // Stats
    let lang_summary: Vec<String> = ctx
        .stats
        .languages
        .iter()
        .map(|(lang, count)| format!("{}×{}", lang, count))
        .collect();
    println!(
        "{} {} files analyzed ({})",
        "✓".green(),
        ctx.stats.total_files,
        lang_summary.join(", ")
    );
    println!(
        "{} {} classes · {} functions · {} traits · {} enums",
        "✓".green(),
        ctx.stats.total_classes,
        ctx.stats.total_functions,
        ctx.stats.total_traits,
        ctx.stats.total_enums
    );

    // Generate markdown from the already-scanned context (no double-scan)
    let markdown = {
        let mut md = String::new();
        md.push_str("# Project Context\n\n");
        md.push_str(&format!(
            "> **Auto-generated by GIDO analyze context.**  \n\
             > `{}` · {} files · {} classes · {} functions · ~{} source lines\n\n\
             ---\n",
            ctx.project_name,
            ctx.stats.total_files,
            ctx.stats.total_classes,
            ctx.stats.total_functions,
            format_number(ctx.stats.total_lines),
        ));
        let lang_line: Vec<String> = ctx
            .stats
            .languages
            .iter()
            .map(|(l, c)| format!("{}×{}", l, c))
            .collect();
        if !lang_line.is_empty() {
            md.push_str(&format!("> Languages: {}\n\n", lang_line.join(", ")));
        }
        md.push_str("## File Structure\n\n");
        md.push_str(&ctx.file_tree);
        md.push_str("\n\n## Class Diagram\n\n");
        md.push_str(&ctx.class_diagram);
        md.push_str("\n\n## Module Dependencies\n\n");
        md.push_str(&ctx.dependency_graph);
        md.push_str("\n\n## Symbol Index\n\n");
        md.push_str(&ctx.symbol_index);
        md.push('\n');
        md
    };

    if to_stdout {
        println!();
        print!("{}", markdown);
    } else {
        let output_path = output.unwrap_or_else(|| "PROJECT_CONTEXT.md".to_string());
        std::fs::write(&output_path, markdown).map_err(|e| format!("파일 쓰기 실패: {}", e))?;
        println!("{} Generated: {}", "✓".green(), output_path);
    }

    println!(
        "{}",
        "\n═══════════════════════════════════════════════════════════════".cyan()
    );
    Ok(())
}

fn format_number(n: usize) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}

/// MUSE 패턴 분석 핸들러
fn handle_muse_analyze(
    input: Option<String>,
    min_confidence: f64,
    jaccard_threshold: f64,
    min_support: usize,
    json_output: bool,
) -> Result<(), String> {
    if !json_output {
        println!(
            "{}",
            "\n═══════════════════════════════════════════════════════════════".cyan()
        );
        println!("{}", "  MUSE Pattern Analysis (Phase 3)".cyan().bold());
        println!(
            "{}",
            "═══════════════════════════════════════════════════════════════".cyan()
        );
        println!();
    }

    // 입력 데이터 로드 - gido_paths 사용 (런타임 observations)
    let input_path = input.unwrap_or_else(|| {
        crate::gido_paths::muse_observations_jsonl()
            .to_string_lossy()
            .to_string()
    });
    let observations = load_observations(&input_path)?;

    if !json_output {
        println!(
            "{} {} observations loaded from {}",
            "✓".green(),
            observations.len(),
            input_path
        );
        println!();
    }

    // 분석 엔진 생성
    let engine = AnalysisEngine::new()
        .with_min_confidence(min_confidence)
        .with_jaccard_threshold(jaccard_threshold)
        .with_gsp_support(min_support);

    // 분석 실행
    let observations_value = observations_to_value(&observations)?;
    let results = engine.analyze_all(&observations_value);

    if results.is_empty() {
        if json_output {
            println!("[]");
        } else {
            println!("{} No patterns detected", "ℹ".blue());
        }
        return Ok(());
    }

    // 결과 출력
    if json_output {
        println!("{}", json_pretty_string(&results)?);
    } else {
        print_results_human_readable(&results);
    }

    println!();
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    Ok(())
}

/// 관찰 데이터 로드
fn load_observations(path: &str) -> Result<Vec<serde_json::Value>, String> {
    use std::fs::File;
    use std::io::{BufRead, BufReader};

    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(format!("{} 열기 실패: {}", path, err)),
    };
    let reader = BufReader::new(file);
    let mut observations = Vec::new();

    for line in reader.lines() {
        let line = line.map_err(|e| format!("줄 읽기 실패: {}", e))?;
        if line.trim().is_empty() {
            continue;
        }
        let value: serde_json::Value =
            serde_json::from_str(&line).map_err(|e| format!("JSON 파싱 실패: {}", e))?;
        observations.push(value);
    }

    Ok(observations)
}

fn observations_to_value(observations: &[serde_json::Value]) -> Result<serde_json::Value, String> {
    serde_json::to_value(observations).map_err(|e| format!("관찰 데이터 직렬화 실패: {}", e))
}

fn json_pretty_string<T: serde::Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| format!("JSON 직렬화 실패: {}", e))
}

/// 사람이 읽기 쉬운 형식으로 결과 출력
fn print_results_human_readable(results: &[AnalyzerResult]) {
    use colored::Colorize;

    let mut pattern_count = 0;
    let mut sequence_count = 0;
    let mut error_count = 0;

    for result in results {
        match result {
            AnalyzerResult::PatternDetected {
                pattern_id,
                confidence,
                description,
            } => {
                pattern_count += 1;
                println!("{} {}", "🔍".cyan(), "패턴 감지".bold());
                println!("  ID:        {}", pattern_id);
                println!("  신뢰도:     {:.2}", confidence);
                println!("  설명:       {}", description);
                println!();
            }
            AnalyzerResult::SequencePattern {
                sequence_id,
                steps,
                frequency,
            } => {
                sequence_count += 1;
                println!("{} {}", "🔗".blue(), "시퀀스 패턴".bold());
                println!("  ID:        {}", sequence_id);
                println!("  빈도:      {}회", frequency);
                println!("  단계:      {}", steps.join(" → "));
                println!();
            }
            AnalyzerResult::ErrorPattern {
                error_id,
                error_type,
                pattern,
                solution,
            } => {
                error_count += 1;
                println!("{} {}", "⚠️".yellow(), "오류 패턴".bold());
                println!("  ID:        {}", error_id);
                println!("  타입:      {}", error_type);
                println!("  패턴:      {}", pattern);
                if let Some(sol) = solution {
                    println!("  해결책:    {}", sol);
                }
                println!();
            }
        }
    }

    println!("{}", "요약:".bold());
    println!("  패턴:      {} {}", pattern_count, "감지됨".cyan());
    println!("  시퀀스:    {} {}", sequence_count, "발견됨".blue());
    println!("  오류:      {} {}", error_count, "패턴".yellow());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observations_to_value_serializes_observation_list() {
        let observations = vec![serde_json::json!({"event": "test"})];

        let value = observations_to_value(&observations).expect("observations should serialize");

        assert!(value.is_array());
    }

    #[test]
    fn load_observations_returns_empty_for_missing_file() {
        let missing = std::env::temp_dir().join(format!(
            "gido-missing-observations-{}.jsonl",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));

        let observations =
            load_observations(&missing.to_string_lossy()).expect("missing file should be empty");

        assert!(observations.is_empty());
    }
}
