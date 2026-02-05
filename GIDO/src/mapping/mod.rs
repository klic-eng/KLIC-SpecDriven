// src/mapping/mod.rs
pub mod types;
pub mod io;
pub mod scanner;

pub use types::{SpecMapping, MappingFile, MappingEntry};
pub use io::MappingManager;
pub use scanner::FunctionScanner;
