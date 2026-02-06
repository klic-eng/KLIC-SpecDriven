//! UtilService - 유틸리티 서비스
//!
//! 검색, 목록 조회, 내보내기, 감시 기능을 제공합니다.

use super::service_trait::{Service, ServiceError, ServiceContext};

/// UtilService - 유틸리티 비즈니스 로직
pub struct UtilService {
    context: ServiceContext,
}

impl UtilService {
    pub fn new() -> Self {
        Self {
            context: ServiceContext::new(),
        }
    }

    pub fn with_context(context: ServiceContext) -> Self {
        Self { context }
    }

    /// 검색
    pub fn search(&self, keyword: &str) -> Result<(), ServiceError> {
        println!("  검색: {}", keyword);
        Ok(())
    }

    /// 목록 조회
    pub fn list(&self, target: &str) -> Result<(), ServiceError> {
        println!("  목록 조회: {}", target);
        Ok(())
    }

    /// 내보내기
    pub fn export(&self, format: &str) -> Result<(), ServiceError> {
        println!("  내보내기: {}", format);
        Ok(())
    }

    /// 감시 모드
    pub fn watch(&self, path: &str) -> Result<(), ServiceError> {
        println!("  감시 모드: {}", path);
        Ok(())
    }
}

impl Default for UtilService {
    fn default() -> Self {
        Self::new()
    }
}

impl Service for UtilService {
    type Input = UtilInput;
    type Output = UtilOutput;

    fn execute(&self, input: Self::Input) -> Result<Self::Output, ServiceError> {
        match input {
            UtilInput::Search { keyword } => {
                self.search(&keyword)?;
                Ok(UtilOutput::Success)
            }
            UtilInput::List { target } => {
                self.list(&target)?;
                Ok(UtilOutput::Success)
            }
            UtilInput::Export { format } => {
                self.export(&format)?;
                Ok(UtilOutput::Success)
            }
            UtilInput::Watch { path } => {
                self.watch(&path)?;
                Ok(UtilOutput::Success)
            }
        }
    }
}

pub enum UtilInput {
    Search { keyword: String },
    List { target: String },
    Export { format: String },
    Watch { path: String },
}

pub enum UtilOutput {
    Success,
}
