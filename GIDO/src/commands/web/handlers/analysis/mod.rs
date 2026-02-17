//! Analysis-related API handlers
//!
//! Organized by domain: constitution, sync, validation, gap, quality, phases

mod constitution;
mod sync;
mod validation;
mod gap;
mod quality;
mod phases;

// Re-export all handlers
pub use constitution::constitution_handler;
pub use sync::sync_handler;
pub use validation::validation_handler;
pub use gap::gap_handler;
pub use quality::quality_handler;
pub use phases::phases_handler;

#[cfg(test)]
pub(crate) use sync::extract_spec_requirement_ids_for_test;
