//! Core building blocks for Powerup: manifests, validation, storage, templates,
//! command execution and the Rust powerup registry.
//!
//! The crate is deliberately free of terminal concerns so the CLI, the MCP
//! server and Rust programs can share exactly the same behaviour.

pub mod doc;
pub mod error;
pub mod model;
pub mod pack;
pub mod paths;
pub mod registry;
pub mod runner;
pub mod skill;
pub mod store;
pub mod template;
pub mod validate;

pub use doc::{DocError, PowerupDoc, SkillFrontmatter};
pub use error::{Error, Result};
pub use model::{DOC_FILE, InputKind, InputSpec, MANIFEST_FILE, Manifest, PowerupKind, RunSpec};
pub use paths::{HOME_ENV, Paths};
pub use registry::{RegisteredPowerup, RegistryError};
pub use runner::{InputValues, RunOptions, RunOutcome, resolve_inputs, run_powerup};
pub use skill::{SkillExport, SkillImport, export_skill, import_skill};
pub use store::{Discovery, DiscoveryProblem, InstallOutcome, ListedPowerup, Scope, Store};
pub use template::{TemplateError, render, split_command};
pub use validate::{
    LoadedPowerup, Severity, ValidationIssue, ValidationReport, manifest_issues,
    validate_input_name, validate_name, validate_path,
};

/// Implementation details used by the `#[powerup]` macro.
///
/// This module is not part of the stable API and may change between releases.
#[doc(hidden)]
pub use registry::private as __private;
