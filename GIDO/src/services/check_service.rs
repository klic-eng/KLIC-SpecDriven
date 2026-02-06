//! CheckService - 검사/검증 서비스
//!
//! 준수 검사, 품질 검사, 보안 검사 기능을 제공합니다.

use super::service_trait::{Service, ServiceError, ServiceContext};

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
        println!("  AI 기본법 준수 검사: {}", file);
        Ok(())
    }

    /// 코드 품질 검사
    pub fn quality(&self, path: &str) -> Result<(), ServiceError> {
        println!("  코드 품질 검사: {}", path);
        Ok(())
    }

    /// 보안 검사
    pub fn security(&self, path: &str) -> Result<(), ServiceError> {
        println!("  보안 검사: {}", path);
        Ok(())
    }

    /// 스펙 검증
    pub fn spec(&self, name: &str) -> Result<(), ServiceError> {
        println!("  스펙 검증: {}", name);
        Ok(())
    }

    /// 전체 검사 실행
    pub fn all(&self) -> Result<(), ServiceError> {
        println!("  전체 검사 실행");
        Ok(())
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
            CheckInput::Quality { path } => {
                self.quality(&path)?;
                Ok(CheckOutput::Success)
            }
            CheckInput::Security { path } => {
                self.security(&path)?;
                Ok(CheckOutput::Success)
            }
            CheckInput::Spec { name } => {
                self.spec(&name)?;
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
    Compliance { file: String },
    Quality { path: String },
    Security { path: String },
    Spec { name: String },
    All,
}

pub enum CheckOutput {
    Success,
}
