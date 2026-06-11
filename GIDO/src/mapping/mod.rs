// src/mapping/mod.rs
pub mod fuzzy;
pub mod io;
pub mod path;
pub mod scanner;
pub mod types;

pub use io::MappingManager;
pub use path::{normalize_mapping_file_path, resolve_mapping_file_path, safe_mapping_file_path};
pub use scanner::FunctionScanner;
pub use types::{MappingEntry, MappingFile, SpecMapping};
