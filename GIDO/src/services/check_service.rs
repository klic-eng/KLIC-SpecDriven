//! CheckService - 검사/검증 서비스
//!
//! 준수 검사, 품질 검사, 보안 검사 기능을 제공합니다.

use super::service_trait::{Service, ServiceContext, ServiceError};

/// CheckService - 검사/검증 비즈니스 로직
pub struct CheckService {
    context: ServiceContext,
}

impl CheckService {
    pub fn new() -> Self {
        Self {
            context: ServiceContext::new(),
        }
    }

    pub fn with_context(context: ServiceContext) -> Self {
        Self { context }
    }

    /// AI 기본법 준수 검사
    pub fn compliance(&self, file: &str) -> Result<(), ServiceError> {
        use crate::commands::compliance::{handle_compliance, ComplianceAction};
        handle_compliance(ComplianceAction::Check {
            file: file.to_string(),
        })
        .map_err(ServiceError::Internal)
    }

    /// 코드 품질 검사
    pub fn quality(
        &self,
        path: &str,
        max_complexity: usize,
        verbose: bool,
    ) -> Result<(), ServiceError> {
        use crate::commands::quality::{handle_quality, QualityAction};
        handle_quality(QualityAction::Check {
            path: path.to_string(),
            max_complexity,
            verbose: verbose || self.context.verbose,
        })
        .map_err(ServiceError::Internal)
    }

    /// 보안 검사
    pub fn security(
        &self,
        path: &str,
        category: Option<&str>,
        ci: bool,
    ) -> Result<(), ServiceError> {
        use crate::commands::quality::{handle_quality, QualityAction};
        handle_quality(QualityAction::Security {
            path: path.to_string(),
            category: category.map(|s| s.to_string()),
            ci,
        })
        .map_err(ServiceError::Internal)
    }

    /// 스펙 검증
    pub fn spec(&self, name: &str) -> Result<(), ServiceError> {
        crate::commands::spec::validate::handle_validate(Some(name), false)
            .map_err(ServiceError::Internal)
    }

    /// 전체 검사 실행
    pub fn all(&self) -> Result<(), ServiceError> {
        let verbose = self.context.verbose;
        // Run all checks: compliance, quality, security, spec
        self.compliance(".")?;
        self.quality(".", 10, verbose)?;
        self.security(".", None, false)?;
        self.spec_all()?;
        Ok(())
    }

    /// All specs validation
    fn spec_all(&self) -> Result<(), ServiceError> {
        crate::commands::spec::validate::handle_validate(None, false)
            .map_err(ServiceError::Internal)
    }
}

impl Default for CheckService {
    fn default() -> Self {
        Self::new()
    }
}

impl Service for CheckService {
    type Input = CheckInput;
    type Output = CheckOutput;

    fn execute(&self, input: Self::Input) -> Result<Self::Output, ServiceError> {
        match input {
            CheckInput::Compliance { file } => {
                self.compliance(&file)?;
                Ok(CheckOutput::Success)
            }
            CheckInput::Quality {
                path,
                max_complexity,
                verbose,
            } => {
                self.quality(&path, max_complexity, verbose)?;
                Ok(CheckOutput::Success)
            }
            CheckInput::Security { path, category, ci } => {
                self.security(&path, category.as_deref(), ci)?;
                Ok(CheckOutput::Success)
            }
            CheckInput::Spec { name } => {
                if name == "all" {
                    self.spec_all()?;
                } else {
                    self.spec(&name)?;
                }
                Ok(CheckOutput::Success)
            }
            CheckInput::All => {
                self.all()?;
                Ok(CheckOutput::Success)
            }
        }
    }
}

pub enum CheckInput {
    Compliance {
        file: String,
    },
    Quality {
        path: String,
        max_complexity: usize,
        verbose: bool,
    },
    Security {
        path: String,
        category: Option<String>,
        ci: bool,
    },
    Spec {
        name: String,
    },
    All,
}

pub enum CheckOutput {
    Success,
}
