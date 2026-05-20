//! Change tracking for Sponte experiments

use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum ChangeType {
    Modified,
    Created,
    Deleted,
}

#[derive(Debug, Clone)]
pub struct Change {
    pub file: PathBuf,
    pub change_type: ChangeType,
    pub description: String,
}

impl Change {
    pub fn new(file: PathBuf, change_type: ChangeType, description: String) -> Self {
        Self {
            file,
            change_type,
            description,
        }
    }
}
