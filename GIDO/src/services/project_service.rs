//! ProjectService - 프로젝트 관리 서비스
//!
//! 프로젝트 초기화, 상태 조회, 도메인 관리, 변경 관리 기능을 제공합니다.

use super::service_trait::{Service, ServiceError, ServiceContext};

/// ProjectService - 프로젝트 관리 비즈니스 로직
pub struct ProjectService {
    context: ServiceContext,
}

impl ProjectService {
    pub fn new() -> Self {
        Self {
            context: ServiceContext::new(),
        }
    }

    pub fn with_context(context: ServiceContext) -> Self {
        Self { context }
    }

    /// 프로젝트 초기화
    pub fn init(&self, name: &str) -> Result<(), ServiceError> {
        println!("  프로젝트 초기화: {}", name);
        Ok(())
    }

    /// 프로젝트 상태 조회
    pub fn status(&self) -> Result<(), ServiceError> {
        println!("  프로젝트 상태 조회");
        Ok(())
    }

    /// 도메인 관리
    pub fn domain(&self) -> Result<(), ServiceError> {
        println!("  도메인 관리");
        Ok(())
    }

    /// 변경 관리
    pub fn change(&self) -> Result<(), ServiceError> {
        println!("  변경 관리");
        Ok(())
    }
}

impl Default for ProjectService {
    fn default() -> Self {
        Self::new()
    }
}

impl Service for ProjectService {
    type Input = ProjectInput;
    type Output = ProjectOutput;

    fn execute(&self, input: Self::Input) -> Result<Self::Output, ServiceError> {
        match input {
            ProjectInput::Init { name } => {
                self.init(&name)?;
                Ok(ProjectOutput::Success)
            }
            ProjectInput::Status => {
                self.status()?;
                Ok(ProjectOutput::Success)
            }
            ProjectInput::Domain => {
                self.domain()?;
                Ok(ProjectOutput::Success)
            }
            ProjectInput::Change => {
                self.change()?;
                Ok(ProjectOutput::Success)
            }
        }
    }
}

pub enum ProjectInput {
    Init { name: String },
    Status,
    Domain,
    Change,
}

pub enum ProjectOutput {
    Success,
}
