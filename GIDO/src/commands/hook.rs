//! Hook 명령어 모듈
//! Claude Code hooks를 Rust로 구현

use clap::Subcommand;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::env;

use crate::utils::{TaskSize, LanguageTier, classify_task_by_lines, get_pdca_level, get_language_tier};

/// Hook 액션 서브커맨드
#[derive(Subcommand, Clone)]
pub enum HookAction {
    /// 세션 시작 시 프로젝트 분석
    SessionStart,
    /// 파일 작성 후 갭 분석 제안
    PostWrite,
    /// 도구 실행 전 검증
    PreTool,
    /// 작업 완료 시 요약
    Stop,
}

/// Hook 입력 JSON 구조
#[derive(Deserialize, Debug, Default)]
pub struct HookInput {
    pub tool_name: Option<String>,
    pub tool_input: Option<ToolInput>,
    pub session_id: Option<String>,
}

#[derive(Deserialize, Debug, Default)]
pub struct ToolInput {
    pub file_path: Option<String>,
    pub path: Option<String>,
    pub content: Option<String>,
    pub new_string: Option<String>,
    pub command: Option<String>,
    pub old_string: Option<String>,
}

/// Hook 출력 JSON 구조
#[derive(Serialize, Debug)]
pub struct HookOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(rename = "systemMessage", skip_serializing_if = "Option::is_none")]
    pub system_message: Option<String>,
    #[serde(rename = "hookSpecificOutput", skip_serializing_if = "Option::is_none")]
    pub hook_specific_output: Option<HookSpecificOutput>,
}

#[derive(Serialize, Debug)]
pub struct HookSpecificOutput {
    #[serde(rename = "hookEventName", skip_serializing_if = "Option::is_none")]
    pub hook_event_name: Option<String>,
    #[serde(rename = "additionalContext", skip_serializing_if = "Option::is_none")]
    pub additional_context: Option<String>,
}

impl HookOutput {
    /// 빈 출력 (통과)
    pub fn empty() -> Self {
        HookOutput {
            decision: None,
            reason: None,
            system_message: None,
            hook_specific_output: None,
        }
    }

    /// 허용 결정
    pub fn allow(context: Option<String>) -> Self {
        HookOutput {
            decision: Some("allow".to_string()),
            reason: None,
            system_message: None,
            hook_specific_output: context.map(|ctx| HookSpecificOutput {
                hook_event_name: None,
                additional_context: Some(ctx),
            }),
        }
    }

    /// 차단 결정
    pub fn block(reason: &str) -> Self {
        HookOutput {
            decision: Some("block".to_string()),
            reason: Some(reason.to_string()),
            system_message: None,
            hook_specific_output: None,
        }
    }

    /// 세션 시작 응답
    pub fn session_start(system_message: &str, context: &str) -> Self {
        HookOutput {
            decision: None,
            reason: None,
            system_message: Some(system_message.to_string()),
            hook_specific_output: Some(HookSpecificOutput {
                hook_event_name: Some("SessionStart".to_string()),
                additional_context: Some(context.to_string()),
            }),
        }
    }
}

/// stdin에서 JSON 읽기
fn read_stdin_json() -> HookInput {
    let mut buffer = String::new();
    match io::stdin().read_to_string(&mut buffer) {
        Ok(_) => {
            if buffer.trim().is_empty() {
                return HookInput::default();
            }
            serde_json::from_str(&buffer).unwrap_or_default()
        }
        Err(_) => HookInput::default(),
    }
}

/// 프로젝트 레벨 감지
fn detect_project_level() -> &'static str {
    let cwd = env::current_dir().unwrap_or_default();

    // Enterprise 레벨 지표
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

    // Dynamic 레벨 지표
    let dynamic_indicators = [
        "src/features",
        "src/services",
        "lib/bkend",
        "supabase",
        ".gido/specs",
    ];

    for indicator in dynamic_indicators {
        if cwd.join(indicator).exists() {
            return "dynamic";
        }
    }

    // .env 파일 확인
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
            // "currentPhase": 2 형태 파싱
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

    1 // 기본값
}

/// 스펙 파일 존재 확인
fn has_specs() -> bool {
    let cwd = env::current_dir().unwrap_or_default();
    let specs_dir = cwd.join(".gido/specs");

    if specs_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&specs_dir) {
            return entries.filter_map(|e| e.ok()).any(|e| e.path().is_dir());
        }
    }
    false
}

/// 스펙 목록 가져오기
fn get_spec_list() -> Vec<String> {
    let cwd = env::current_dir().unwrap_or_default();
    let specs_dir = cwd.join(".gido/specs");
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
fn handle_session_start() -> HookOutput {
    let level = detect_project_level();
    let phase = detect_pdca_phase();
    let has_specs = has_specs();
    let specs = get_spec_list();

    let context = format!(r#"# GIDO Spec-Driven Development v0.1.0 - Session Start

## 🚨 MANDATORY: Session Start Action

When user sends their first message, you MUST use the **AskUserQuestion tool** to ask the following question.
Do NOT respond with plain text. You MUST invoke the AskUserQuestion tool.

### AskUserQuestion Parameters:
```json
{{
  "questions": [{{
    "question": "무엇을 도와드릴까요?",
    "header": "도움 유형",
    "options": [
      {{"label": "GIDO 배우기", "description": "GIDO 기능 소개 및 워크플로우 학습"}},
      {{"label": "이전 작업 계속", "description": "스펙 상태에서 이어서 작업"}},
      {{"label": "새 프로젝트", "description": "새 프로젝트 초기화"}},
      {{"label": "새 스펙 생성", "description": "새 기능 스펙 작성"}}
    ],
    "multiSelect": false
  }}]
}}
```

### 선택별 동작:
- **GIDO 배우기** → GIDO 기능 설명 (EARS+RFC2119, TDD, 21 질문 등)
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

💡 Important: Claude는 완벽하지 않습니다. 중요한 결정은 항상 검증하세요."#,
        level = level,
        phase = phase,
        has_specs = if has_specs { "Yes" } else { "No" },
        specs_list = if specs.is_empty() { "없음".to_string() } else { specs.join(", ") }
    );

    HookOutput::session_start("GIDO Spec-Driven Development v0.1.0 activated", &context)
}

/// post-write 훅 처리
fn handle_post_write(input: &HookInput) -> HookOutput {
    // 파일 경로 추출
    let file_path = input.tool_input.as_ref()
        .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
        .unwrap_or_default();

    if file_path.is_empty() {
        return HookOutput::empty();
    }

    // 콘텐츠 추출
    let content = input.tool_input.as_ref()
        .and_then(|ti| ti.content.clone().or_else(|| ti.new_string.clone()))
        .unwrap_or_default();

    // 언어 티어 확인
    let tier = get_language_tier(&file_path);

    // 작업 크기 분류
    let task_size = classify_task_by_lines(&content);
    let _pdca_level = get_pdca_level(&task_size);

    // 소스 파일이 아니면 건너뛰기
    if !is_source_file(&file_path) {
        return HookOutput::empty();
    }

    // PDCA 가이드 메시지 생성
    let guidance = match task_size {
        TaskSize::QuickFix => return HookOutput::empty(),
        TaskSize::MinorChange => "Minor change. PDCA optional.".to_string(),
        TaskSize::Feature => format!("Feature-level change ({} lines). Design doc recommended. Run `gido spec new <name>`.", content.lines().count()),
        TaskSize::MajorFeature => format!("Major feature ({} lines). Design doc strongly recommended. Run `gido spec new <name>` first.", content.lines().count()),
    };

    // TDD 가이드라인 (Tier별 차등 적용)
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
    HookOutput::allow(Some(context))
}

/// pre-tool 훅 처리
fn handle_pre_tool(input: &HookInput) -> HookOutput {
    let tool_name = input.tool_name.as_deref().unwrap_or("");

    // 환경 파일 보호
    if tool_name == "Write" || tool_name == "Edit" {
        let file_path = input.tool_input.as_ref()
            .and_then(|ti| ti.file_path.clone().or_else(|| ti.path.clone()))
            .unwrap_or_default();

        if is_env_file(&file_path) {
            return HookOutput::block("환경 파일(.env)은 직접 수정할 수 없습니다. 사용자에게 수동 편집을 안내하세요.");
        }

        // credentials 파일 보호
        let path = Path::new(&file_path);
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.contains("credential") || name.contains("secret") || name.contains("key") {
                return HookOutput::block("보안 파일은 직접 수정할 수 없습니다.");
            }
        }
    }

    HookOutput::empty()
}

/// stop 훅 처리
fn handle_stop() -> HookOutput {
    let specs = get_spec_list();

    let summary = format!(r#"## GIDO 세션 종료 요약

### 스펙 현황
- 총 스펙: {} 개
- 스펙 목록: {}

### 다음 단계 제안
1. `gido status` - 프로젝트 상태 확인
2. `gido spec validate` - 스펙 검증
3. `gido gap <spec-name>` - 갭 분석 실행"#,
        specs.len(),
        if specs.is_empty() { "없음".to_string() } else { specs.join(", ") }
    );

    HookOutput::allow(Some(summary))
}

/// 소스 파일인지 확인
fn is_source_file(file_path: &str) -> bool {
    // 제외 패턴
    let exclude_patterns = [
        "node_modules", ".git", "dist", "build", ".next",
        "__pycache__", ".venv", "venv", "coverage",
        ".pytest_cache", "target", ".cargo", "vendor"
    ];

    for pattern in exclude_patterns {
        if file_path.contains(pattern) {
            return false;
        }
    }

    // 문서 및 설정 파일 제외
    let exclude_extensions = [".md", ".json", ".yaml", ".yml", ".lock", ".txt", ".log", ".toml"];
    for ext in exclude_extensions {
        if file_path.ends_with(ext) {
            return false;
        }
    }

    // 숨김 파일 제외
    let path = Path::new(file_path);
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        if name.starts_with('.') {
            return false;
        }
    }

    // 코드 파일인지 확인
    matches!(get_language_tier(file_path), LanguageTier::Tier1 | LanguageTier::Tier2 | LanguageTier::Tier3 | LanguageTier::Tier4 | LanguageTier::Experimental)
}

/// 환경 파일인지 확인
fn is_env_file(file_path: &str) -> bool {
    let path = Path::new(file_path);
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        return name.contains(".env") || name.starts_with(".env");
    }
    false
}

/// Hook 액션 처리
pub fn handle_hook(action: HookAction) -> Result<(), Box<dyn std::error::Error>> {
    let input = read_stdin_json();

    let output = match action {
        HookAction::SessionStart => handle_session_start(),
        HookAction::PostWrite => handle_post_write(&input),
        HookAction::PreTool => handle_pre_tool(&input),
        HookAction::Stop => handle_stop(),
    };

    // JSON 출력
    let json = serde_json::to_string(&output)?;
    println!("{}", json);

    // block 결정이면 exit code 2
    if output.decision.as_deref() == Some("block") {
        std::process::exit(2);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hook_output_empty() {
        let output = HookOutput::empty();
        let json = serde_json::to_string(&output).unwrap();
        assert_eq!(json, "{}");
    }

    #[test]
    fn test_hook_output_allow() {
        let output = HookOutput::allow(Some("test context".to_string()));
        assert_eq!(output.decision, Some("allow".to_string()));
    }

    #[test]
    fn test_hook_output_block() {
        let output = HookOutput::block("test reason");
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
