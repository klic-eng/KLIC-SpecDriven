// src/mapping/mod.rs
pub mod fuzzy;
pub mod io;
pub mod scanner;
pub mod types;

pub use io::MappingManager;
pub use scanner::FunctionScanner;
pub use types::{MappingEntry, MappingFile, SpecMapping};
