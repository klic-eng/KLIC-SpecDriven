//! 스킬 라우터 모듈
//! 동적 스킬 레지스트리 기반 - 스킬 추가/삭제/활성화 지원

use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// 스킬 라우터 인자
#[derive(Args, Clone)]
pub struct SkillArgs {
    #[command(subcommand)]
    pub action: SkillAction,
}

/// 스킬 라우터 서브커맨드
#[derive(Subcommand, Clone)]
pub enum SkillAction {
    /// 스킬 추가
    Add {
        /// 스킬 이름 (예: gsd, moai, my-workflow)
        name: String,
        /// 스킬 경로 (예: .gido/sub-modules/workflow/get-shit-done)
        #[arg(short, long)]
        path: String,
        /// 스킬 설명
        #[arg(short, long)]
        description: Option<String>,
        /// 추가 후 바로 활성화
        #[arg(long)]
        enable: bool,
    },
    /// 스킬 삭제
    Remove {
        /// 스킬 이름
        name: String,
        /// 확인 없이 삭제
        #[arg(short, long)]
        force: bool,
    },
    /// 스킬 활성화
    Enable {
        /// 스킬 이름
        name: String,
    },
    /// 스킬 비활성화
    Disable {
        /// 스킬 이름
        name: String,
    },
    /// 스킬 명령 실행
    Run {
        /// 스킬명:명령 (예: gsd:progress)
        command: String,
        /// 추가 인자
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },
    /// 등록된 스킬 목록
    List {
        /// 활성화된 스킬만 표시
        #[arg(long)]
        enabled: bool,
        /// JSON 형식 출력
        #[arg(long)]
        json: bool,
    },
    /// 스킬 정보 표시
    Info {
        /// 스킬 이름
        name: String,
    },
    /// 라우터 상태 진단
    Doctor,
    /// 레지스트리 초기화 (기본 스킬 등록)
    Init {
        /// 기존 레지스트리 덮어쓰기
        #[arg(long)]
        force: bool,
    },
    /// 서브모듈 자동 탐색 및 등록
    Scan {
        /// 발견된 스킬 자동 등록
        #[arg(long)]
        register: bool,
        /// 등록 후 활성화
        #[arg(long)]
        enable: bool,
    },
    /// 스킬 설치 (.claude에 복사)
    Install {
        /// 스킬 이름
        name: String,
        /// 전역 설치 (~/.claude)
        #[arg(short, long)]
        global: bool,
        /// 로컬 설치 (./.claude, 기본값)
        #[arg(short, long)]
        local: bool,
    },
    /// 스킬 제거 (.claude에서 삭제)
    Uninstall {
        /// 스킬 이름
        name: String,
        /// 확인 없이 삭제
        #[arg(short, long)]
        force: bool,
    },
}

/// 개별 스킬 정의
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillEntry {
    /// 스킬 경로 (상대 경로)
    pub path: String,
    /// 활성화 여부
    #[serde(default)]
    pub enabled: bool,
    /// 설치 여부 (.claude에 복사됨)
    #[serde(default)]
    pub installed: bool,
    /// 설치 위치 (global: ~/.claude, local: ./.claude)
    #[serde(default)]
    pub install_location: Option<String>,
    /// 스킬 설명
    #[serde(default)]
    pub description: String,
    /// 스킬 타입 (workflow, tool, agent)
    #[serde(default = "default_skill_type")]
    pub skill_type: String,
    /// 명령어 목록 (자동 스캔 또는 수동 정의)
    #[serde(default)]
    pub commands: Vec<String>,
    /// 설치 스크립트 경로 (bin/install.js 등)
    #[serde(default)]
    pub install_script: Option<String>,
}

fn default_skill_type() -> String {
    "workflow".to_string()
}

impl Default for SkillEntry {
    fn default() -> Self {
        Self {
            path: String::new(),
            enabled: false,
            installed: false,
            install_location: None,
            description: String::new(),
            skill_type: default_skill_type(),
            commands: Vec::new(),
            install_script: None,
        }
    }
}

/// 스킬 레지스트리 (skills.toml)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SkillRegistry {
    /// 코어 활성화 여부 (항상 true)
    #[serde(default = "default_true")]
    pub core_enabled: bool,
    /// 등록된 스킬들
    #[serde(default)]
    pub skills: HashMap<String, SkillEntry>,
}

fn default_true() -> bool {
    true
}

impl SkillRegistry {
    /// 레지스트리 파일 경로
    fn registry_path() -> PathBuf {
        // .gido/skills.toml 우선, 없으면 .gido-dev/skills.toml
        let paths = vec![
            PathBuf::from(".gido/skills.toml"),
            PathBuf::from(".gido-dev/skills.toml"),
        ];

        for path in &paths {
            if path.exists() {
                return path.clone();
            }
        }

        // 기본 경로
        if Path::new(".gido").exists() {
            PathBuf::from(".gido/skills.toml")
        } else {
            PathBuf::from(".gido-dev/skills.toml")
        }
    }

    /// 레지스트리 로드
    pub fn load() -> Self {
        let path = Self::registry_path();
        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(registry) = toml::from_str(&content) {
                    return registry;
                }
            }
        }
        // 파일이 없으면 빈 레지스트리
        SkillRegistry::default()
    }

    /// 레지스트리 저장
    pub fn save(&self) -> Result<(), String> {
        let path = Self::registry_path();

        // 부모 디렉토리 생성
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("디렉토리 생성 실패: {}", e))?;
            }
        }

        let content = toml::to_string_pretty(self)
            .map_err(|e| format!("TOML 직렬화 실패: {}", e))?;

        let mut file = fs::File::create(&path)
            .map_err(|e| format!("파일 생성 실패: {}", e))?;
        file.write_all(content.as_bytes())
            .map_err(|e| format!("파일 쓰기 실패: {}", e))?;

        Ok(())
    }

    /// 스킬 추가 (Create)
    pub fn add(&mut self, name: &str, entry: SkillEntry) -> Result<(), String> {
        if name == "core" {
            return Err("'core'는 예약된 이름입니다.".to_string());
        }
        if self.skills.contains_key(name) {
            return Err(format!("이미 존재하는 스킬: {}", name));
        }
        self.skills.insert(name.to_string(), entry);
        self.save()
    }

    /// 스킬 조회 (Read)
    pub fn get(&self, name: &str) -> Option<&SkillEntry> {
        self.skills.get(name)
    }

    /// 스킬 업데이트 (Update)
    pub fn update(&mut self, name: &str, entry: SkillEntry) -> Result<(), String> {
        if !self.skills.contains_key(name) {
            return Err(format!("존재하지 않는 스킬: {}", name));
        }
        self.skills.insert(name.to_string(), entry);
        self.save()
    }

    /// 스킬 삭제 (Delete)
    pub fn remove(&mut self, name: &str) -> Result<SkillEntry, String> {
        if name == "core" {
            return Err("'core'는 삭제할 수 없습니다.".to_string());
        }
        self.skills
            .remove(name)
            .ok_or_else(|| format!("존재하지 않는 스킬: {}", name))
            .and_then(|entry| {
                self.save()?;
                Ok(entry)
            })
    }

    /// 스킬 활성화
    pub fn enable(&mut self, name: &str) -> Result<(), String> {
        let entry = self.skills
            .get_mut(name)
            .ok_or_else(|| format!("존재하지 않는 스킬: {}", name))?;
        entry.enabled = true;
        self.save()
    }

    /// 스킬 비활성화
    pub fn disable(&mut self, name: &str) -> Result<(), String> {
        let entry = self.skills
            .get_mut(name)
            .ok_or_else(|| format!("존재하지 않는 스킬: {}", name))?;
        entry.enabled = false;
        self.save()
    }

    /// 활성화된 스킬 목록
    pub fn enabled_skills(&self) -> Vec<(&String, &SkillEntry)> {
        self.skills
            .iter()
            .filter(|(_, e)| e.enabled)
            .collect()
    }

    /// 기본 스킬로 초기화
    pub fn init_default(&mut self) {
        self.core_enabled = true;

        // 서브모듈 디렉토리 스캔하여 기본 스킬 등록
        let submodule_paths = [
            (".gido/sub-modules/workflow/get-shit-done", "gsd", "Get-Shit-Done 워크플로우"),
            (".gido/sub-modules/workflow/moai-adk", "moai", "MoAI 멀티에이전트"),
            (".gido/sub-modules/workflow/superpowers", "sp", "Superpowers 스킬"),
            (".gido/sub-modules/workflow/everything-claude-code", "ecc", "Everything Claude Code"),
        ];

        for (path, name, desc) in submodule_paths {
            if Path::new(path).exists() {
                // 설치 스크립트 탐색
                let install_script = find_install_script(path);

                self.skills.insert(name.to_string(), SkillEntry {
                    path: path.to_string(),
                    enabled: false,
                    installed: false,
                    install_location: None,
                    description: desc.to_string(),
                    skill_type: "workflow".to_string(),
                    commands: scan_skill_commands(path),
                    install_script,
                });
            }
        }
    }
}

/// 설치 스크립트 탐색
fn find_install_script(path: &str) -> Option<String> {
    let candidates = [
        "bin/install.js",
        "bin/install.sh",
        "scripts/install.js",
        "install.js",
    ];

    for candidate in candidates {
        let script_path = PathBuf::from(path).join(candidate);
        if script_path.exists() {
            return Some(candidate.to_string());
        }
    }

    // package.json이 있으면 npm으로 설치 가능
    let package_json = PathBuf::from(path).join("package.json");
    if package_json.exists() {
        return Some("npm".to_string());
    }

    None
}

/// 스킬 디렉토리에서 명령어 스캔
fn scan_skill_commands(path: &str) -> Vec<String> {
    let mut commands = Vec::new();

    // SKILL.md 파일에서 명령어 추출 시도
    let skill_md = PathBuf::from(path).join("SKILL.md");
    if skill_md.exists() {
        if let Ok(content) = fs::read_to_string(&skill_md) {
            // 간단한 패턴 매칭으로 명령어 추출
            for line in content.lines() {
                if line.starts_with("| `/") || line.starts_with("| `gido") {
                    if let Some(cmd) = extract_command_from_line(line) {
                        commands.push(cmd);
                    }
                }
            }
        }
    }

    // commands/ 디렉토리 스캔
    let commands_dir = PathBuf::from(path).join("commands");
    if commands_dir.exists() {
        if let Ok(entries) = fs::read_dir(&commands_dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.ends_with(".md") {
                        commands.push(name.trim_end_matches(".md").to_string());
                    }
                }
            }
        }
    }

    commands
}

/// 라인에서 명령어 추출
fn extract_command_from_line(line: &str) -> Option<String> {
    // | `/gsd:progress` | 설명 | 형식에서 명령어 추출
    let parts: Vec<&str> = line.split('|').collect();
    if parts.len() >= 2 {
        let cmd = parts[1].trim().trim_matches('`').trim_matches('/');
        if !cmd.is_empty() {
            return Some(cmd.to_string());
        }
    }
    None
}

/// 코어 명령어 정의 (내장)
const CORE_COMMANDS: &[(&str, &str)] = &[
    ("spec", "EARS+RFC2119 스펙 생성/검증"),
    ("plan", "21-Question 플래닝"),
    ("amen", "스펙 기반 코드 생성 (TDD)"),
    ("gap", "설계-구현 갭 분석"),
    ("reverse", "레거시 코드 역공학"),
    ("impact", "스펙/코드 변경 영향 분석"),
    ("watch", "파일 변경 감시"),
    ("ci", "CI/CD 통합"),
    ("lsp", "LSP 서버"),
];

/// 스킬 핸들러
pub fn handle_skill(args: SkillArgs) -> Result<(), String> {
    match args.action {
        SkillAction::Add { name, path, description, enable } => {
            handle_add(&name, &path, description, enable)
        }
        SkillAction::Remove { name, force } => handle_remove(&name, force),
        SkillAction::Enable { name } => handle_enable(&name),
        SkillAction::Disable { name } => handle_disable(&name),
        SkillAction::Run { command, args } => handle_run(&command, args),
        SkillAction::List { enabled, json } => handle_list(enabled, json),
        SkillAction::Info { name } => handle_info(&name),
        SkillAction::Doctor => handle_doctor(),
        SkillAction::Init { force } => handle_init(force),
        SkillAction::Scan { register, enable } => handle_scan(register, enable),
        SkillAction::Install { name, global, local } => handle_install(&name, global, local),
        SkillAction::Uninstall { name, force } => handle_uninstall(&name, force),
    }
}

/// 스킬 추가
fn handle_add(name: &str, path: &str, description: Option<String>, enable: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ➕ 스킬 추가");
    println!("═══════════════════════════════════════════════");
    println!();

    // 경로 검증
    if !Path::new(path).exists() {
        println!("  ⚠️  경고: 지정된 경로가 존재하지 않습니다.");
        println!("     경로: {}", path);
        println!();
    }

    let mut registry = SkillRegistry::load();

    let entry = SkillEntry {
        path: path.to_string(),
        enabled: enable,
        installed: false,
        install_location: None,
        description: description.unwrap_or_else(|| format!("{} 스킬", name)),
        skill_type: "workflow".to_string(),
        commands: scan_skill_commands(path),
        install_script: find_install_script(path),
    };

    registry.add(name, entry)?;

    println!("  ✅ 스킬 추가 완료: {}", name);
    println!("     경로: {}", path);
    println!("     상태: {}", if enable { "활성화" } else { "비활성화" });
    println!();
    println!("  💡 활성화: gido skill enable {}", name);
    println!("  💡 실행: gido skill run {}:<command>", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 삭제
fn handle_remove(name: &str, force: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ➖ 스킬 삭제");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();

    // 존재 확인
    if registry.get(name).is_none() {
        println!("  ❌ 존재하지 않는 스킬: {}", name);
        println!();
        println!("  💡 등록된 스킬 확인: gido skill list");
        println!();
        println!("═══════════════════════════════════════════════");
        return Err(format!("스킬을 찾을 수 없습니다: {}", name));
    }

    if !force {
        println!("  ⚠️  정말 삭제하시겠습니까? (--force 옵션 필요)");
        println!("     스킬: {}", name);
        println!();
        println!("  💡 강제 삭제: gido skill remove {} --force", name);
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    let removed = registry.remove(name)?;

    println!("  ✅ 스킬 삭제 완료: {}", name);
    println!("     경로: {}", removed.path);
    println!();
    println!("  ℹ️  파일 시스템의 실제 파일은 삭제되지 않았습니다.");
    println!("     수동 삭제: rm -rf {}", removed.path);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 활성화
fn handle_enable(name: &str) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ✅ 스킬 활성화");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();
    registry.enable(name)?;

    println!("  ✅ 스킬 활성화: {}", name);
    println!();
    println!("  💡 실행: gido skill run {}:<command>", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 비활성화
fn handle_disable(name: &str) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ⬜ 스킬 비활성화");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();
    registry.disable(name)?;

    println!("  ⬜ 스킬 비활성화: {}", name);
    println!();
    println!("  💡 재활성화: gido skill enable {}", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 실행 (안내)
fn handle_run(command: &str, args: Vec<String>) -> Result<(), String> {
    // skill:command 형식 파싱
    let parts: Vec<&str> = command.splitn(2, ':').collect();
    let skill_name = parts[0];
    let cmd = if parts.len() > 1 { parts[1] } else { "" };

    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🚀 GIDO Skill Router");
    println!("═══════════════════════════════════════════════");
    println!();

    // 코어 명령어 처리
    if skill_name == "core" {
        return route_to_core(cmd, &args);
    }

    let registry = SkillRegistry::load();

    // 스킬 존재 확인
    let skill = match registry.get(skill_name) {
        Some(s) => s,
        None => {
            println!("  ❌ 등록되지 않은 스킬: {}", skill_name);
            println!();
            println!("  💡 스킬 추가: gido skill add {} --path <경로>", skill_name);
            println!("  💡 등록된 스킬: gido skill list");
            println!();
            println!("═══════════════════════════════════════════════");
            return Err(format!("스킬을 찾을 수 없습니다: {}", skill_name));
        }
    };

    // 활성화 확인
    if !skill.enabled {
        println!("  ⚠️  비활성화된 스킬: {}", skill_name);
        println!("     GIDO 기본 TDD 워크플로우로 처리됩니다.");
        println!();
        println!("  💡 활성화: gido skill enable {}", skill_name);
        println!();
        return route_to_core(cmd, &args);
    }

    // 스킬 정보 표시
    println!("  📍 스킬: {} ({})", skill_name, skill.description);
    println!("  📍 경로: {}", skill.path);
    println!();

    // SKILL.md 파일 확인
    let skill_md_path = PathBuf::from(&skill.path).join("SKILL.md");
    let has_skill_md = skill_md_path.exists();

    if cmd.is_empty() {
        // 명령어가 없으면 사용 가능한 명령어 목록 표시
        println!("  📋 사용 가능한 명령어:");
        if skill.commands.is_empty() {
            println!("     (명령어 정보 없음)");
        } else {
            for c in &skill.commands {
                println!("     └─ /{}", c);
            }
        }
        println!();
        println!("  💡 명령어 실행: gido skill run {}:<command>", skill_name);
    } else {
        // 명령어가 있으면 Claude Code 실행 안내
        let args_str = if args.is_empty() {
            String::new()
        } else {
            format!(" {}", args.join(" "))
        };

        println!("  ┌─────────────────────────────────────────────┐");
        println!("  │  💡 Claude Code에서 실행하세요:             │");
        println!("  │                                             │");
        println!("  │    /{}:{}{}",
            skill_name, cmd, args_str);
        println!("  │                                             │");
        println!("  │  또는 자연어로:                             │");
        println!("  │                                             │");
        println!("  │    \"{}:{} 실행해줘\"",
            skill_name, cmd);
        println!("  │                                             │");
        println!("  └─────────────────────────────────────────────┘");
        println!();

        // SKILL.md 안내
        if has_skill_md {
            println!("  📄 스킬 문서: {}", skill_md_path.display());
        }
    }

    println!();
    println!("  ℹ️  스킬은 Claude Code 마크다운 파일 (SKILL.md)로 정의됩니다.");
    println!("     CLI에서는 실행할 수 없으며, Claude Code가 해석하여 실행합니다.");
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 코어 명령어 라우팅
fn route_to_core(cmd: &str, args: &[String]) -> Result<(), String> {
    if cmd.is_empty() {
        println!("  📋 Core 명령어:");
        println!();
        for (name, desc) in CORE_COMMANDS {
            println!("     {:10} - {}", name, desc);
        }
    } else {
        let found = CORE_COMMANDS.iter().find(|(name, _)| *name == cmd);
        match found {
            Some((name, desc)) => {
                println!("  ➜ gido {} 실행", name);
                println!("     {}", desc);
                if !args.is_empty() {
                    println!("     인자: {:?}", args);
                }
                println!();
                println!("  💡 직접 실행: gido {} {}", name, args.join(" "));
            }
            None => {
                println!("  ❌ 알 수 없는 core 명령: {}", cmd);
                println!();
                println!("  💡 사용 가능한 명령: gido skill run core");
            }
        }
    }

    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 목록
fn handle_list(enabled_only: bool, json: bool) -> Result<(), String> {
    let registry = SkillRegistry::load();

    if json {
        let output = serde_json::to_string_pretty(&registry)
            .map_err(|e| format!("JSON 변환 실패: {}", e))?;
        println!("{}", output);
        return Ok(());
    }

    println!();
    println!("═══════════════════════════════════════════════");
    println!("       📋 GIDO Skill Registry");
    println!("═══════════════════════════════════════════════");
    println!();

    // 코어 표시
    if !enabled_only {
        println!("  ✅ core (내장)");
        println!("     └─ GIDO 코어 (spec, plan, amen, gap, reverse, ...)");
        println!();
    }

    // 등록된 스킬
    let mut count = 0;
    for (name, entry) in &registry.skills {
        if enabled_only && !entry.enabled {
            continue;
        }

        let status = if entry.enabled { "✅" } else { "⬜" };
        println!("  {} {}", status, name);
        println!("     └─ {}", entry.description);
        println!("     └─ 경로: {}", entry.path);
        println!();
        count += 1;
    }

    if count == 0 && !enabled_only {
        println!("  (등록된 스킬 없음)");
        println!();
        println!("  💡 기본 스킬 초기화: gido skill init");
        println!("  💡 스킬 추가: gido skill add <name> --path <path>");
        println!();
    }

    println!("═══════════════════════════════════════════════");
    println!("  총 {} 스킬 (활성화: {})",
        registry.skills.len(),
        registry.enabled_skills().len()
    );
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 정보
fn handle_info(name: &str) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       ℹ️  스킬 정보");
    println!("═══════════════════════════════════════════════");
    println!();

    if name == "core" {
        println!("  📍 이름: core (내장)");
        println!("  📍 상태: ✅ 항상 활성화");
        println!("  📍 설명: GIDO 코어 명령어");
        println!();
        println!("  📋 명령어:");
        for (cmd, desc) in CORE_COMMANDS {
            println!("     {:10} - {}", cmd, desc);
        }
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    let registry = SkillRegistry::load();

    match registry.get(name) {
        Some(entry) => {
            let status = if entry.enabled { "✅ 활성화" } else { "⬜ 비활성화" };
            println!("  📍 이름: {}", name);
            println!("  📍 상태: {}", status);
            println!("  📍 설명: {}", entry.description);
            println!("  📍 경로: {}", entry.path);
            println!("  📍 타입: {}", entry.skill_type);

            // 경로 존재 확인
            let path_exists = Path::new(&entry.path).exists();
            println!("  📍 경로 존재: {}", if path_exists { "✅" } else { "❌" });

            if !entry.commands.is_empty() {
                println!();
                println!("  📋 명령어:");
                for cmd in &entry.commands {
                    println!("     └─ {}", cmd);
                }
            }
        }
        None => {
            println!("  ❌ 등록되지 않은 스킬: {}", name);
            println!();
            println!("  💡 스킬 추가: gido skill add {} --path <경로>", name);
        }
    }

    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 진단
fn handle_doctor() -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🩺 GIDO Skill Router 진단");
    println!("═══════════════════════════════════════════════");
    println!();

    let registry = SkillRegistry::load();
    let registry_path = SkillRegistry::registry_path();

    // 레지스트리 파일 확인
    println!("  📁 레지스트리:");
    let exists = registry_path.exists();
    let status = if exists { "✅" } else { "❌" };
    println!("     {} {}", status, registry_path.display());
    println!();

    // 스킬 상태
    println!("  📦 등록된 스킬: {} 개", registry.skills.len());
    println!("  ✅ 활성화된 스킬: {} 개", registry.enabled_skills().len());
    println!();

    // 각 스킬 상태 상세 검사
    let mut issues: Vec<String> = Vec::new();

    if !registry.skills.is_empty() {
        println!("  📋 스킬 상태 상세:");
        println!();

        for (name, entry) in &registry.skills {
            let enabled_icon = if entry.enabled { "✅" } else { "⬜" };
            println!("  {} {} ({})", enabled_icon, name, entry.skill_type);

            // 경로 존재 확인
            let path = Path::new(&entry.path);
            let path_exists = path.exists();
            let path_icon = if path_exists { "✅" } else { "❌" };
            println!("     {} 경로: {}", path_icon, entry.path);

            if !path_exists {
                issues.push(format!("{}: 경로가 존재하지 않음", name));
            }

            // SKILL.md 확인
            if path_exists {
                let skill_md = path.join("SKILL.md");
                let skill_md_exists = skill_md.exists();
                let skill_md_icon = if skill_md_exists { "✅" } else { "⚠️" };
                println!("     {} SKILL.md: {}",
                    skill_md_icon,
                    if skill_md_exists { "존재" } else { "없음" }
                );

                if !skill_md_exists {
                    issues.push(format!("{}: SKILL.md 파일 없음", name));
                }

                // commands/ 디렉토리 확인
                let commands_dir = path.join("commands");
                if commands_dir.exists() {
                    let cmd_count = fs::read_dir(&commands_dir)
                        .map(|entries| entries.filter_map(|e| e.ok()).count())
                        .unwrap_or(0);
                    println!("     📂 commands/: {} 개", cmd_count);
                }
            }

            // 명령어 수
            if !entry.commands.is_empty() {
                println!("     📋 등록된 명령어: {} 개", entry.commands.len());
            }

            println!();
        }
    }

    // 미등록 서브모듈 탐지
    println!("  🔍 미등록 서브모듈 탐색:");
    let submodule_dirs = [
        ".gido/sub-modules/workflow",
        ".gido-dev/sub-modules/workflow",
    ];

    let mut unregistered = Vec::new();
    for dir in submodule_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let path = entry.path().to_string_lossy().to_string();

                    // 이미 등록된 스킬인지 확인
                    let is_registered = registry.skills.values().any(|e| e.path == path);
                    if !is_registered {
                        unregistered.push((name, path));
                    }
                }
            }
        }
    }

    if unregistered.is_empty() {
        println!("     (미등록 서브모듈 없음)");
    } else {
        for (name, path) in &unregistered {
            println!("     ⚠️ {} → {}", name, path);
        }
        println!();
        println!("  💡 미등록 스킬 추가:");
        for (name, path) in &unregistered {
            // 이름 간소화 (get-shit-done → gsd 등)
            let short_name = match name.as_str() {
                "get-shit-done" => "gsd",
                "everything-claude-code" => "ecc",
                "moai-adk" => "moai",
                "superpowers" => "sp",
                _ => name.as_str(),
            };
            println!("     gido skill add {} --path {}", short_name, path);
        }
    }
    println!();

    // 문제점 요약
    if !issues.is_empty() {
        println!("  ⚠️ 발견된 문제:");
        for issue in &issues {
            println!("     └─ {}", issue);
        }
        println!();
    }

    // 권장 조치
    if !exists {
        println!("  💡 레지스트리 초기화: gido skill init");
    }
    if !unregistered.is_empty() {
        println!("  💡 모든 서브모듈 자동 등록: gido skill init --force");
    }

    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 레지스트리 초기화
fn handle_init(force: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🔧 스킬 레지스트리 초기화");
    println!("═══════════════════════════════════════════════");
    println!();

    let registry_path = SkillRegistry::registry_path();

    if registry_path.exists() && !force {
        println!("  ⚠️  레지스트리가 이미 존재합니다.");
        println!("     경로: {}", registry_path.display());
        println!();
        println!("  💡 덮어쓰기: gido skill init --force");
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    let mut registry = SkillRegistry::default();
    registry.init_default();
    registry.save()?;

    println!("  ✅ 레지스트리 초기화 완료");
    println!("     경로: {}", registry_path.display());
    println!();
    println!("  📋 등록된 스킬:");
    for (name, entry) in &registry.skills {
        println!("     └─ {} ({})", name, entry.description);
    }
    println!();
    println!("  💡 스킬 활성화: gido skill enable <name>");
    println!("  💡 스킬 추가: gido skill add <name> --path <path>");
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 서브모듈 자동 탐색
fn handle_scan(register: bool, enable: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🔍 서브모듈 자동 탐색");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();

    // 탐색 대상 디렉토리
    let scan_dirs = [
        ".gido/sub-modules/workflow",
        ".gido/sub-modules/tools",
        ".gido/sub-modules/integrations",
        ".gido-dev/sub-modules/workflow",
        ".gido-dev/sub-modules/tools",
    ];

    let mut discovered: Vec<(String, String, String, bool)> = Vec::new(); // (name, path, desc, has_skill_md)

    for dir in scan_dirs {
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                if !entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                    continue;
                }

                let dir_name = entry.file_name().to_string_lossy().to_string();
                let path = entry.path().to_string_lossy().to_string();

                // 이미 등록된 스킬인지 확인
                let is_registered = registry.skills.values().any(|e| e.path == path);
                if is_registered {
                    continue;
                }

                // 간소화된 이름 생성
                let short_name = match dir_name.as_str() {
                    "get-shit-done" => "gsd".to_string(),
                    "everything-claude-code" => "ecc".to_string(),
                    "moai-adk" => "moai".to_string(),
                    "superpowers" => "sp".to_string(),
                    "agent-browser" => "browser".to_string(),
                    _ => dir_name.replace('-', "_"),
                };

                // SKILL.md 존재 확인
                let skill_md_path = entry.path().join("SKILL.md");
                let has_skill_md = skill_md_path.exists();

                // 설명 추출 (SKILL.md 또는 README.md에서)
                let description = extract_skill_description(&entry.path());

                discovered.push((short_name, path, description, has_skill_md));
            }
        }
    }

    if discovered.is_empty() {
        println!("  ✅ 모든 서브모듈이 이미 등록되어 있습니다.");
        println!();
        println!("  💡 현재 등록된 스킬: gido skill list");
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    println!("  📦 발견된 미등록 서브모듈: {} 개", discovered.len());
    println!();

    for (name, path, desc, has_skill_md) in &discovered {
        let skill_md_icon = if *has_skill_md { "📄" } else { "⚠️" };
        println!("  {} {} ", skill_md_icon, name);
        println!("     └─ 경로: {}", path);
        println!("     └─ 설명: {}", desc);
        if !*has_skill_md {
            println!("     └─ SKILL.md: 없음 (Claude Code에서 실행 불가)");
        }
        println!();
    }

    if register {
        println!("  📝 등록 중...");
        println!();

        let mut registered_count = 0;
        for (name, path, desc, _) in &discovered {
            // 이미 같은 이름이 있는지 확인
            if registry.skills.contains_key(name) {
                println!("     ⚠️ {} 건너뜀 (이름 중복)", name);
                continue;
            }

            let entry = SkillEntry {
                path: path.clone(),
                enabled: enable,
                installed: false,
                install_location: None,
                description: desc.clone(),
                skill_type: "workflow".to_string(),
                commands: scan_skill_commands(path),
                install_script: find_install_script(path),
            };

            registry.skills.insert(name.clone(), entry);
            registered_count += 1;

            let status = if enable { "활성화" } else { "비활성화" };
            println!("     ✅ {} 등록됨 ({})", name, status);
        }

        if registered_count > 0 {
            registry.save()?;
            println!();
            println!("  ✅ {} 개 스킬 등록 완료", registered_count);
        }
    } else {
        println!("  💡 발견된 스킬 등록하기:");
        println!("     gido skill scan --register");
        println!();
        println!("  💡 등록 후 활성화:");
        println!("     gido skill scan --register --enable");
    }

    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 설치 (순수 Rust 구현 - Node.js/npm 의존성 없음)
fn handle_install(name: &str, global: bool, local: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       📦 스킬 설치 (GIDO Native)");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();

    // 스킬 존재 확인
    let entry = match registry.get(name) {
        Some(e) => e.clone(),
        None => {
            println!("  ❌ 등록되지 않은 스킬: {}", name);
            println!();
            println!("  💡 먼저 스킬을 등록하세요:");
            println!("     gido skill add {} --path <경로>", name);
            println!();
            println!("═══════════════════════════════════════════════");
            return Err(format!("스킬을 찾을 수 없습니다: {}", name));
        }
    };

    // 이미 설치됨
    if entry.installed {
        println!("  ⚠️  이미 설치된 스킬: {}", name);
        if let Some(loc) = &entry.install_location {
            println!("     설치 위치: {}", loc);
        }
        println!();
        println!("  💡 재설치: gido skill uninstall {} && gido skill install {}", name, name);
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    // 설치 위치 결정
    let is_global = global || (!global && !local);
    let location = if is_global { "global" } else { "local" };
    let target_dir = if is_global {
        dirs::home_dir()
            .map(|h| h.join(".claude"))
            .unwrap_or_else(|| PathBuf::from(".claude"))
    } else {
        PathBuf::from(".claude")
    };

    // 경로 치환용 prefix
    let path_prefix = if is_global { "~/.claude/" } else { "./.claude/" };

    println!("  📍 스킬: {} ({})", name, entry.description);
    println!("  📍 소스: {}", entry.path);
    println!("  📍 대상: {}", target_dir.display());
    println!();

    let src = Path::new(&entry.path);

    // 1. commands/ 복사
    let commands_src = src.join("commands");
    if commands_src.exists() {
        let commands_dest = target_dir.join("commands").join(name);
        copy_dir_with_path_replacement(&commands_src, &commands_dest, path_prefix)?;
        println!("  ✅ commands/{} 설치됨", name);
    }

    // 2. 스킬 루트 디렉토리 복사 (get-shit-done/, superpowers/ 등)
    // 일부 스킬은 루트에 추가 디렉토리를 가짐
    let skill_root_names = [name, &entry.path.split('/').last().unwrap_or(name).to_string()];
    for root_name in skill_root_names {
        let skill_root_src = src.join(root_name);
        if skill_root_src.exists() && skill_root_src.is_dir() {
            let skill_root_dest = target_dir.join(root_name);
            copy_dir_with_path_replacement(&skill_root_src, &skill_root_dest, path_prefix)?;
            println!("  ✅ {} 설치됨", root_name);
            break;
        }
    }

    // 3. agents/ 복사 (스킬별 prefix로 기존 파일 보존)
    let agents_src = src.join("agents");
    if agents_src.exists() {
        let agents_dest = target_dir.join("agents");
        fs::create_dir_all(&agents_dest).ok();

        // 기존 스킬 에이전트 제거 (name- prefix)
        if let Ok(entries) = fs::read_dir(&agents_dest) {
            for entry in entries.flatten() {
                let file_name = entry.file_name().to_string_lossy().to_string();
                if file_name.starts_with(&format!("{}-", name)) && file_name.ends_with(".md") {
                    fs::remove_file(entry.path()).ok();
                }
            }
        }

        // 새 에이전트 복사
        if let Ok(entries) = fs::read_dir(&agents_src) {
            for entry in entries.flatten() {
                if entry.file_name().to_string_lossy().ends_with(".md") {
                    let src_file = entry.path();
                    let dest_file = agents_dest.join(entry.file_name());
                    copy_file_with_path_replacement(&src_file, &dest_file, path_prefix)?;
                }
            }
        }
        println!("  ✅ agents/ 설치됨");
    }

    // 4. hooks/ 복사 (번들된 JS 또는 sh 파일)
    let hooks_src = src.join("hooks");
    let hooks_dist_src = src.join("hooks").join("dist"); // 번들된 훅
    let hooks_to_copy = if hooks_dist_src.exists() { &hooks_dist_src } else { &hooks_src };

    if hooks_to_copy.exists() {
        let hooks_dest = target_dir.join("hooks");
        fs::create_dir_all(&hooks_dest).ok();

        if let Ok(entries) = fs::read_dir(hooks_to_copy) {
            for entry in entries.flatten() {
                let file_name = entry.file_name().to_string_lossy().to_string();
                // 스킬 관련 훅만 복사
                if file_name.starts_with(name) || file_name.starts_with(&format!("{}-", name)) {
                    let src_file = entry.path();
                    if src_file.is_file() {
                        let dest_file = hooks_dest.join(&file_name);
                        fs::copy(&src_file, &dest_file)
                            .map_err(|e| format!("훅 복사 실패: {}", e))?;
                    }
                }
            }
        }
        println!("  ✅ hooks/ 설치됨");
    }

    // 5. settings.json 업데이트 (훅 등록)
    let settings_path = target_dir.join("settings.json");
    update_settings_json(&settings_path, name, &target_dir)?;
    println!("  ✅ settings.json 업데이트됨");

    // 레지스트리 업데이트
    if let Some(skill) = registry.skills.get_mut(name) {
        skill.installed = true;
        skill.install_location = Some(location.to_string());
        skill.enabled = true;
    }
    registry.save()?;

    println!();
    println!("  ✅ 스킬 설치 완료: {}", name);
    println!("     위치: {} ({})", target_dir.display(), location);
    println!();
    println!("  💡 Claude Code에서 사용:");
    println!("     /{}:help", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 디렉토리 복사 (경로 치환 포함)
fn copy_dir_with_path_replacement(src: &Path, dest: &Path, path_prefix: &str) -> Result<(), String> {
    // 기존 디렉토리 제거 후 재생성
    if dest.exists() {
        fs::remove_dir_all(dest).ok();
    }
    fs::create_dir_all(dest).map_err(|e| format!("디렉토리 생성 실패: {}", e))?;

    let entries = fs::read_dir(src).map_err(|e| format!("디렉토리 읽기 실패: {}", e))?;

    for entry in entries.flatten() {
        let src_path = entry.path();
        let dest_path = dest.join(entry.file_name());

        if src_path.is_dir() {
            copy_dir_with_path_replacement(&src_path, &dest_path, path_prefix)?;
        } else {
            copy_file_with_path_replacement(&src_path, &dest_path, path_prefix)?;
        }
    }

    Ok(())
}

/// 파일 복사 (마크다운 파일은 경로 치환)
fn copy_file_with_path_replacement(src: &Path, dest: &Path, path_prefix: &str) -> Result<(), String> {
    if src.extension().and_then(|e| e.to_str()) == Some("md") {
        // 마크다운 파일: 경로 치환
        let content = fs::read_to_string(src)
            .map_err(|e| format!("파일 읽기 실패: {}", e))?;
        let replaced = content.replace("~/.claude/", path_prefix);
        fs::write(dest, replaced)
            .map_err(|e| format!("파일 쓰기 실패: {}", e))?;
    } else {
        // 그 외 파일: 직접 복사
        fs::copy(src, dest)
            .map_err(|e| format!("파일 복사 실패: {}", e))?;
    }
    Ok(())
}

/// settings.json 업데이트 (훅 등록)
fn update_settings_json(settings_path: &Path, skill_name: &str, claude_dir: &Path) -> Result<(), String> {
    let mut settings: serde_json::Value = if settings_path.exists() {
        let content = fs::read_to_string(settings_path)
            .map_err(|e| format!("settings.json 읽기 실패: {}", e))?;
        serde_json::from_str(&content).unwrap_or(serde_json::json!({}))
    } else {
        serde_json::json!({})
    };

    // hooks 섹션 초기화
    if settings.get("hooks").is_none() {
        settings["hooks"] = serde_json::json!({});
    }

    // SessionStart 훅 배열 초기화
    if settings["hooks"].get("SessionStart").is_none() {
        settings["hooks"]["SessionStart"] = serde_json::json!([]);
    }

    // 스킬별 훅 등록 (중복 방지)
    let hook_patterns = [
        format!("{}-check-update", skill_name),
        format!("{}-statusline", skill_name),
    ];

    let hooks_dir = claude_dir.join("hooks");
    for pattern in hook_patterns {
        // 훅 파일 존재 확인
        let hook_js = hooks_dir.join(format!("{}.js", pattern));
        let hook_sh = hooks_dir.join(format!("{}.sh", pattern));

        let hook_command = if hook_js.exists() {
            Some(format!("node \"{}\"", hook_js.display()))
        } else if hook_sh.exists() {
            Some(format!("bash \"{}\"", hook_sh.display()))
        } else {
            None
        };

        if let Some(cmd) = hook_command {
            // 이미 등록되어 있는지 확인
            let session_start = settings["hooks"]["SessionStart"].as_array_mut();
            if let Some(arr) = session_start {
                let already_exists = arr.iter().any(|entry| {
                    entry.get("hooks")
                        .and_then(|h| h.as_array())
                        .map(|hooks| hooks.iter().any(|h| {
                            h.get("command")
                                .and_then(|c| c.as_str())
                                .map(|c| c.contains(&pattern))
                                .unwrap_or(false)
                        }))
                        .unwrap_or(false)
                });

                if !already_exists {
                    arr.push(serde_json::json!({
                        "hooks": [{
                            "type": "command",
                            "command": cmd
                        }]
                    }));
                }
            }
        }
    }

    // 파일 저장
    let content = serde_json::to_string_pretty(&settings)
        .map_err(|e| format!("JSON 직렬화 실패: {}", e))?;
    fs::write(settings_path, content + "\n")
        .map_err(|e| format!("settings.json 쓰기 실패: {}", e))?;

    Ok(())
}

/// 스킬 제거
fn handle_uninstall(name: &str, force: bool) -> Result<(), String> {
    println!();
    println!("═══════════════════════════════════════════════");
    println!("       🗑️  스킬 제거");
    println!("═══════════════════════════════════════════════");
    println!();

    let mut registry = SkillRegistry::load();

    // 스킬 존재 확인
    let entry = match registry.get(name) {
        Some(e) => e.clone(),
        None => {
            println!("  ❌ 등록되지 않은 스킬: {}", name);
            println!();
            println!("═══════════════════════════════════════════════");
            return Err(format!("스킬을 찾을 수 없습니다: {}", name));
        }
    };

    // 설치 안됨
    if !entry.installed {
        println!("  ⚠️  설치되지 않은 스킬: {}", name);
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    // 확인
    if !force {
        println!("  ⚠️  정말 제거하시겠습니까?");
        println!("     스킬: {}", name);
        if let Some(loc) = &entry.install_location {
            println!("     위치: {}", loc);
        }
        println!();
        println!("  💡 강제 제거: gido skill uninstall {} --force", name);
        println!();
        println!("═══════════════════════════════════════════════");
        return Ok(());
    }

    // 제거할 디렉토리 결정
    let target_dir = match entry.install_location.as_deref() {
        Some("global") => dirs::home_dir()
            .map(|h| h.join(".claude"))
            .unwrap_or_else(|| PathBuf::from(".claude")),
        _ => PathBuf::from(".claude"),
    };

    println!("  📍 스킬: {} ({})", name, entry.description);
    println!("  📍 위치: {}", target_dir.display());
    println!();

    // 스킬 관련 파일/디렉토리 제거
    let dirs_to_remove = [
        format!("commands/{}", name),
        format!("skills/{}", name),
        name.to_string(), // get-shit-done 같은 루트 디렉토리
    ];

    let mut removed = 0;
    for dir in dirs_to_remove {
        let path = target_dir.join(&dir);
        if path.exists() {
            match fs::remove_dir_all(&path) {
                Ok(()) => {
                    println!("  ✅ 제거됨: {}", path.display());
                    removed += 1;
                }
                Err(e) => {
                    println!("  ⚠️  제거 실패: {} ({})", path.display(), e);
                }
            }
        }
    }

    // agents에서 스킬 관련 파일 제거
    let agents_dir = target_dir.join("agents");
    if agents_dir.exists() {
        if let Ok(entries) = fs::read_dir(&agents_dir) {
            for entry in entries.flatten() {
                let file_name = entry.file_name().to_string_lossy().to_string();
                if file_name.starts_with(&format!("{}-", name)) ||
                   file_name.starts_with(&format!("{}_", name)) {
                    if let Err(e) = fs::remove_file(entry.path()) {
                        println!("  ⚠️  에이전트 제거 실패: {} ({})", file_name, e);
                    } else {
                        println!("  ✅ 에이전트 제거됨: {}", file_name);
                        removed += 1;
                    }
                }
            }
        }
    }

    // 레지스트리 업데이트
    if let Some(skill) = registry.skills.get_mut(name) {
        skill.installed = false;
        skill.install_location = None;
        skill.enabled = false;
    }
    registry.save()?;

    println!();
    if removed > 0 {
        println!("  ✅ 스킬 제거 완료: {} ({} 항목)", name, removed);
    } else {
        println!("  ⚠️  제거할 파일을 찾지 못했습니다.");
        println!("     수동으로 확인하세요: {}", target_dir.display());
    }
    println!();
    println!("  ℹ️  레지스트리에서 스킬은 유지됩니다.");
    println!("     완전 삭제: gido skill remove {} --force", name);
    println!();
    println!("═══════════════════════════════════════════════");

    Ok(())
}

/// 스킬 설명 추출 (SKILL.md 또는 README.md에서)
fn extract_skill_description(path: &Path) -> String {
    // SKILL.md에서 추출 시도
    let skill_md = path.join("SKILL.md");
    if skill_md.exists() {
        if let Ok(content) = fs::read_to_string(&skill_md) {
            // 첫 번째 # 제목 다음 줄 또는 description 필드
            for line in content.lines() {
                let line = line.trim();
                if line.starts_with("description:") {
                    return line.trim_start_matches("description:").trim().to_string();
                }
                if !line.starts_with('#') && !line.is_empty() && line.len() < 100 {
                    return line.to_string();
                }
            }
        }
    }

    // README.md에서 추출 시도
    let readme = path.join("README.md");
    if readme.exists() {
        if let Ok(content) = fs::read_to_string(&readme) {
            for line in content.lines().skip(1) {
                let line = line.trim();
                if !line.is_empty() && !line.starts_with('#') && !line.starts_with('[') {
                    // 첫 100자만
                    let desc: String = line.chars().take(80).collect();
                    if desc.len() < line.len() {
                        return format!("{}...", desc);
                    }
                    return desc;
                }
            }
        }
    }

    // package.json에서 추출 시도
    let package_json = path.join("package.json");
    if package_json.exists() {
        if let Ok(content) = fs::read_to_string(&package_json) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(desc) = json.get("description").and_then(|v| v.as_str()) {
                    return desc.to_string();
                }
            }
        }
    }

    // 디렉토리 이름에서 생성
    let name = path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");
    format!("{} 스킬", name.replace('-', " "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skill_registry_default() {
        let registry = SkillRegistry::default();
        assert!(registry.skills.is_empty());
    }

    #[test]
    fn test_skill_entry_default() {
        let entry = SkillEntry::default();
        assert!(!entry.enabled);
        assert_eq!(entry.skill_type, "workflow");
    }

    #[test]
    fn test_skill_registry_add_remove() {
        let mut registry = SkillRegistry::default();

        // Add
        let entry = SkillEntry {
            path: "/test/path".to_string(),
            enabled: true,
            installed: false,
            install_location: None,
            description: "Test skill".to_string(),
            skill_type: "workflow".to_string(),
            commands: vec!["cmd1".to_string()],
            install_script: None,
        };

        // 메모리에서만 테스트 (save 호출 안함)
        registry.skills.insert("test".to_string(), entry);
        assert!(registry.get("test").is_some());

        // Remove
        registry.skills.remove("test");
        assert!(registry.get("test").is_none());
    }

    #[test]
    fn test_core_reserved() {
        let mut registry = SkillRegistry::default();
        let entry = SkillEntry::default();

        // core는 예약된 이름
        let result = registry.add("core", entry);
        assert!(result.is_err());
    }

    #[test]
    fn test_extract_command_from_line() {
        let line = "| `/gsd:progress` | 프로젝트 진행 상황 |";
        let cmd = extract_command_from_line(line);
        assert_eq!(cmd, Some("gsd:progress".to_string()));
    }
}
