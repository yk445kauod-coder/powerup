//! Core building blocks for Tricks: manifests, validation, storage, templates,
//! command execution and the Rust trick registry.
//!
//! The crate is deliberately free of terminal concerns so the CLI, the MCP
//! server and Rust programs can share exactly the same behaviour.

pub mod error;
pub mod model;
pub mod paths;
pub mod registry;
pub mod runner;
pub mod store;
pub mod template;
pub mod validate;

pub use error::{Error, Result};
pub use model::{DOC_FILE, InputKind, InputSpec, MANIFEST_FILE, Manifest, RunSpec};
pub use paths::{HOME_ENV, Paths};
pub use registry::{RegisteredTrick, RegistryError};
pub use runner::{InputValues, RunOptions, RunOutcome, resolve_inputs, run_trick};
pub use store::{Discovery, DiscoveryProblem, InstallOutcome, ListedTrick, Scope, Store};
pub use template::{TemplateError, render, split_command};
pub use validate::{
    LoadedTrick, Severity, ValidationIssue, ValidationReport, validate_input_name, validate_name,
    validate_path,
};

/// Implementation details used by the `#[trick]` macro.
///
/// This module is not part of the stable API and may change between releases.
#[doc(hidden)]
pub use registry::private as __private;
