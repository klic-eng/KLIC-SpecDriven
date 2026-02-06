//! WorkflowService - 워크플로우 서비스
//!
//! 워크플로우 시작, 계획, 실행, 상태, 단계 관리 기능을 제공합니다.

use super::service_trait::{Service, ServiceError, ServiceContext};

/// WorkflowService - 워크플로우 비즈니스 로직
pub struct WorkflowService {
    context: ServiceContext,
}

impl WorkflowService {
    pub fn new() -> Self {
        Self {
            context: ServiceContext::new(),
        }
    }

    pub fn with_context(context: ServiceContext) -> Self {
        Self { context }
    }

    /// 워크플로우 시작
    pub fn start(&self) -> Result<(), ServiceError> {
        println!("  워크플로우 시작");
        Ok(())
    }

    /// 계획 수립
    pub fn plan(&self, spec: &str) -> Result<(), ServiceError> {
        println!("  계획 수립: {}", spec);
        Ok(())
    }

    /// 실행
    pub fn execute(&self, spec: &str) -> Result<(), ServiceError> {
        println!("  실행: {}", spec);
        Ok(())
    }

    /// 상태 조회
    pub fn status(&self) -> Result<(), ServiceError> {
        println!("  상태 조회");
        Ok(())
    }

    /// 단계 이동
    pub fn phase(&self, n: u32) -> Result<(), ServiceError> {
        println!("  단계 이동: {}", n);
        Ok(())
    }
}

impl Default for WorkflowService {
    fn default() -> Self {
        Self::new()
    }
}

impl Service for WorkflowService {
    type Input = WorkflowInput;
    type Output = WorkflowOutput;

    fn execute(&self, input: Self::Input) -> Result<Self::Output, ServiceError> {
        match input {
            WorkflowInput::Start => {
                self.start()?;
                Ok(WorkflowOutput::Success)
            }
            WorkflowInput::Plan { spec } => {
                self.plan(&spec)?;
                Ok(WorkflowOutput::Success)
            }
            WorkflowInput::Execute { spec } => {
                self.execute(&spec)?;
                Ok(WorkflowOutput::Success)
            }
            WorkflowInput::Status => {
                self.status()?;
                Ok(WorkflowOutput::Success)
            }
            WorkflowInput::Phase { n } => {
                self.phase(n)?;
                Ok(WorkflowOutput::Success)
            }
        }
    }
}

pub enum WorkflowInput {
    Start,
    Plan { spec: String },
    Execute { spec: String },
    Status,
    Phase { n: u32 },
}

pub enum WorkflowOutput {
    Success,
}
