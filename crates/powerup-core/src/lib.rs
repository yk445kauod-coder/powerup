//! Core building blocks for Powerup: manifests, validation, storage, templates,
//! command execution, declarative flows, static plans and the Rust powerup registry.
//!
//! The crate is deliberately free of terminal concerns so the CLI, the MCP
//! server and Rust programs can share exactly the same behaviour.

pub mod blueprint;
pub mod capability;
pub mod catalog;
pub mod condition;
pub mod doc;
pub mod error;
pub mod flow;
pub mod graph;
pub mod model;
pub mod pack;
pub mod paths;
pub mod plan;
pub mod registry;
pub mod remote;
pub mod runner;
pub mod sandbox;
pub mod signing;
pub mod skill;
pub mod store;
pub mod template;
pub mod testing;
pub mod tools;
pub mod validate;
pub mod wasm;

pub use blueprint::{
    Blueprint, BlueprintFile, BlueprintInput, BlueprintLevel, BlueprintReport, BlueprintShape,
    BuildOptions, blueprint_ids, blueprints, build_blueprint, find_blueprint,
};
pub use capability::{
    CAPABILITY_DOC_FILE, CAPABILITY_MANIFEST_FILE, CAPABILITY_SCHEMA, CapabilityDomain,
    CapabilityEval, CapabilityManifest, CapabilityPermissions, CapabilityStep, EvalExpectation,
    FilesystemScope, Maturity, OutputKind, OutputSpec, PlaybookSpec, QualityGate, StepMode,
    WorkflowSpec,
};
pub use capability::{
    CapabilityDiscovery, CapabilityOutcome, CapabilityProblem, CapabilityRunOptions,
    CapabilityStore, Evidence, EvidenceArtifact, EvidenceCheck, EvidenceStatus, LoadedCapability,
    ResumeInput, RunPaths, RunState, RunStatus, StepState, StepStatus, build_evidence,
    capability_manifest_issues, create_run, evidence_passes, load_state, resume_capability,
    run_capability, save_state, tool_permission_issues, validate_capability, write_change_patch,
    write_evidence,
};
pub use catalog::{Catalog, CatalogEntry, CatalogProblem};
pub use doc::{DocError, PowerupDoc, SkillFrontmatter};
pub use error::{Error, Result};
pub use flow::{FlowOutcome, FlowStepOutcome, MAX_FLOW_DEPTH, run_flow};
pub use graph::{GraphEdge, GraphMissing, GraphNode, GraphProblem, PowerupGraph, build_graph};
pub use model::{
    DOC_FILE, FilePermissions, FlowSpec, FlowStep, InputKind, InputSpec, MANIFEST_FILE, Manifest,
    Permissions, PowerupKind, RunSpec, WasmSpec, WorkingDirectory,
};
pub use paths::{HOME_ENV, Paths};
pub use plan::{ExecutionPlan, MAX_PLAN_DEPTH, PlanStep, plan_powerup};
pub use registry::{RegisteredPowerup, RegistryError};
pub use remote::{
    Download, REGISTRY_ENV, RegistryEntry, RegistryIndex, download_pack, fetch_index,
    fetch_signature,
};
pub use runner::{InputValues, RunOptions, RunOutcome, resolve_inputs, run_powerup, run_spec};
pub use sandbox::{SandboxPolicy, backend as sandbox_backend};
pub use signing::{
    SignatureFile, generate_key, read_key, sign_file, signature_path, verify_bytes, verify_file,
};
pub use skill::{SkillExport, SkillImport, export_skill, import_skill};
pub use store::{Discovery, DiscoveryProblem, InstallOutcome, ListedPowerup, Scope, Store};
pub use template::{TemplateError, render, split_command};
pub use testing::{
    TestCase, TestExpectation, TestResult, TestSpec, load_tests, run_test, run_test_with_store,
    run_tests, run_tests_with_store,
};
pub use tools::{
    NewTool, SkillTool, TOOLS_DIR, ToolDiscovery, ToolProblem, create_tool, discover_tools,
    resolve_tool, tools_dir,
};
pub use validate::{
    LoadedPowerup, Severity, ValidationIssue, ValidationReport, manifest_issues,
    validate_input_name, validate_name, validate_path,
};

/// Implementation details used by the `#[powerup]` macro.
///
/// This module is not part of the stable API and may change between releases.
#[doc(hidden)]
pub use registry::private as __private;
