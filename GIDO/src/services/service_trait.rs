//! Service Layer 공통 인터페이스
//!
//! 모든 Service 트레이트의 기반이 되는 인터페이스를 정의합니다.

use std::fmt;

/// Service 트레이트 - 모든 서비스의 기반 인터페이스
///
/// 각 서비스는 이 트레이트를 구현하여 비즈니스 로직을 캡슐화합니다.
/// CLI, Web API, 테스트 등 다양한 컨텍스트에서 동일한 서비스를 재사용할 수 있습니다.
pub trait Service {
    /// 서비스 입력 타입
    type Input;

    /// 서비스 출력 타입
    type Output;

    /// 서비스 로직 실행
    ///
    /// # Errors
    ///
    /// 입력 검증 실패, 리소스 부족, 외부 서비스 오류 등의 경우 에러를 반환합니다.
    fn execute(&self, input: Self::Input) -> Result<Self::Output, ServiceError>;
}

/// Service 에러 타입
///
/// 서비스 레이어에서 발생할 수 있는 공통 에러를 정의합니다.
#[derive(Debug, Clone)]
pub enum ServiceError {
    /// IO 에러
    Io(String),

    /// 스펙을 찾을 수 없음
    SpecNotFound(String),

    /// 잘못된 입력
    InvalidInput(String),

    /// LLM 관련 에러
    Llm(String),

    /// 파싱 에러
    Parse(String),

    /// 검증 에러
    Validation(String),

    /// 코드를 찾을 수 없음
    CodeNotFound(String),

    /// 매핑을 찾을 수 없음
    MappingNotFound(String),

    /// 내부 에러
    Internal(String),
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::Io(msg) => write!(f, "IO error: {}", msg),
            ServiceError::SpecNotFound(name) => write!(f, "Spec not found: {}", name),
            ServiceError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            ServiceError::Llm(msg) => write!(f, "LLM error: {}", msg),
            ServiceError::Parse(msg) => write!(f, "Parse error: {}", msg),
            ServiceError::Validation(msg) => write!(f, "Validation error: {}", msg),
            ServiceError::CodeNotFound(path) => write!(f, "Code not found: {}", path),
            ServiceError::MappingNotFound(msg) => write!(f, "Mapping not found: {}", msg),
            ServiceError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for ServiceError {}

// From implementations for easy conversion
impl From<std::io::Error> for ServiceError {
    fn from(err: std::io::Error) -> Self {
        ServiceError::Io(err.to_string())
    }
}

impl From<ServiceError> for String {
    fn from(err: ServiceError) -> Self {
        err.to_string()
    }
}

/// ServiceContext - 서비스 실행 컨텍스트
///
/// 서비스 실행에 필요한 공통 컨텍스트 정보를 담습니다.
#[derive(Debug, Clone)]
pub struct ServiceContext {
    /// 프로젝트 루트 경로
    pub project_root: std::path::PathBuf,

    /// 상세 출력 여부
    pub verbose: bool,

    /// 엄격 모드 (경고를 에러로 처리)
    pub strict: bool,

    /// 드라이런 (실제 실행 없이 시뮬레이션만)
    pub dry_run: bool,
}

impl Default for ServiceContext {
    fn default() -> Self {
        Self {
            project_root: std::env::current_dir()
                .unwrap_or_else(|_| ".".into())
                .canonicalize()
                .unwrap_or_else(|_| ".".into()),
            verbose: false,
            strict: false,
            dry_run: false,
        }
    }
}

impl ServiceContext {
    /// 새 서비스 컨텍스트 생성
    pub fn new() -> Self {
        Self::default()
    }

    /// 상세 출력 모드 설정
    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }

    /// 엄격 모드 설정
    pub fn with_strict(mut self, strict: bool) -> Self {
        self.strict = strict;
        self
    }

    /// 드라이런 모드 설정
    pub fn with_dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = dry_run;
        self
    }

    /// 프로젝트 루트 경로 설정
    pub fn with_project_root(mut self, path: std::path::PathBuf) -> Self {
        self.project_root = path;
        self
    }
}
