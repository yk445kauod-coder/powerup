//! Capability manifests, discovery, validation and runtime state.

pub mod evidence;
pub mod model;
pub mod run;
pub mod store;
pub mod validate;

pub use evidence::{
    Evidence, EvidenceArtifact, EvidenceCheck, EvidenceStatus, build_evidence, evidence_passes,
    write_change_patch, write_evidence,
};
pub use model::{
    CAPABILITY_DOC_FILE, CAPABILITY_MANIFEST_FILE, CAPABILITY_SCHEMA, CapabilityDomain,
    CapabilityEval, CapabilityManifest, CapabilityPermissions, CapabilityStep, EvalExpectation,
    FilesystemScope, Maturity, OutputKind, OutputSpec, PlaybookSpec, QualityGate, StepMode,
    WorkflowSpec,
};
pub use run::{
    CapabilityOutcome, CapabilityRunOptions, ResumeInput, RunPaths, RunState, RunStatus, StepState,
    StepStatus, create_run, load_state, resume_capability, run_capability, save_state,
};
pub use store::{CapabilityDiscovery, CapabilityProblem, CapabilityStore, LoadedCapability};
pub use validate::{capability_manifest_issues, tool_permission_issues, validate_capability};
