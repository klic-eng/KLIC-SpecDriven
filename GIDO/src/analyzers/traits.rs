//! # Analyzer Traits
//!
//! 모든 언어 분석기가 구현해야 하는 공통 인터페이스

use std::path::Path;
use std::fmt;

/// 분석 오류
#[derive(Debug)]
pub enum AnalyzerError {
    /// 파싱 실패
    ParseError(String),
    /// 파일 읽기 실패
    IoError(std::io::Error),
    /// 지원하지 않는 언어
    UnsupportedLanguage(String),
    /// 기타 오류
    Other(String),
}

impl fmt::Display for AnalyzerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AnalyzerError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            AnalyzerError::IoError(e) => write!(f, "IO error: {}", e),
            AnalyzerError::UnsupportedLanguage(lang) => write!(f, "Unsupported language: {}", lang),
            AnalyzerError::Other(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for AnalyzerError {}

impl From<std::io::Error> for AnalyzerError {
    fn from(e: std::io::Error) -> Self {
        AnalyzerError::IoError(e)
    }
}

/// 가시성 수준
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Private,
    Protected,  // 일부 언어용
    Internal,   // 패키지/모듈 수준
}

impl Default for Visibility {
    fn default() -> Self {
        Visibility::Private
    }
}

/// 파라미터 정보
#[derive(Debug, Clone)]
pub struct ParamInfo {
    pub name: String,
    pub type_annotation: Option<String>,
    pub default_value: Option<String>,
    pub is_optional: bool,
}

/// 함수/메서드 정보
#[derive(Debug, Clone)]
pub struct FunctionInfo {
    pub name: String,
    pub visibility: Visibility,
    pub params: Vec<ParamInfo>,
    pub return_type: Option<String>,
    pub is_async: bool,
    pub doc_comment: Option<String>,
    pub line_start: usize,
    pub line_end: usize,
    /// 추출된 동작 설명 (EARS 변환용)
    pub inferred_behavior: Option<String>,
}

/// 필드/속성 정보
#[derive(Debug, Clone)]
pub struct FieldInfo {
    pub name: String,
    pub type_annotation: Option<String>,
    pub visibility: Visibility,
    pub is_optional: bool,
    pub default_value: Option<String>,
    pub doc_comment: Option<String>,
}

/// 구조체/클래스 정보
#[derive(Debug, Clone)]
pub struct StructInfo {
    pub name: String,
    pub visibility: Visibility,
    pub fields: Vec<FieldInfo>,
    pub methods: Vec<FunctionInfo>,
    pub doc_comment: Option<String>,
    pub line_start: usize,
    pub line_end: usize,
    /// 상속/구현 정보
    pub extends: Option<String>,
    pub implements: Vec<String>,
}

/// Trait/Interface 정보
#[derive(Debug, Clone)]
pub struct TraitInfo {
    pub name: String,
    pub visibility: Visibility,
    pub methods: Vec<FunctionInfo>,
    pub doc_comment: Option<String>,
    pub line_start: usize,
    pub line_end: usize,
}

/// Enum 정보
#[derive(Debug, Clone)]
pub struct EnumInfo {
    pub name: String,
    pub visibility: Visibility,
    pub variants: Vec<String>,
    pub doc_comment: Option<String>,
    pub line_start: usize,
    pub line_end: usize,
}

/// Import/Use 정보
#[derive(Debug, Clone)]
pub struct ImportInfo {
    pub path: String,
    pub alias: Option<String>,
    pub items: Vec<String>,  // 특정 아이템만 import할 경우
}

/// 파일 분석 결과
#[derive(Debug, Clone)]
pub struct FileAnalysis {
    /// 파일 경로
    pub path: String,
    /// 감지된 언어
    pub language: String,
    /// Import/Use 문
    pub imports: Vec<ImportInfo>,
    /// 함수 목록
    pub functions: Vec<FunctionInfo>,
    /// 구조체/클래스 목록
    pub structs: Vec<StructInfo>,
    /// Trait/Interface 목록
    pub traits: Vec<TraitInfo>,
    /// Enum 목록
    pub enums: Vec<EnumInfo>,
    /// 모듈 수준 doc comment
    pub module_doc: Option<String>,
    /// 총 라인 수
    pub total_lines: usize,
    /// 코드 라인 수 (주석/공백 제외)
    pub code_lines: usize,
    /// 분석 신뢰도 (0.0 - 1.0)
    pub confidence: f64,
}

impl FileAnalysis {
    /// 새 분석 결과 생성
    pub fn new(path: &str, language: &str) -> Self {
        Self {
            path: path.to_string(),
            language: language.to_string(),
            imports: Vec::new(),
            functions: Vec::new(),
            structs: Vec::new(),
            traits: Vec::new(),
            enums: Vec::new(),
            module_doc: None,
            total_lines: 0,
            code_lines: 0,
            confidence: 1.0,
        }
    }

    /// Public API 추출 (스펙 생성용)
    pub fn public_api(&self) -> PublicApi {
        PublicApi {
            functions: self.functions.iter()
                .filter(|f| f.visibility == Visibility::Public)
                .cloned()
                .collect(),
            structs: self.structs.iter()
                .filter(|s| s.visibility == Visibility::Public)
                .cloned()
                .collect(),
            traits: self.traits.iter()
                .filter(|t| t.visibility == Visibility::Public)
                .cloned()
                .collect(),
            enums: self.enums.iter()
                .filter(|e| e.visibility == Visibility::Public)
                .cloned()
                .collect(),
        }
    }
}

/// Public API 요약
#[derive(Debug, Clone)]
pub struct PublicApi {
    pub functions: Vec<FunctionInfo>,
    pub structs: Vec<StructInfo>,
    pub traits: Vec<TraitInfo>,
    pub enums: Vec<EnumInfo>,
}

/// 언어 분석기 트레이트
/// 모든 분석기가 구현해야 하는 공통 인터페이스
pub trait LanguageAnalyzer: Send + Sync {
    /// 지원하는 파일 확장자 목록
    fn extensions(&self) -> &[&str];

    /// 언어 이름
    fn language_name(&self) -> &str;

    /// 파일 분석
    fn analyze_file(&self, path: &Path, content: &str) -> Result<FileAnalysis, AnalyzerError>;

    /// 분석기 정확도 (0.0 - 1.0)
    /// syn = 1.0 (native AST)
    /// tree-sitter = 0.95
    /// regex fallback = 0.6
    fn accuracy(&self) -> f64;

    /// 분석기 우선순위 (높을수록 우선)
    fn priority(&self) -> u8 {
        100
    }
}
