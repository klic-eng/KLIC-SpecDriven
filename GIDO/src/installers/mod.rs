//! 설치 관련 모듈

pub mod workflow;
pub mod tools;
pub mod submodule;
pub mod platforms;
pub mod embedded;
pub mod deps;

pub use workflow::*;
pub use tools::*;
pub use submodule::*;
pub use platforms::*;
pub use embedded::*;
pub use deps::*;
