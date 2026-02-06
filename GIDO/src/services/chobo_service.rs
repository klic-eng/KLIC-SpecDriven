//! ChoboService - 초보자용 PDCA 서비스
//!
//! 간소화된 스펙 생성, 다음 단계 안내, 가이드, 상태, 변환, 아카이빙 기능을 제공합니다.

use super::service_trait::{Service, ServiceError, ServiceContext};

/// ChoboService - 초보자용 PDCA 비즈니스 로직
pub struct ChoboService {
    context: ServiceContext,
}

impl ChoboService {
    pub fn new() -> Self {
        Self {
            context: ServiceContext::new(),
        }
    }

    pub fn with_context(context: ServiceContext) -> Self {
        Self { context }
    }

    /// 새 Chobo 스펙 생성
    pub fn create(&self, name: &str) -> Result<(), ServiceError> {
        println!("  새 Chobo 스펙 생성: {}", name);
        Ok(())
    }

    /// 다음 단계 안내
    pub fn next(&self, name: &str) -> Result<(), ServiceError> {
        println!("  다음 단계 안내: {}", name);
        Ok(())
    }

    /// 가이드 실행
    pub fn guide(&self) -> Result<(), ServiceError> {
        println!("  Chobo PDCA 가이드");
        Ok(())
    }

    /// 상태 조회
    pub fn status(&self, name: &str) -> Result<(), ServiceError> {
        println!("  상태 조회: {}", name);
        Ok(())
    }

    /// 변환 (Chobo → GIDO)
    pub fn convert(&self, name: &str) -> Result<(), ServiceError> {
        println!("  변환: {}", name);
        Ok(())
    }

    /// 아카이빙
    pub fn archive(&self, name: &str) -> Result<(), ServiceError> {
        println!("  아카이빙: {}", name);
        Ok(())
    }
}

impl Default for ChoboService {
    fn default() -> Self {
        Self::new()
    }
}

impl Service for ChoboService {
    type Input = ChoboInput;
    type Output = ChoboOutput;

    fn execute(&self, input: Self::Input) -> Result<Self::Output, ServiceError> {
        match input {
            ChoboInput::New { name } => {
                self.create(&name)?;
                Ok(ChoboOutput::Success)
            }
            ChoboInput::Next { name } => {
                self.next(&name)?;
                Ok(ChoboOutput::Success)
            }
            ChoboInput::Guide => {
                self.guide()?;
                Ok(ChoboOutput::Success)
            }
            ChoboInput::Status { name } => {
                self.status(&name)?;
                Ok(ChoboOutput::Success)
            }
            ChoboInput::Convert { name } => {
                self.convert(&name)?;
                Ok(ChoboOutput::Success)
            }
            ChoboInput::Archive { name } => {
                self.archive(&name)?;
                Ok(ChoboOutput::Success)
            }
        }
    }
}

pub enum ChoboInput {
    New { name: String },
    Next { name: String },
    Guide,
    Status { name: String },
    Convert { name: String },
    Archive { name: String },
}

pub enum ChoboOutput {
    Success,
}
