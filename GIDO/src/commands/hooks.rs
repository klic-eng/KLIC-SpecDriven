//! Hooks CLI Commands
//!
//! Claude Code 호환 훅 관리 CLI 명령어
//! 라이프사이클 이벤트 트리거 포함 (hook.rs에서 통합)

use crate::gido_paths;
use clap::Subcommand;
use colored::Colorize;
use gido::hooks::{types::HookEvent, Hook, HookRunner, Matcher};
use gido::muse::errordb::{
    ErrorClassifier, ErrorDbSearch, ErrorDbStore, ErrorEntry, ErrorResolver,
};
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io::{self, Read as IoRead};
use std::path::{Path, PathBuf};

use crate::utils::{
    classify_task_by_lines, get_language_tier, get_pdca_level, LanguageTier, TaskSize,
};

/// config.json 전체 구조 — 모든 필드를 모델링하여 round-trip 안전성 보장
#[derive(Deserialize, Serialize, Debug, Default)]
struct HooksConfig {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    schema: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    #[serde(default)]
    hooks: HooksConfigInner,
}

#[derive(Deserialize, Serialize, Debug, Default)]
struct HooksConfigInner {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    git: Option<serde_json::Value>,
    #[serde(default)]
    events: Vec<Hook>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    muse: Option<serde_json::Value>,
}

// ── Trigger 전용 타입 (hook.rs에서 통합) ──────────────────────────────

/// Trigger Hook 입력 JSON 구조 (Claude Code stdin)
#[derive(Deserialize, Debug, Default)]
struct TriggerInput {
    pub tool_name: Option<String>,
    pub tool_input: Option<TriggerToolInput>,
    pub tool_output: Option<String>,
    pub session_id: Option<String>,
}

#[derive(Deserialize, Debug, Default)]
struct TriggerToolInput {
    pub file_path: Option<String>,
    pub path: Option<String>,
    pub content: Option<String>,
    pub new_string: Option<String>,
    pub command: Option<String>,
    pub old_string: Option<String>,
}

/// Trigger Hook 출력 JSON 구조
#[derive(Serialize, Debug)]
struct TriggerOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(rename = "systemMessage", skip_serializing_if = "Option::is_none")]
    pub system_message: Option<String>,
    #[serde(rename = "hookSpecificOutput", skip_serializing_if = "Option::is_none")]
    pub hook_specific_output: Option<TriggerSpecificOutput>,
}

#[derive(Serialize, Debug)]
struct TriggerSpecificOutput {
    #[serde(rename = "hookEventName", skip_serializing_if = "Option::is_none")]
    pub hook_event_name: Option<String>,
    #[serde(rename = "additionalContext", skip_serializing_if = "Option::is_none")]
    pub additional_context: Option<String>,
}

impl TriggerOutput {
    fn empty() -> Self {
        TriggerOutput {
            decision: None,
            reason: None,
            system_message: None,
            hook_specific_output: None,
        }
    }

    fn allow(context: Option<String>) -> Self {
        TriggerOutput {
            decision: Some("allow".to_string()),
            reason: None,
            system_message: None,
            hook_specific_output: context.map(|ctx| TriggerSpecificOutput {
                hook_event_name: None,
                additional_context: Some(ctx),
            }),
        }
    }

    fn block(reason: &str) -> Self {
        TriggerOutput {
            decision: Some("block".to_string()),
            reason: Some(reason.to_string()),
            system_message: None,
            hook_specific_output: None,
        }
    }

    fn session_start(system_message: &str, context: &str) -> Self {
        TriggerOutput {
            decision: None,
            reason: None,
            system_message: Some(system_message.to_string()),
            hook_specific_output: Some(TriggerSpecificOutput {
                hook_event_name: Some("SessionStart".to_string()),
                additional_context: Some(context.to_string()),
            }),
        }
    }
}

// ── CLI 정의 ──────────────────────────────────────────────────────────

#[derive(Subcommand, Clone, Debug)]
pub enum HooksAction {
    /// 훅 목록 조회
    List {
        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },

    /// 훅 등록 (JSON 파일 또는 대화형)
    Register {
        /// JSON 파일 경로
        #[arg(short, long)]
        file: Option<String>,

        /// 훅 ID (대화형)
        #[arg(long)]
        id: Option<String>,

        /// 훅 이름 (대화형)
        #[arg(long)]
        name: Option<String>,

        /// 이벤트 패턴 (예: PreToolUse)
        #[arg(long)]
        event: Option<String>,

        /// 스크립트 경로
        #[arg(long)]
        script: Option<String>,
    },

    /// 훅 실행 (테스트)
    Run {
        /// 훅 ID
        id: String,

        /// 이벤트 타입 (예: PreToolUse)
        #[arg(long)]
        event: String,
    },

    /// 훅 삭제
    Remove {
        /// 훅 ID
        id: String,
    },

    /// 이벤트 트리거 (라이프사이클 훅 실행)
    Trigger {
        /// 이벤트 이름 (session-start, post-write, pre-tool, stop)
        event: String,
    },
}

pub fn handle_hooks(action: HooksAction) -> Result<(), String> {
    match action {
        HooksAction::List { verbose } => list_hooks(verbose),
        HooksAction::Register {
            file,
            id,
            name,
            event,
            script,
        } => register_hook(file, id, name, event, script),
        HooksAction::Run { id, event } => {
            // Create runtime for async run_hook
            let rt = tokio::runtime::Runtime::new()
                .map_err(|e| format!("Failed to create Tokio runtime: {}", e))?;
            rt.block_on(async { run_hook(&id, &event).await })
        }
        HooksAction::Remove { id } => remove_hook(&id),
        HooksAction::Trigger { event } => {
            let input = trigger_read_stdin();
            let output = match event.as_str() {
                "session-start" => handle_session_start(),
                "post-write" => handle_post_write(&input),
                "pre-tool" => handle_pre_tool(&input),
                "post-tool" => handle_post_tool(&input),
                "stop" => handle_stop(),
                _ => {
                    return Err(format!(
                    "알 수 없는 이벤트: {}. 사용 가능: session-start, post-write, pre-tool, post-tool, stop",
                    event
                ))
                }
            };

            let json =
                serde_json::to_string(&output).map_err(|e| format!("JSON 직렬화 실패: {}", e))?;
            println!("{}", json);

            if output.decision.as_deref() == Some("block") {
                std::process::exit(2);
            }
            Ok(())
        }
    }
}

// ── 기존 훅 관리 함수 ────────────────────────────────────────────────

fn load_hooks_config_from_path(path: &Path) -> Result<HooksConfig, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("config.json 읽기 실패: {}", e))?;
    serde_json::from_str(&content).map_err(|e| format!("config.json 파싱 실패: {}", e))
}

/// 훅 목록 조회
fn list_hooks(_verbose: bool) -> Result<(), String> {
    let hooks_json = gido_paths::hooks_json();

    if !hooks_json.exists() {
        println!("{} 등록된 훅이 없습니다", "Info:".yellow().bold());
        println!("  {} gido hooks register --help", "Register:".cyan());
        return Ok(());
    }

    let config = load_hooks_config_from_path(&hooks_json)?;
    let hooks = config.hooks.events;

    if hooks.is_empty() {
        println!("{} 등록된 훅이 없습니다", "Info:".yellow().bold());
        return Ok(());
    }

    println!(
        "{} {} 개의 훅이 등록되어 있습니다\n",
        "Hooks:".cyan().bold(),
        hooks.len()
    );

    for hook in hooks {
        println!("  {} {}", "ID:".green().bold(), hook.id);
        println!("    {} {}", "Name:".yellow(), hook.name);
        println!("    {} {:?}", "Event:".yellow(), hook.matcher);
        println!("    {} {}", "Script:".yellow(), hook.script);
        println!();
    }

    Ok(())
}

/// 훅 등록
fn register_hook(
    file: Option<String>,
    id: Option<String>,
    name: Option<String>,
    event: Option<String>,
    script: Option<String>,
) -> Result<(), String> {
    let hook = if let Some(file_path) = file {
        // JSON 파일에서 로드
        let path = PathBuf::from(&file_path);
        let content = fs::read_to_string(&path)
            .map_err(|e| format!("파일 {} 읽기 실패: {}", file_path, e))?;

        serde_json::from_str(&content).map_err(|e| format!("훅 JSON 파싱 실패: {}", e))?
    } else {
        // 대화형 등록
        let id = id.ok_or("--id 또는 --file이 필요합니다")?;
        let name = name.unwrap_or_else(|| id.clone());
        let event = event.ok_or("--event가 필요합니다")?;
        let script = script.ok_or("--script가 필요합니다")?;

        Hook {
            id: id.clone(),
            name,
            matcher: Matcher::event_equals(&event),
            script,
        }
    };

    let hooks_json = gido_paths::hooks_json();

    // 기존 훅 로드
    let mut config: HooksConfig = if hooks_json.exists() {
        let content =
            fs::read_to_string(&hooks_json).map_err(|e| format!("config.json 읽기 실패: {}", e))?;
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        HooksConfig::default()
    };

    // 중복 체크
    if config.hooks.events.iter().any(|h| h.id == hook.id) {
        return Err(format!(
            "훅 {}이(가) 이미 존재합니다. 먼저 'gido hooks remove {}'를 실행하세요.",
            hook.id, hook.id
        ));
    }

    config.hooks.events.push(hook.clone());

    // 저장
    save_hooks_config(&config)?;

    println!("{} 훅을 등록했습니다", "등록 완료".green().bold());
    println!("  {} {}", "ID:".cyan(), hook.id);
    println!("  {} {}", "Name:".cyan(), hook.name);
    println!("  {} {:?}", "Event:".cyan(), hook.matcher);
    println!("  {} {}", "Script:".cyan(), hook.script);

    Ok(())
}

/// 훅 실행
async fn run_hook(id: &str, event: &str) -> Result<(), String> {
    let hooks_json = gido_paths::hooks_json();

    if !hooks_json.exists() {
        return Err("등록된 훅이 없습니다".to_string());
    }

    let config = load_hooks_config_from_path(&hooks_json)?;
    let hooks = config.hooks.events;

    let hook = hooks
        .iter()
        .find(|h| h.id == id)
        .ok_or(format!("Hook {} not found", id))?;

    // 테스트 이벤트 생성
    let hook_event = create_test_event(event)?;

    println!("{} 훅 실행 중...", "실행 중".cyan().bold());
    println!("  {} {}", "Hook:".yellow(), id);
    println!("  {} {}", "Event:".yellow(), event);

    // 훅 러너로 실행
    let runner = HookRunner::new();
    let result = runner.run(hook, &hook_event).await;

    match result {
        Ok(res) if res.success => {
            println!("{} 훅 실행 성공", "성공".green().bold());
            if !res.output.is_empty() {
                println!("  {} {}", "출력:".cyan(), res.output);
            }
        }
        Ok(res) => {
            println!("{} 훅 실행 실패", "실패".red().bold());
            if let Some(error) = &res.error {
                println!("  {} {}", "오류:".red(), error);
            }
        }
        Err(e) => {
            // Matcher 미스매치는 훅이 실행되지 않은 것이므로 정상적인 경우일 수 있음
            if e.contains("does not match") {
                println!(
                    "{} 훅 매처가 이벤트와 일치하지 않습니다",
                    "건너뜀".yellow().bold()
                );
                println!(
                    "  {} 훅은 정상적으로 등록되어 있지만, 이 이벤트에 대해 실행되지 않습니다.",
                    "정보:".yellow()
                );
            } else {
                println!("{} 훅 실행 실패", "실패".red().bold());
                println!("  {} {}", "오류:".red(), e);
            }
        }
    }

    Ok(())
}

/// 테스트용 이벤트 생성
fn create_test_event(event_type: &str) -> Result<HookEvent, String> {
    let now = chrono::Utc::now();

    match event_type {
        "UserPromptSubmit" => Ok(HookEvent::UserPromptSubmit {
            timestamp: now,
            prompt: "Test prompt".to_string(),
        }),
        "PreToolUse" => Ok(HookEvent::PreToolUse {
            timestamp: now,
            tool_name: "TestTool".to_string(),
        }),
        "PostToolUse" => Ok(HookEvent::PostToolUse {
            timestamp: now,
            tool_name: "TestTool".to_string(),
            output: "Test output".to_string(),
        }),
        "Stop" => Ok(HookEvent::Stop { timestamp: now }),
        _ => Err(format!("알 수 없는 이벤트 타입: {}", event_type)),
    }
}

/// 훅 삭제
fn remove_hook(id: &str) -> Result<(), String> {
    let hooks_json = gido_paths::hooks_json();

    if !hooks_json.exists() {
        return Err("등록된 훅이 없습니다".to_string());
    }

    let mut config = load_hooks_config_from_path(&hooks_json)?;

    let original_len = config.hooks.events.len();
    config.hooks.events.retain(|h| h.id != id);

    if config.hooks.events.len() == original_len {
        return Err(format!("훅 {}을(를) 찾을 수 없습니다", id));
    }

    save_hooks_config(&config)?;

    println!("{} 훅을 삭제했습니다", "삭제 완료".green().bold());
    println!("  {} {}", "ID:".cyan(), id);

    Ok(())
}

/// 훅 설정 저장 (round-trip safe)
fn save_hooks_config(config: &HooksConfig) -> Result<(), String> {
    let config_path = gido_paths::hooks_json();

    // 디렉토리 생성
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("훅 디렉토리 생성 실패: {}", e))?;
    }

    let content =
        serde_json::to_string_pretty(config).map_err(|e| format!("훅 직렬화 실패: {}", e))?;

    fs::write(&config_path, content).map_err(|e| format!("config.json 쓰기 실패: {}", e))?;

    Ok(())
}

// ── Trigger 라이프사이클 함수 (hook.rs에서 통합) ─────────────────────

/// stdin에서 JSON 읽기
fn trigger_read_stdin() -> TriggerInput {
    let mut buffer = String::new();
    match io::stdin().read_to_string(&mut buffer) {
        Ok(_) => {
            if buffer.trim().is_empty() {
                return TriggerInput::default();
            }
            serde_json::from_str(&buffer).unwrap_or_default()
        }
        Err(_) => TriggerInput::default(),
    }
}

/// 프로젝트 레벨 감지
fn detect_project_level() -> &'static str {
    let cwd = env::current_dir().unwrap_or_default();

    let enterprise_indicators = [
        "infra/terraform",
        "infra/k8s",
        "kubernetes",
        "docker-compose.yml",
    ];

    for indicator in enterprise_indicators {
        if cwd.join(indicator).exists() {
            return "enterprise";
        }
    }

    let dynamic_indicators = ["src/features", "src/services", "lib/bkend", "supabase"];

    for indicator in dynamic_indicators {
        if cwd.join(indicator).exists() {
            return "dynamic";
        }
    }

    if crate::gido_paths::specs_dir().exists() {
        return "dynamic";
    }

    let env_path = cwd.join(".env");
    if env_path.exists() {
        if let Ok(content) = fs::read_to_string(&env_path) {
            if content.contains("DATABASE_") || content.contains("AUTH_") {
                return "dynamic";
            }
        }
    }

    "starter"
}

/// PDCA 현재 단계 감지
fn detect_pdca_phase() -> u8 {
    let cwd = env::current_dir().unwrap_or_default();
    let status_path = cwd.join("docs/.pdca-status.json");

    if status_path.exists() {
        if let Ok(content) = fs::read_to_string(&status_path) {
            if let Some(cap) = content.find("\"currentPhase\"") {
                let rest = &content[cap..];
                if let Some(colon) = rest.find(':') {
                    let after_colon = rest[colon + 1..].trim_start();
                    if let Some(digit) = after_colon.chars().next() {
                        if let Some(phase) = digit.to_digit(10) {
                            return phase as u8;
                        }
                    }
                }
            }
        }
    }

    1
}

/// 스펙 파일 존재 확인
fn has_specs() -> bool {
    let specs_dir = crate::gido_paths::specs_dir();

    if specs_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&specs_dir) {
            return entries.filter_map(|e| e.ok()).any(|e| e.path().is_dir());
        }
    }
    false
}

/// 스펙 목록 가져오기
fn get_spec_list() -> Vec<String> {
    let specs_dir = crate::gido_paths::specs_dir();
    let mut specs = Vec::new();

    if specs_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&specs_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(name) = path.file_name() {
                        specs.push(name.to_string_lossy().to_string());
                    }
                }
            }
        }
    }
    specs
}

/// session-start 훅 처리
fn handle_session_start() -> TriggerOutput {
    let level = detect_project_level();
    let phase = detect_pdca_phase();
    let has_specs = has_specs();
    let specs = get_spec_list();

    let copula_context = build_copula_context();

    let context = format!(
        r#"# GIDO Spec-Driven Development v0.1.0 - Session Start

## 🚨 MANDATORY: Session Start Action

When user sends their first message, you MUST use the **AskUserQuestion tool** to ask the following question.
Do NOT respond with plain text. You MUST invoke the AskUserQuestion tool.

### AskUserQuestion Parameters:
```json
{{{{
  "questions": [{{{{
    "question": "무엇을 도와드릴까요?",
    "header": "도움 유형",
    "options": [
      {{{{"label": "GIDO 배우기", "description": "GIDO 기능 소개 및 워크플로우 학습"}}}},
      {{{{"label": "이전 작업 계속", "description": "스펙 상태에서 이어서 작업"}}}},
      {{{{"label": "새 프로젝트", "description": "새 프로젝트 초기화"}}}},
      {{{{"label": "새 스펙 생성", "description": "새 기능 스펙 작성"}}}}
    ],
    "multiSelect": false
  }}}}]
}}}}
```

### 선택별 동작:
- **GIDO 배우기** → GIDO 기능 설명 (EARS+RFC2119, TDD 등)
- **이전 작업 계속** → 스펙 상태 확인 후 다음 단계 안내
- **새 프로젝트** → `gido init` 실행 안내
- **새 스펙 생성** → `gido spec new <name>` 실행 안내

## 현재 프로젝트 상태
- 레벨: {level}
- PDCA 단계: {phase}
- 스펙 존재: {has_specs}
- 스펙 목록: {specs_list}

## 📏 Task Size Rules (코드 변경량 기반)
| Size | Lines | PDCA Level | Action |
|------|-------|------------|--------|
| QuickFix | <10 | None | 바로 진행 |
| MinorChange | <50 | Light | 선택적 |
| Feature | <200 | Recommended | 설계 문서 권장 |
| MajorFeature | >=200 | Required | 설계 문서 필수 |

## 🔄 Check-Act Iteration Loop
```
gap-detector (Check) → Match Rate 확인
    ├── >= 90% → 완료 보고서
    ├── 70-89% → 수동/자동 선택
    └── < 70% → 자동 반복 권장
```

💡 Important: Claude는 완벽하지 않습니다. 중요한 결정은 항상 검증하세요.

{copula_section}"#,
        level = level,
        phase = phase,
        has_specs = if has_specs { "Yes" } else { "No" },
        specs_list = if specs.is_empty() {
            "없음".to_string()
        } else {
            specs.join(", ")
        },
        copula_section = copula_context,
    );

    TriggerOutput::session_start("GIDO Spec-Driven Development v0.1.0 activated", &context)
}

/// Build a brief Copula knowledge graph context for session start.
fn build_copula_context() -> String {
    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(_) => return String::new(),
    };

    let result = rt.block_on(async {
        let store = match gido::muse::copula::CopulaStore::new().await {
            Ok(s) => s,
            Err(_) => return String::new(),
        };
        let nodes = store.all_nodes().to_vec();
        let edges = store.all_edges().to_vec();

        if nodes.is_empty() {
            return "## Copula Knowledge Graph\nNo indexed knowledge. Run `gido copula index` to build.\n".to_string();
        }

        let mut by_type = std::collections::HashMap::new();
        for n in &nodes {
            *by_type.entry(format!("{:?}", n.node_type)).or_insert(0usize) += 1;
        }
        let mut types: Vec<_> = by_type.into_iter().collect();
        types.sort_by_key(|(_, count)| std::cmp::Reverse(*count));

        let avg_conf: f64 = nodes.iter().map(|n| n.confidence_score).sum::<f64>() / nodes.len() as f64;
        let edge_ratio = (edges.len() as f64) / (nodes.len() as f64).max(1.0);
        let health = (avg_conf * 0.6 + edge_ratio.min(1.0) * 0.4).min(1.0);

        let mut lines = vec![
            "## Copula Knowledge Graph".to_string(),
            format!("Nodes: {} | Edges: {} | Health: {:.0}%", nodes.len(), edges.len(), health * 100.0),
            String::new(),
        ];

        for (t, c) in &types {
            lines.push(format!("- {}: {}", t, c));
        }

        lines.join("\n")
    });

    result
}

/// post-write 훅 처리
fn handle_post_write(input: &TriggerInput) -> TriggerOutput {
    let file_path = input
        .tool_input
        .as_ref()
        .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
        .unwrap_or_default();

    if file_path.is_empty() {
        return TriggerOutput::empty();
    }

    let content = input
        .tool_input
        .as_ref()
        .and_then(|ti| ti.content.clone().or_else(|| ti.new_string.clone()))
        .unwrap_or_default();

    let tier = get_language_tier(&file_path);
    let task_size = classify_task_by_lines(&content);
    let _pdca_level = get_pdca_level(&task_size);

    if !is_source_file(&file_path) {
        return TriggerOutput::empty();
    }

    let guidance = match task_size {
        TaskSize::QuickFix => return TriggerOutput::empty(),
        TaskSize::MinorChange => "Minor change. PDCA optional.".to_string(),
        TaskSize::Feature => format!("Feature-level change ({} lines). Design doc recommended. Run `gido spec new <name>`.", content.lines().count()),
        TaskSize::MajorFeature => format!("Major feature ({} lines). Design doc strongly recommended. Run `gido spec new <name>` first.", content.lines().count()),
    };

    let tdd = tier.tdd_guideline();
    let tdd_info = format!(
        "TDD: {} | Coverage: {}% | Test First: {}",
        tdd.level.name(),
        tdd.coverage_target,
        if tdd.test_first { "권장" } else { "선택" }
    );

    let tier_info = format!(
        "{} ({}): {}",
        tier.name().to_uppercase(),
        tier.description(),
        tdd.notes
    );

    let context = format!("{}\n{}\n{}", guidance, tier_info, tdd_info);
    TriggerOutput::allow(Some(context))
}

/// pre-tool 훅 처리
fn handle_pre_tool(input: &TriggerInput) -> TriggerOutput {
    let tool_name = input.tool_name.as_deref().unwrap_or("");

    if tool_name == "Write" || tool_name == "Edit" {
        let file_path = input
            .tool_input
            .as_ref()
            .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
            .unwrap_or_default();

        if is_env_file(&file_path) {
            return TriggerOutput::block(
                "환경 파일(.env)은 직접 수정할 수 없습니다. 사용자에게 수동 편집을 안내하세요.",
            );
        }

        let path = Path::new(&file_path);
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.contains("credential") || name.contains("secret") || name.contains("key") {
                return TriggerOutput::block("보안 파일은 직접 수정할 수 없습니다.");
            }
        }
    }

    // Add ErrorDB suggestions for file-related tools
    if let Some(file_path) = input
        .tool_input
        .as_ref()
        .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
    {
        let store = match ErrorDbStore::new() {
            Ok(s) => s,
            Err(_) => return TriggerOutput::allow(None),
        };
        let rt = tokio::runtime::Runtime::new().ok();
        if let Some(rt) = rt {
            if let Ok(suggestions) = rt.block_on(async {
                let recent = store.recent_errors_by_file(&file_path, 1).await?;
                if recent.is_empty() {
                    return Ok::<String, String>(String::new());
                }
                let solutions = store.load_solutions().await?;
                if solutions.is_empty() {
                    return Ok(String::new());
                }
                let search = ErrorDbSearch::new();
                let results = search.search(&recent[0].error_message, &solutions, 2);
                Ok(ErrorDbSearch::format_suggestions(&results))
            }) {
                if !suggestions.is_empty() {
                    return TriggerOutput::allow(Some(suggestions));
                }
            }
        }
    }

    TriggerOutput::empty()
}

/// post-tool hook - error collection + auto-resolution
fn handle_post_tool(input: &TriggerInput) -> TriggerOutput {
    let tool_name = input.tool_name.as_deref().unwrap_or("");
    let tool_output = input.tool_output.as_deref().unwrap_or("");

    // Only process Bash tool output for errors
    if tool_name != "Bash" || tool_output.is_empty() {
        if let Some(file_path) = input
            .tool_input
            .as_ref()
            .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
        {
            auto_resolve_if_success(&file_path);
        }
        return TriggerOutput::empty();
    }

    // Check if output contains error patterns
    let classified = ErrorClassifier::classify(tool_output);
    if classified.error_type == "unknown" {
        if let Some(file_path) = input
            .tool_input
            .as_ref()
            .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
        {
            auto_resolve_if_success(&file_path);
        }
        return TriggerOutput::empty();
    }

    // Error detected - track it
    let file_path = input
        .tool_input
        .as_ref()
        .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()));
    let _context = input.tool_input.as_ref().and_then(|ti| ti.command.clone());

    let entry = ErrorEntry::new(
        tool_name.to_string(),
        classified.error_type,
        tool_output.chars().take(500).collect(),
        file_path,
        None,
    );

    let store = match ErrorDbStore::new() {
        Ok(s) => s,
        Err(_) => return TriggerOutput::empty(),
    };
    let rt = tokio::runtime::Runtime::new().ok();
    if let Some(rt) = rt {
        let _ = rt.block_on(store.track(entry));
    }

    TriggerOutput::empty()
}

/// Auto-resolve errors when tool succeeds on same file
fn auto_resolve_if_success(file_path: &str) {
    let store = match ErrorDbStore::new() {
        Ok(s) => s,
        Err(_) => return,
    };
    let resolver = ErrorResolver::default();

    let rt = tokio::runtime::Runtime::new().ok();
    if let Some(rt) = rt {
        let _ = rt.block_on(async {
            let errors = store.load_errors().await?;
            let to_resolve = resolver.should_auto_resolve(&errors, file_path);
            for id in to_resolve {
                let _ = store
                    .resolve_error(&id, "auto-resolved: successful tool use".to_string())
                    .await;
            }
            Ok::<(), String>(())
        });
    }
}

/// stop 훅 처리
fn handle_stop() -> TriggerOutput {
    // Run ErrorDB analysis (non-blocking)
    let rt = tokio::runtime::Runtime::new().ok();
    if let Some(rt) = rt {
        let _ = rt.block_on(async {
            let _ = crate::commands::muse::errordb::run_analyze(true).await;
            Ok::<(), String>(())
        });
    }

    let specs = get_spec_list();

    let summary = format!(
        r#"## GIDO 세션 종료 요약

### 스펙 현황
- 총 스펙: {} 개
- 스펙 목록: {}

### 다음 단계 제안
1. `gido project status` - 프로젝트 상태 확인
2. `gido check spec` - 스펙 검증
3. `gido analyze gap <spec-name>` - 갭 분석 실행"#,
        specs.len(),
        if specs.is_empty() {
            "없음".to_string()
        } else {
            specs.join(", ")
        }
    );

    TriggerOutput::allow(Some(summary))
}

/// 소스 파일인지 확인
fn is_source_file(file_path: &str) -> bool {
    let exclude_patterns = [
        "node_modules",
        ".git",
        "dist",
        "build",
        ".next",
        "__pycache__",
        ".venv",
        "venv",
        "coverage",
        ".pytest_cache",
        "target",
        ".cargo",
        "vendor",
    ];

    for pattern in exclude_patterns {
        if file_path.contains(pattern) {
            return false;
        }
    }

    let exclude_extensions = [
        ".md", ".json", ".yaml", ".yml", ".lock", ".txt", ".log", ".toml",
    ];
    for ext in exclude_extensions {
        if file_path.ends_with(ext) {
            return false;
        }
    }

    let path = Path::new(file_path);
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        if name.starts_with('.') {
            return false;
        }
    }

    matches!(
        get_language_tier(file_path),
        LanguageTier::Tier1
            | LanguageTier::Tier2
            | LanguageTier::Tier3
            | LanguageTier::Tier4
            | LanguageTier::Experimental
    )
}

/// 환경 파일인지 확인
fn is_env_file(file_path: &str) -> bool {
    let path = Path::new(file_path);
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        return name.contains(".env") || name.starts_with(".env");
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trigger_output_empty() {
        let output = TriggerOutput::empty();
        let json = serde_json::to_string(&output).unwrap();
        assert_eq!(json, "{}");
    }

    #[test]
    fn load_hooks_config_from_path_reports_read_errors() {
        let missing = Path::new("/definitely/missing/hooks/config.json");

        let err = load_hooks_config_from_path(missing).expect_err("missing file should error");

        assert!(err.contains("config.json 읽기 실패"));
    }

    #[test]
    fn test_trigger_output_allow() {
        let output = TriggerOutput::allow(Some("test context".to_string()));
        assert_eq!(output.decision, Some("allow".to_string()));
    }

    #[test]
    fn test_trigger_output_block() {
        let output = TriggerOutput::block("test reason");
        assert_eq!(output.decision, Some("block".to_string()));
        assert_eq!(output.reason, Some("test reason".to_string()));
    }

    #[test]
    fn test_is_env_file() {
        assert!(is_env_file(".env"));
        assert!(is_env_file(".env.local"));
        assert!(is_env_file("path/to/.env.production"));
        assert!(!is_env_file("main.rs"));
    }

    #[test]
    fn test_is_source_file() {
        assert!(is_source_file("src/main.rs"));
        assert!(is_source_file("lib/utils.ts"));
        assert!(!is_source_file("node_modules/pkg/index.js"));
        assert!(!is_source_file(".env"));
        assert!(!is_source_file("README.md"));
    }
}
