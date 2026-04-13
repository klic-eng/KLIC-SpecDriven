//! 웹 API 핸들러 모듈
//!
//! 모든 REST API 핸들러를 하위 모듈로 구성

pub mod amen;
pub mod analysis;
pub mod assistant;
pub mod change;
pub mod code_deps;
pub mod copula;
pub mod domain;
pub mod export;
pub mod fde;
pub mod hada;
pub mod llm;
pub mod mapping;
pub mod muse;
pub mod plan;
pub mod quality;
pub mod quality_gate;
pub mod quality_trends;
pub mod service_status;
pub mod spec;
pub mod spec_quality;
pub mod steering;
// pub mod autofix;  // TODO: 빌드 오류 수정 필요

pub use amen::*;
pub use analysis::*;
pub use assistant::*;
pub use change::*;
pub use code_deps::*;
pub use copula::*;
pub use domain::*;
pub use export::*;
pub use fde::*;
pub use hada::*;
pub use llm::*;
pub use mapping::*;
pub use muse::*;
pub use plan::*;
pub use quality::*;
pub use quality_gate::*;
pub use quality_trends::*;
pub use service_status::*;
pub use spec::*;
pub use spec_quality::*;
pub use steering::*;
// pub use autofix::*;
