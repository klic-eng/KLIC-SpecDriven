//! Analysis-related API handlers
//!
//! Organized by domain: constitution, sync, validation, gap, quality, phases

mod constitution;
mod context;
mod gap;
mod phases;
mod quality;
mod sync;
mod validation;

// Re-export all handlers
pub use constitution::constitution_handler;
pub use context::project_context_handler;
pub use gap::{gap_handler, spec_gap_handler};
pub use phases::phases_handler;
pub use quality::quality_handler;
pub use sync::sync_handler;
pub use validation::{spec_validation_handler, validation_handler};

#[cfg(test)]
pub(crate) use sync::extract_spec_requirement_ids_for_test;
