// src/mapping/types.rs
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecMapping {
    pub spec_id: String,
    pub files: Vec<String>,
    pub functions: Vec<String>,
    pub tests: Vec<String>,
    pub quality_rules: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MappingFile {
    #[serde(flatten)]
    pub mappings: HashMap<String, MappingEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MappingEntry {
    pub files: Vec<String>,
    #[serde(default)]
    pub functions: Vec<String>,
    #[serde(default)]
    pub tests: Vec<String>,
    #[serde(default)]
    pub quality_rules: Vec<String>,
}

impl MappingFile {
    pub fn from_toml(content: &str) -> std::result::Result<Self, String> {
        let mapping_file: MappingFile =
            toml::from_str(content).map_err(|e| format!("Failed to parse TOML: {}", e))?;
        Ok(mapping_file)
    }

    pub fn to_spec_mappings(&self) -> Vec<SpecMapping> {
        self.mappings
            .iter()
            .map(|(spec_id, entry)| SpecMapping {
                spec_id: spec_id.clone(),
                files: entry.files.clone(),
                functions: entry.functions.clone(),
                tests: entry.tests.clone(),
                quality_rules: entry.quality_rules.clone(),
            })
            .collect()
    }
}
