pub mod code_indexer;
pub mod config_indexer;
pub mod docs_indexer;
pub mod generic_indexer;
pub mod mapping_indexer;
pub mod spec_indexer;

pub use code_indexer::CodeIndexer;
pub use config_indexer::ConfigIndexer;
pub use docs_indexer::DocsIndexer;
pub use generic_indexer::GenericSourceIndexer;
pub use mapping_indexer::MappingIndexer;
pub use spec_indexer::SpecIndexer;

/// Classify a source path into a functional domain.
///
/// Rules (applied in order, first match wins):
/// - `muse` keyword → "muse"
/// - `sponte` keyword → "sponte"
/// - `copula` or `knowledge-graph` keyword → "copula"
/// - `hada` keyword → "hada"
/// - `fde` keyword → "fde"
/// - `korean-ai-law` / `ai-behavior` / `gido-development` → "constitution"
/// - everything else → "core"
pub fn classify_domain(source: &str, label: &str) -> String {
    let combined = format!("{} {}", source, label).to_lowercase();
    if combined.contains("muse") {
        return "muse".into();
    }
    if combined.contains("sponte") {
        return "sponte".into();
    }
    if combined.contains("copula") || combined.contains("knowledge-graph") {
        return "copula".into();
    }
    if combined.contains("hada") {
        return "hada".into();
    }
    if combined.contains("fde") {
        return "fde".into();
    }
    if combined.contains("korean-ai-law")
        || combined.contains("ai-behavior")
        || combined.contains("gido-development")
    {
        return "constitution".into();
    }
    "core".into()
}
