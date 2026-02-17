//! CodeService - 코드 관리 서비스
//!
//! 스펙 기반 코드 생성, 검토, 수정, 품질 검사 기능을 제공합니다.
//! 기존 commands/amen 모듈의 로직을 Service Layer로 캡슐화합니다.

use super::service_trait::{Service, ServiceContext, ServiceError};

/// CodeService - 코드 관리 비즈니스 로직
///
/// # 예시
///
/// ```ignore
/// use gido::services::CodeService;
///
/// let service = CodeService::new();
/// service.create("user-auth", true, false, 3, 90, "src", false, false)?;
/// ```
pub struct CodeService {
    context: ServiceContext,
}

impl CodeService {
    /// 새 CodeService 인스턴스 생성
    pub fn new() -> Self {
        Self {
            context: ServiceContext::new(),
        }
    }

    /// 컨텍스트와 함께 새 CodeService 인스턴스 생성
    pub fn with_context(context: ServiceContext) -> Self {
        Self { context }
    }

    /// 스펙 기반 코드 생성 (amen → code create)
    ///
    /// # Arguments
    ///
    /// * `spec` - 스펙 이름
    /// * `tdd` - TDD 모드
    /// * `iterate` - 자동 반복 개선 모드
    /// * `max_iterations` - 최대 반복 횟수
    /// * `target_rate` - 목표 매치율 (0-100)
    /// * `output` - 출력 디렉토리
    /// * `verbose` - 상세 출력
    /// * `dry_run` - 드라이런 모드
    pub fn create(
        &self,
        spec: &str,
        tdd: bool,
        iterate: bool,
        max_iterations: u32,
        target_rate: u32,
        output: &str,
        verbose: bool,
        dry_run: bool,
    ) -> Result<(), ServiceError> {
        use crate::commands::amen::{handle_amen, AmenArgs};

        let args = AmenArgs {
            name: spec.to_string(),
            tdd,
            iterate,
            max_iterations,
            target_rate,
            output: output.to_string(),
            verbose,
            dry_run,
            status: false,
            list: false,
        };

        handle_amen(args).map_err(ServiceError::Internal)
    }

    /// 코드 경로 분석 (code analyze)
    ///
    /// # Arguments
    ///
    /// * `path` - 분석할 코드 경로
    pub fn analyze(&self, path: &str) -> Result<(), ServiceError> {
        // 코드 분석 기능 - 추후 구현
        // 현재는 gap analysis를 사용
        println!("  코드 분석: {}", path);
        println!("  이 기능은 추후 구현 예정입니다.");
        Ok(())
    }

    /// 코드 검토 (code review)
    ///
    /// # Arguments
    ///
    /// * `target` - 검토 대상 (None이면 전체)
    pub fn review(&self, target: Option<&str>) -> Result<(), ServiceError> {
        // 코드 검토 기능 - 추후 구현
        match target {
            Some(t) => println!("  코드 검토: {}", t),
            None => println!("  전체 코드 검토"),
        }
        println!("  이 기능은 추후 구현 예정입니다.");
        Ok(())
    }

    /// 코드 수정 (code fix)
    ///
    /// # Arguments
    ///
    /// * `path` - 수정할 코드 경로 (None이면 자동 감지)
    pub fn fix(&self, path: Option<&str>) -> Result<(), ServiceError> {
        // autofix 기능
        use crate::commands::autofix::{handle_autofix, AutoFixAction};

        let action = AutoFixAction::Fix {
            name: None,
            until: None,
            threshold: None,
            max_iterations: 5,
            evaluator: crate::commands::autofix::EvaluatorType::Gap,
            dry_run: false,
            verbose: false,
            output: None,
        };

        handle_autofix(action).map_err(ServiceError::Internal)
    }

    /// 코드 품질 검사 (code quality)
    ///
    /// # Arguments
    ///
    /// * `path` - 검사할 코드 경로
    pub fn quality(&self, path: &str) -> Result<(), ServiceError> {
        use crate::commands::quality::{handle_quality, QualityAction};

        let action = QualityAction::Check {
            path: path.to_string(),
            max_complexity: 10,
            verbose: false,
        };

        handle_quality(action).map_err(ServiceError::Internal)
    }

    /// 생성 상태 조회 (code status)
    ///
    /// # Arguments
    ///
    /// * `spec` - 스펙 이름
    pub fn status(&self, spec: &str) -> Result<(), ServiceError> {
        use crate::commands::amen::{handle_amen, AmenArgs};

        let args = AmenArgs {
            name: spec.to_string(),
            tdd: false,
            iterate: false,
            max_iterations: 3,
            target_rate: 90,
            output: "src".to_string(),
            verbose: false,
            dry_run: false,
            status: true,
            list: false,
        };

        handle_amen(args).map_err(ServiceError::Internal)
    }

    /// 생성 목록 조회 (code list)
    ///
    /// # Arguments
    ///
    /// * `spec` - 스펙 이름 (None이면 전체)
    pub fn list(&self, spec: Option<&str>) -> Result<(), ServiceError> {
        use crate::commands::amen::{handle_amen, AmenArgs};

        let args = AmenArgs {
            name: spec.unwrap_or("").to_string(),
            tdd: false,
            iterate: false,
            max_iterations: 3,
            target_rate: 90,
            output: "src".to_string(),
            verbose: false,
            dry_run: false,
            status: false,
            list: true,
        };

        handle_amen(args).map_err(ServiceError::Internal)
    }
}

impl Default for CodeService {
    fn default() -> Self {
        Self::new()
    }
}

// Service 트레이트 구현
impl Service for CodeService {
    type Input = CodeInput;
    type Output = CodeOutput;

    fn execute(&self, input: Self::Input) -> Result<Self::Output, ServiceError> {
        match input {
            CodeInput::Create {
                spec,
                tdd,
                iterate,
                max_iterations,
                target_rate,
                output,
                verbose,
                dry_run,
            } => {
                self.create(
                    &spec,
                    tdd,
                    iterate,
                    max_iterations,
                    target_rate,
                    &output,
                    verbose,
                    dry_run,
                )?;
                Ok(CodeOutput::Success)
            }
            CodeInput::Analyze { path } => {
                self.analyze(&path)?;
                Ok(CodeOutput::Success)
            }
            CodeInput::Review { target } => {
                self.review(target.as_deref())?;
                Ok(CodeOutput::Success)
            }
            CodeInput::Fix { path } => {
                self.fix(path.as_deref())?;
                Ok(CodeOutput::Success)
            }
            CodeInput::Quality { path } => {
                self.quality(&path)?;
                Ok(CodeOutput::Success)
            }
        }
    }
}

/// CodeService 입력 타입
pub enum CodeInput {
    Create {
        spec: String,
        tdd: bool,
        iterate: bool,
        max_iterations: u32,
        target_rate: u32,
        output: String,
        verbose: bool,
        dry_run: bool,
    },
    Analyze {
        path: String,
    },
    Review {
        target: Option<String>,
    },
    Fix {
        path: Option<String>,
    },
    Quality {
        path: String,
    },
}

/// CodeService 출력 타입
pub enum CodeOutput {
    Success,
    AnalysisResult(Vec<CodeIssue>),
    ReviewReport(ReviewReport),
}

/// 코드 이슈
#[derive(Debug, Clone)]
pub struct CodeIssue {
    pub severity: String,
    pub message: String,
    pub file: String,
    pub line: usize,
}

/// 검토 보고서
#[derive(Debug, Clone)]
pub struct ReviewReport {
    pub total_files: usize,
    pub total_issues: usize,
    pub critical_issues: usize,
}
