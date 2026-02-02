//! AI guidance system.
//!
//! Provides functionality to generate guidance documentation files
//! (CLAUDE.md, AGENTS.md) for AI assistants working with the codebase.

pub mod config;
pub mod generator;

pub use config::GuidanceConfig;
pub use generator::{GeneratedFiles, GeneratorOptions, GuidanceFormat, GuidanceGenerator};
