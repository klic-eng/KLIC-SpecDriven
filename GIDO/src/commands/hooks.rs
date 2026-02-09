//! Hooks CLI Commands
//!
//! Claude Code 호환 훅 관리 CLI 명령어

use clap::Subcommand;
use colored::Colorize;
use gido::hooks::{Hook, HookRunner, types::HookEvent, Matcher};
use crate::gido_paths;
use std::fs;
use std::path::PathBuf;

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
}

pub fn handle_hooks(action: HooksAction) -> Result<(), String> {
    match action {
        HooksAction::List { verbose } => {
            list_hooks(verbose)
        }
        HooksAction::Register { file, id, name, event, script } => {
            register_hook(file, id, name, event, script)
        }
        HooksAction::Run { id, event } => {
            // Create runtime for async run_hook
            let rt = tokio::runtime::Runtime::new()
                .map_err(|e| format!("Failed to create Tokio runtime: {}", e))?;
            rt.block_on(async {
                run_hook(&id, &event).await
            })
        }
        HooksAction::Remove { id } => {
            remove_hook(&id)
        }
    }
}

/// 훅 목록 조회
fn list_hooks(_verbose: bool) -> Result<(), String> {
    let hooks_json = gido_paths::hooks_json();

    if !hooks_json.exists() {
        println!("{} 등록된 훅이 없습니다", "Info:".yellow().bold());
        println!("  {} gido hooks register --help", "Register:".cyan());
        return Ok(());
    }

    let content = fs::read_to_string(&hooks_json)
        .map_err(|e| format!("Failed to read hooks.json: {}", e))?;

    let hooks: Vec<Hook> = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse hooks.json: {}", e))?;

    if hooks.is_empty() {
        println!("{} 등록된 훅이 없습니다", "Info:".yellow().bold());
        return Ok(());
    }

    println!("{} {} 개의 훅이 등록되어 있습니다\n", "Hooks:".cyan().bold(), hooks.len());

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
            .map_err(|e| format!("Failed to read file {}: {}", file_path, e))?;

        serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse hook JSON: {}", e))?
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
    let mut hooks: Vec<Hook> = if hooks_json.exists() {
        let content = fs::read_to_string(&hooks_json)
            .map_err(|e| format!("Failed to read hooks.json: {}", e))?;
        serde_json::from_str(&content)
            .unwrap_or_default()
    } else {
        vec![]
    };

    // 중복 체크
    if hooks.iter().any(|h| h.id == hook.id) {
        return Err(format!("Hook {} already exists. Use 'gido hooks remove {}' first.", hook.id, hook.id));
    }

    hooks.push(hook.clone());

    // 저장
    save_hooks(&hooks)?;

    println!("{} 훅을 등록했습니다", "Registered".green().bold());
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

    let hooks: Vec<Hook> = serde_json::from_str(&fs::read_to_string(&hooks_json).unwrap())
        .map_err(|e| format!("Failed to parse hooks.json: {}", e))?;

    let hook = hooks.iter()
        .find(|h| h.id == id)
        .ok_or(format!("Hook {} not found", id))?;

    // 테스트 이벤트 생성
    let hook_event = create_test_event(event)?;

    println!("{} 훅 실행 중...", "Running".cyan().bold());
    println!("  {} {}", "Hook:".yellow(), id);
    println!("  {} {}", "Event:".yellow(), event);

    // 훅 러너로 실행
    let runner = HookRunner::new();
    let result = runner.run(hook, &hook_event).await;

    match result {
        Ok(res) if res.success => {
            println!("{} 훅 실행 성공", "Success".green().bold());
            if !res.output.is_empty() {
                println!("  {} {}", "Output:".cyan(), res.output);
            }
        }
        Ok(res) => {
            println!("{} 훅 실행 실패", "Failed".red().bold());
            if let Some(error) = &res.error {
                println!("  {} {}", "Error:".red(), error);
            }
        }
        Err(e) => {
            // Matcher 미스매치는 훅이 실행되지 않은 것이므로 정상적인 경우일 수 있음
            if e.contains("does not match") {
                println!("{} 훅 매처가 이벤트와 일치하지 않습니다", "Skipped".yellow().bold());
                println!("  {} {}", "Info:".yellow(), "훅은 정상적으로 등록되어 있지만, 이 이벤트에 대해 실행되지 않습니다.");
            } else {
                println!("{} 훅 실행 실패", "Failed".red().bold());
                println!("  {} {}", "Error:".red(), e);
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
        "Stop" => Ok(HookEvent::Stop {
            timestamp: now,
        }),
        _ => Err(format!("Unknown event type: {}", event_type)),
    }
}

/// 훅 삭제
fn remove_hook(id: &str) -> Result<(), String> {
    let hooks_json = gido_paths::hooks_json();

    if !hooks_json.exists() {
        return Err("등록된 훅이 없습니다".to_string());
    }

    let mut hooks: Vec<Hook> = serde_json::from_str(&fs::read_to_string(&hooks_json).unwrap())
        .map_err(|e| format!("Failed to parse hooks.json: {}", e))?;

    let original_len = hooks.len();
    hooks.retain(|h| h.id != id);

    if hooks.len() == original_len {
        return Err(format!("Hook {} not found", id));
    }

    save_hooks(&hooks)?;

    println!("{} 훅을 삭제했습니다", "Removed".green().bold());
    println!("  {} {}", "ID:".cyan(), id);

    Ok(())
}

/// 훅 저장
fn save_hooks(hooks: &[Hook]) -> Result<(), String> {
    let hooks_json = gido_paths::hooks_json();

    // 디렉토리 생성
    if let Some(parent) = hooks_json.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create hooks directory: {}", e))?;
    }

    let content = serde_json::to_string_pretty(hooks)
        .map_err(|e| format!("Failed to serialize hooks: {}", e))?;

    fs::write(&hooks_json, content)
        .map_err(|e| format!("Failed to write hooks.json: {}", e))?;

    Ok(())
}
