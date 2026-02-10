//! 웹 API 핸들러 모듈
//!
//! 모든 REST API 핸들러를 하위 모듈로 구성

pub mod spec;
pub mod analysis;
pub mod export;
pub mod plan;
pub mod amen;
pub mod llm;
pub mod code_deps;
pub mod assistant;
pub mod domain;
pub mod change;
pub mod mapping;
pub mod quality;
pub mod quality_gate;
pub mod spec_quality;
pub mod service_status;
pub mod quality_trends;
pub mod hada;
pub mod muse;
pub mod steering;
// pub mod autofix;  // TODO: 빌드 오류 수정 필요

pub use spec::*;
pub use analysis::*;
pub use export::*;
pub use plan::*;
pub use amen::*;
pub use llm::*;
pub use code_deps::*;
pub use assistant::*;
pub use domain::*;
pub use change::*;
pub use mapping::*;
pub use quality::*;
pub use quality_gate::*;
pub use spec_quality::*;
pub use service_status::*;
pub use quality_trends::*;
pub use hada::*;
pub use muse::*;
pub use steering::*;
// pub use autofix::*;
