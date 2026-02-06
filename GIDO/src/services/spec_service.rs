//! SpecService - 스펙 관리 서비스
//!
//! 스펙 생성, 검증, 목록 조회, 상태 확인, 파싱 기능을 제공합니다.
//! 기존 commands/spec 모듈의 로직을 Service Layer로 캡슐화합니다.

use crate::gido_paths;
use super::service_trait::{Service, ServiceError, ServiceContext};

/// SpecService - 스펙 관리 비즈니스 로직
///
/// # 예시
///
/// ```ignore
/// use gido::services::SpecService;
///
/// let service = SpecService::new();
/// service.new("user-auth", None, false, false, "src")?;
/// ```
pub struct SpecService {
    context: ServiceContext,
}

impl SpecService {
    /// 새 SpecService 인스턴스 생성
    pub fn new() -> Self {
        Self {
            context: ServiceContext::new(),
        }
    }

    /// 컨텍스트와 함께 새 SpecService 인스턴스 생성
    pub fn with_context(context: ServiceContext) -> Self {
        Self { context }
    }

    /// 스펙 생성
    ///
    /// # Arguments
    ///
    /// * `name` - 스펙 이름 (예: "user-auth")
    /// * `template` - 템플릿 이름 (예: "api", "ui", "batch")
    /// * `questions` - 대화형 질문 모드 (deprecated, --chobo 권장)
    /// * `auto_classify` - 프로젝트 스캔으로 작업 크기 자동 분류
    /// * `scan_path` - 자동 분류 대상 경로 (기본: "src/")
    pub fn create(
        &self,
        name: &str,
        template: Option<String>,
        questions: bool,
        auto_classify: bool,
        scan_path: &str,
    ) -> Result<(), ServiceError> {
        // 기존 핸들러 호출 (위임)
        crate::commands::spec::new::handle_new(name, template, questions, auto_classify, scan_path)
            .map_err(ServiceError::Internal)
    }

    /// 스펙 검증 (EARS + RFC 2119)
    ///
    /// # Arguments
    ///
    /// * `name` - 스펙 이름 (None이면 전체 검증)
    /// * `strict` - 엄격 모드 (경고도 오러 처리)
    pub fn validate(&self, name: Option<&str>, strict: bool) -> Result<(), ServiceError> {
        crate::commands::spec::validate::handle_validate(name, strict)
            .map_err(ServiceError::Internal)
    }

    /// 스펙 목록 조회
    ///
    /// # Arguments
    ///
    /// * `verbose` - 상세 정보 표시
    pub fn list(&self, verbose: bool) -> Result<(), ServiceError> {
        crate::commands::spec::list::handle_list(verbose)
            .map_err(ServiceError::Internal)
    }

    /// 스펙 상태 조회
    ///
    /// # Arguments
    ///
    /// * `name` - 스펙 이름
    pub fn status(&self, name: &str) -> Result<(), ServiceError> {
        crate::commands::spec::list::handle_status(name)
            .map_err(ServiceError::Internal)
    }

    /// 스펙 파싱 (마크다운 → JSON)
    ///
    /// # Arguments
    ///
    /// * `name` - 스펙 이름 (None이면 전체)
    /// * `output` - 출력 디렉토리 (기본: .gido/data)
    pub fn parse(&self, name: Option<&str>, output: &str) -> Result<(), ServiceError> {
        crate::commands::spec::parse::handle_parse(name, output)
            .map_err(ServiceError::Internal)
    }

    /// 스펙 존재 확인
    ///
    /// # Arguments
    ///
    /// * `name` - 스펙 이름
    pub fn exists(&self, name: &str) -> bool {
        let spec_dir = gido_paths::specs_dir().join(name);
        spec_dir.exists()
    }

    /// 스펙 경로 조회
    ///
    /// # Arguments
    ///
    /// * `name` - 스펙 이름
    pub fn get_path(&self, name: &str) -> Result<std::path::PathBuf, ServiceError> {
        let spec_dir = gido_paths::specs_dir().join(name);
        if !spec_dir.exists() {
            return Err(ServiceError::SpecNotFound(name.to_string()));
        }
        Ok(spec_dir)
    }

    /// requirements.md 파일 경로 조회
    ///
    /// # Arguments
    ///
    /// * `name` - 스펙 이름
    pub fn get_requirements_path(&self, name: &str) -> Result<std::path::PathBuf, ServiceError> {
        let spec_dir = self.get_path(name)?;
        let req_path = spec_dir.join("requirements.md");
        if !req_path.exists() {
            return Err(ServiceError::CodeNotFound(format!("{}/requirements.md", name)));
        }
        Ok(req_path)
    }
}

impl Default for SpecService {
    fn default() -> Self {
        Self::new()
    }
}

// Service 트레이트 구현 (입력-출력 타입 지정)
impl Service for SpecService {
    type Input = SpecInput;
    type Output = SpecOutput;

    fn execute(&self, input: Self::Input) -> Result<Self::Output, ServiceError> {
        match input {
            SpecInput::Create { name, template, questions, auto_classify, scan_path } => {
                self.create(&name, template, questions, auto_classify, &scan_path)?;
                Ok(SpecOutput::Success)
            }
            SpecInput::Validate { name, strict } => {
                self.validate(name.as_deref(), strict)?;
                Ok(SpecOutput::Success)
            }
            SpecInput::List { verbose } => {
                self.list(verbose)?;
                Ok(SpecOutput::Success)
            }
            SpecInput::Status { name } => {
                self.status(&name)?;
                Ok(SpecOutput::Success)
            }
            SpecInput::Parse { name, output } => {
                self.parse(name.as_deref(), &output)?;
                Ok(SpecOutput::Success)
            }
        }
    }
}

/// SpecService 입력 타입
pub enum SpecInput {
    Create {
        name: String,
        template: Option<String>,
        questions: bool,
        auto_classify: bool,
        scan_path: String,
    },
    Validate {
        name: Option<String>,
        strict: bool,
    },
    List {
        verbose: bool,
    },
    Status {
        name: String,
    },
    Parse {
        name: Option<String>,
        output: String,
    },
}

/// SpecService 출력 타입
pub enum SpecOutput {
    Success,
    SpecList(Vec<SpecInfo>),
    SpecStatus(SpecInfo),
}

/// 스펙 정보
#[derive(Debug, Clone)]
pub struct SpecInfo {
    pub name: String,
    pub path: std::path::PathBuf,
    pub has_requirements: bool,
    pub has_design: bool,
    pub has_tasks: bool,
    pub has_acceptance: bool,
    pub status: Option<String>,
    pub tier: Option<String>,
}
