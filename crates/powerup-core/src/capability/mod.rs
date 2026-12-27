//! Capability manifests, discovery, validation and runtime state.

pub mod model;

pub use model::{
    CAPABILITY_DOC_FILE, CAPABILITY_MANIFEST_FILE, CAPABILITY_SCHEMA, CapabilityDomain,
    CapabilityEval, CapabilityManifest, CapabilityPermissions, CapabilityStep, EvalExpectation,
    FilesystemScope, Maturity, OutputKind, OutputSpec, PlaybookSpec, QualityGate, StepMode,
    WorkflowSpec,
};
