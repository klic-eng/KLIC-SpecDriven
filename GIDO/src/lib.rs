//! GIDO Library Crate
//!
//! This library exposes GIDO's core functionality for testing and reuse.
//!
//! Architecture: Hybrid crate (lib + bin)
//! - lib.rs: Defines and exports all modules
//! - main.rs: Imports from `use gido::*` and implements CLI
//!
//! Modules will be added incrementally:
//! - Task 1.1: pub mod mapping;
//! - Task 2.1: pub mod code_quality;
//!
//! Note: main.rs already has `mod` declarations for commands, analyzers, etc.
//! We do NOT duplicate those here. This lib.rs is for NEW modules only.
