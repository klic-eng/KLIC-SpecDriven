//! Legacy Service Layer - 비핵심 호환 계층
//!
//! 이 모듈은 과거 호환을 위한 서비스 인터페이스를 제공합니다.
//! 현재 핵심 실행 경로는 `commands/*` 중심이며, 이 계층은 비핵심으로 유지됩니다.
//!
//! # 아키텍처
//!
//! ```text
//! CLI/Web API → Service Layer → Core Modules (analyzers, compliance, etc.)
//! ```
//!
//! # 서비스 목록
//!
//! - **SpecService**: 스펙 CRUD (생성, 검증, 목록, 상태, 내보내기)
//! - **CodeService**: 코드 생성/검토/수정 (amen, dev, fix)
//! - **CheckService**: 준수 검사 (compliance, quality, security, spec)
//! - **AnalyzeService**: 분석 (gap, impact, sync, diff, mapping, reverse)
//! - **WorkflowService**: 워크플로우 (start, plan, execute, status, phase)
//! - **ProjectService**: 프로젝트 관리 (init, status, domain, change)
//! - **ChoboService**: 초보자용 PDCA (new, next, guide, status, convert, archive)
//! - **ToolsService**: 개발 도구 (web, lsp, ci, hook, skill, template)
//! - **UtilService**: 유틸리티 (search, list, export, watch)
//! - **ReverseService**: 코드→스펙 추출 (scan, extract, create)

mod service_trait;

// Service modules
mod analyze_service;
mod check_service;
mod chobo_service;
mod code_service;
mod project_service;
mod reverse_service;
mod spec_service;
mod tools_service;
mod util_service;
mod workflow_service;

// Public exports
pub use analyze_service::AnalyzeService;
pub use check_service::CheckService;
pub use chobo_service::ChoboService;
pub use code_service::CodeService;
pub use project_service::ProjectService;
pub use reverse_service::ReverseService;
pub use service_trait::{Service, ServiceContext, ServiceError};
pub use spec_service::SpecService;
pub use tools_service::ToolsService;
pub use util_service::UtilService;
pub use workflow_service::WorkflowService;
