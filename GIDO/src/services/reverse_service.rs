//! ReverseService - 코드→스펙 추출 서비스
//!
//! 코드 스캔, 추출, 스펙 생성 기능을 제공합니다.

use super::service_trait::{Service, ServiceError, ServiceContext};

/// ReverseService - 코드→스펙 추출 비즈니스 로직
pub struct ReverseService {
    context: ServiceContext,
}

impl ReverseService {
    pub fn new() -> Self {
        Self {
            context: ServiceContext::new(),
        }
    }

    pub fn with_context(context: ServiceContext) -> Self {
        Self { context }
    }

    /// 코드 스캔
    pub fn scan(&self, path: &str) -> Result<(), ServiceError> {
        println!("  코드 스캔: {}", path);
        Ok(())
    }

    /// 스펙 추출
    pub fn extract(&self, path: &str) -> Result<(), ServiceError> {
        println!("  스펙 추출: {}", path);
        Ok(())
    }

    /// 스펙 생성
    pub fn create(&self, name: &str, path: &str) -> Result<(), ServiceError> {
        println!("  스펙 생성: {} from {}", name, path);
        Ok(())
    }
}

impl Default for ReverseService {
    fn default() -> Self {
        Self::new()
    }
}

impl Service for ReverseService {
    type Input = ReverseInput;
    type Output = ReverseOutput;

    fn execute(&self, input: Self::Input) -> Result<Self::Output, ServiceError> {
        match input {
            ReverseInput::Scan { path } => {
                self.scan(&path)?;
                Ok(ReverseOutput::Success)
            }
            ReverseInput::Extract { path } => {
                self.extract(&path)?;
                Ok(ReverseOutput::Success)
            }
            ReverseInput::Create { name, path } => {
                self.create(&name, &path)?;
                Ok(ReverseOutput::Success)
            }
        }
    }
}

pub enum ReverseInput {
    Scan { path: String },
    Extract { path: String },
    Create { name: String, path: String },
}

pub enum ReverseOutput {
    Success,
}
