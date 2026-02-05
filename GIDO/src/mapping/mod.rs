// src/mapping/mod.rs
pub mod types;
pub mod io;

pub use types::{SpecMapping, MappingFile, MappingEntry};
pub use io::MappingManager;
