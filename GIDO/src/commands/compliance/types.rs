//! Compliance 타입 정의

use clap::Subcommand;
use std::path::PathBuf;
use crate::compliance::pii_filter::PiiSeverity;

#[derive(Subcommand, Clone)]
pub enum ComplianceAction {
    /// 전체 준법성 검사
    Check {
        /// 검사할 파일 경로
        #[arg(default_value = "-")]
        file: String,
    },
    /// 개인정보(PII) 포함 여부 검사
    Pii {
        /// 검사할 파일 경로
        #[arg(default_value = "-")]
        file: String,
    },
    /// 딥페이크 위험도 평가
    Deepfake,
    /// 초보자용 대화형 안전 체크 (5가지 질문)
    Beginner,
    /// 직장인 체크리스트 출력
    Office,
    /// 크리에이터 체크리스트 출력
    Creator,
    /// 디렉토리 재귀 스캔 (.gitignore 존중)
    Scan {
        /// 스캔할 경로 (기본: 현재 디렉토리)
        #[arg(default_value = ".")]
        path: String,
        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// 프로젝트 전체 스캔 (.gido 설정 기반)
    Project {
        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// AI 위험평가 보고서 생성 (고영향 AI용)
    Report {
        /// 프로젝트/시스템 이름
        #[arg(short, long)]
        name: Option<String>,
        /// 출력 디렉토리 (기본: compliance-reports/{name}/)
        #[arg(short, long)]
        output: Option<String>,
    },
    /// GIDO 헌법 검증 (제9장: 개발 원칙, 제10장: KLAW)
    Constitution {
        /// 검사할 파일 경로 (기본: 현재 디렉토리)
        #[arg(default_value = ".")]
        path: String,
        /// 제9장만 검사 (GIDO 개발 원칙)
        #[arg(long)]
        chapter9: bool,
        /// 제10장만 검사 (한국 AI 기본법)
        #[arg(long)]
        chapter10: bool,
        /// 엄격 모드 (경고도 실패 처리)
        #[arg(short, long)]
        strict: bool,
        /// 상세 출력
        #[arg(short, long)]
        verbose: bool,
    },
    /// [Hook] 코드 편집 전 스펙/보안 검사 (Claude Code PreToolCall:Edit)
    CheckEdit,
    /// [Hook] 파일 생성 전 스펙 검사 (Claude Code PreToolCall:Write)
    CheckWrite,
    /// [Hook] 커밋 후 TDD 규칙 확인 (Claude Code PostToolCall:Bash git commit)
    PostCommit,
}

/// 스캔 결과 집계
#[derive(Default)]
pub struct ScanResult {
    pub total_files: usize,
    pub scanned_files: usize,
    pub files_with_issues: usize,
    pub absolute_violations: usize,  // 절대 금지 (주민번호, 카드번호 등)
    pub critical_violations: usize,  // 매우 위험 (회사 기밀)
    pub high_violations: usize,      // 위험 (개인정보)
    pub issues: Vec<FileIssue>,
}

pub struct FileIssue {
    pub path: PathBuf,
    pub severity: PiiSeverity,
    pub pii_types: Vec<String>,
}

/// 코드 파일 확장자
pub const CODE_EXTENSIONS: &[&str] = &[
    "rs", "py", "js", "ts", "tsx", "jsx", "java", "go", "rb", "php",
    "c", "cpp", "h", "hpp", "cs", "swift", "kt", "scala", "sh", "bash",
    "sql", "json", "yaml", "yml", "toml", "xml", "html", "css", "scss",
    "md", "txt", "env", "config", "conf", "ini",
];

/// 고영향 AI 10대 영역 (AI 기본법 2026)
pub const HIGH_IMPACT_DOMAINS: &[(&str, &str)] = &[
    ("recruitment", "고용 및 인사관리 (채용, 승진, 해고)"),
    ("education", "교육 (입학, 학업평가, 학습지원)"),
    ("finance", "금융 (신용평가, 대출심사, 보험)"),
    ("healthcare", "의료 (진단, 치료권고, 건강관리)"),
    ("justice", "사법 (재범예측, 양형, 보석심사)"),
    ("welfare", "복지 (수급자격, 급여산정)"),
    ("immigration", "출입국 (비자심사, 입국심사)"),
    ("infrastructure", "기반시설 (교통, 에너지, 통신)"),
    ("law_enforcement", "법집행 (수사, 감시, 예측치안)"),
    ("biometric", "생체인식 (얼굴인식, 음성인식, 감정분석)"),
];

/// 위험 수준
#[derive(Clone, Copy, PartialEq)]
pub enum RiskLevel {
    Critical,  // 심각
    High,      // 높음
    Medium,    // 중간
    Low,       // 낮음
}

impl RiskLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            RiskLevel::Critical => "심각 (Critical)",
            RiskLevel::High => "높음 (High)",
            RiskLevel::Medium => "중간 (Medium)",
            RiskLevel::Low => "낮음 (Low)",
        }
    }

    pub fn emoji(&self) -> &'static str {
        match self {
            RiskLevel::Critical => "🔴",
            RiskLevel::High => "🟠",
            RiskLevel::Medium => "🟡",
            RiskLevel::Low => "🟢",
        }
    }
}

/// 위험평가 보고서 데이터
pub struct RiskReport {
    // 1. 시스템 식별
    pub system_name: String,
    pub system_description: String,
    pub main_functions: Vec<String>,

    // 2. 고영향 AI 판단
    pub is_high_impact: bool,
    pub high_impact_domain: Option<String>,
    pub high_impact_reason: String,

    // 3. 위험 요소
    pub risks: Vec<RiskItem>,

    // 4. 데이터 처리
    pub data_types: Vec<String>,
    pub data_sources: Vec<String>,
    pub data_retention: String,

    // 5. 완화 조치
    pub mitigations: Vec<String>,

    // 6. 메타데이터
    pub assessor: String,
    pub assessment_date: String,
    pub version: String,
}

pub struct RiskItem {
    pub category: String,
    pub description: String,
    pub level: RiskLevel,
    pub likelihood: String,
    pub impact: String,
    pub mitigation: String,
}
