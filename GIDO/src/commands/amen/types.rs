//! Amen 타입 정의

use clap::Args;
use crate::utils::LanguageTier;

/// Amen 명령어 인자
#[derive(Args, Clone)]
pub struct AmenArgs {
    /// 스펙 이름
    pub name: String,

    /// TDD 모드 (테스트 먼저 생성)
    #[arg(long)]
    pub tdd: bool,

    /// 자동 반복 개선 (갭 분석 → 코드 생성 반복)
    #[arg(long)]
    pub iterate: bool,

    /// 반복 최대 횟수 (기본: 3)
    #[arg(long, default_value = "3")]
    pub max_iterations: u32,

    /// 대상 매치율 (기본: 90)
    #[arg(long, default_value = "90")]
    pub target_rate: u32,

    /// 출력 디렉토리 (기본: src/)
    #[arg(short, long, default_value = "src")]
    pub output: String,

    /// 상세 출력
    #[arg(short, long)]
    pub verbose: bool,

    /// 드라이런 (실제 파일 생성 없이 시뮬레이션)
    #[arg(long)]
    pub dry_run: bool,

    /// 상태 확인 모드
    #[arg(long)]
    pub status: bool,

    /// 생성된 파일 목록 확인
    #[arg(long)]
    pub list: bool,
}

/// 생성할 코드 타입
#[derive(Debug, Clone, PartialEq)]
pub enum CodeType {
    /// 테스트 코드
    Test,
    /// 모델/타입 정의
    Model,
    /// 서비스/비즈니스 로직
    Service,
    /// API 핸들러
    Handler,
    /// 유틸리티
    Utility,
}

impl CodeType {
    pub fn name(&self) -> &'static str {
        match self {
            CodeType::Test => "test",
            CodeType::Model => "model",
            CodeType::Service => "service",
            CodeType::Handler => "handler",
            CodeType::Utility => "utility",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            CodeType::Test => "테스트 코드",
            CodeType::Model => "데이터 모델/타입",
            CodeType::Service => "비즈니스 로직",
            CodeType::Handler => "API 핸들러",
            CodeType::Utility => "유틸리티 함수",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            CodeType::Test => "🧪",
            CodeType::Model => "📦",
            CodeType::Service => "⚙️",
            CodeType::Handler => "🔌",
            CodeType::Utility => "🔧",
        }
    }
}

/// 코드 생성 계획
#[derive(Debug)]
pub struct GenerationPlan {
    pub spec_name: String,
    pub items: Vec<GenerationItem>,
    pub tier: LanguageTier,
    pub tdd_mode: bool,
}

/// 생성 항목
#[derive(Debug)]
pub struct GenerationItem {
    pub code_type: CodeType,
    pub file_path: String,
    pub description: String,
    pub requirement_ids: Vec<String>,
    pub priority: String,
}

/// 생성 결과
#[derive(Debug)]
pub struct GenerationResult {
    pub spec_name: String,
    pub files_created: Vec<String>,
    pub files_updated: Vec<String>,
    pub tests_created: usize,
    pub match_rate_before: f64,
    pub match_rate_after: f64,
    pub iterations: u32,
}
