//! 설치 관련 모듈

pub mod deps;
pub mod embedded;
pub mod platforms;
pub mod submodule;
pub mod tools;
pub mod workflow;

pub use deps::*;
pub use embedded::*;
pub use platforms::*;
pub use submodule::*;
pub use workflow::*;
