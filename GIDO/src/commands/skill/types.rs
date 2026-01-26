//! 스킬 타입 정의

use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};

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

pub fn default_skill_type() -> String {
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
