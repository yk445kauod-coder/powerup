# Capability Runtime Foundation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship a working local-capability runtime: validate, list, show, run in an isolated git worktree, pause and resume at agent/human handoffs, and produce an evidence gate result.

**Architecture:** A capability is a directory with `capability.yaml`, `CAPABILITY.md`, and tool powerups under `tools/`. The core loads and validates it, creates a detached git worktree, executes tool steps, persists state after every step, pauses at explicit agent/human handoffs, and finishes with `evidence.json`. The CLI and MCP expose the same store and runtime.

**Tech Stack:** Rust 2024, tokio, serde, serde_yaml, sha2, git CLI, existing Powerup core APIs.

**Spec:** `docs/superpowers/specs/2026-12-25-capability-runtime-design.md`

## Scope

This plan implements the runtime foundation only. It does **not** ship built-in flagship capabilities, signed promotion, the capability compiler, live-agent evaluation, or domain packs. Those are separate plans that build on these interfaces.

The one checked-in example is a small local capability that proves the full loop: tool execution, handoff, resume, evidence, CLI and MCP.

## Global Constraints

- Rust edition `2024`, workspace `rust-version = "1.88"`.
- Do not add new dependencies. Use existing `serde`, `serde_yaml`, `serde_json`, `sha2`, `tempfile`, `tokio`.
- Workspace lints deny `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `dbg_macro`.
- Never panic on user input; return a typed `Error` with a clear message.
- Use `Paths` and `dirs`; never construct `~` manually.
- All user-facing commands support `--json` with stable keys.
- Every command exits non-zero on validation or execution failure.
- No placeholders or TODOs in committed source.

## Review Focus

- A non-git workspace must fail with a clear message and must not create a partial worktree.
- A missing agent artifact or human answer must keep the run `awaiting-*`, never mark it passed.
- A failing tool must fail the run, preserve its stdout/stderr, and never produce passing evidence.
- Capability permissions must reject a tool that requires more network, commands, or write access.
- Malformed manifests (unknown fields, duplicate step IDs, forward `needs`, missing tool, both workflow and playbook) must be rejected before any process starts.
- Artifact paths supplied by an agent must not escape the run directory or worktree.
- Existing `--json`, `NO_COLOR`, and error styling behavior must remain unchanged.

---

### Task 1: Capability manifest types

**Files:**
- Create: `crates/powerup-core/src/capability/mod.rs`
- Create: `crates/powerup-core/src/capability/model.rs`
- Modify: `crates/powerup-core/src/lib.rs`
- Test: `crates/powerup-core/src/capability/model.rs` (unit tests)

**Interfaces:**
- Consumes: `InputSpec` from `powerup_core::model`.
- Produces: `CapabilityManifest`, `CapabilityDomain`, `Maturity`, `CapabilityPermissions`, `FilesystemScope`, `OutputSpec`, `OutputKind`, `QualityGate`, `WorkflowSpec`, `CapabilityStep`, `StepMode`, `PlaybookSpec`, `CapabilityEval`, `EvalExpectation`.
- Produces: `CapabilityManifest::from_yaml_str(&str) -> Result<Self, serde_yaml::Error>` and `to_yaml_string(&self) -> Result<String, serde_yaml::Error>`.

- [ ] **Step 1: Write the failing parser test**

Add to `capability/model.rs`:

```rust
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
schema: 1
id: demo-change
version: 0.1.0
domain: product-engineering
title: Demo Change
description: Prove the runtime.
maturity: experimental
tags: [demo]
inputs:
  - name: task
    type: string
    required: true
outputs:
  - name: change
    type: artifact
    required: true
environment: [git]
permissions:
  filesystem: workspace
  network: false
  commands: [git, echo]
quality:
  rubric: rubric.md
  min_score: 80
  required_evidence: [record]
workflow:
  steps:
    - id: record
      tool: record
      inputs:
        note: "{{task}}"
    - id: verify
      mode: agent
      handoff: implementation
      needs: [record]
evals:
  - id: happy-path
    workspace: evals/happy-path
    expect: awaiting-agent
"#;

    #[test]
    fn parses_a_valid_capability_manifest() {
        let manifest = CapabilityManifest::from_yaml_str(MANIFEST).unwrap();
        assert_eq!(manifest.id, "demo-change");
        assert_eq!(manifest.domain, CapabilityDomain::ProductEngineering);
        assert_eq!(manifest.inputs[0].name, "task");
        assert_eq!(manifest.workflow.as_ref().unwrap().steps[0].tool.as_deref(), Some("record"));
    }

    #[test]
    fn rejects_unknown_fields_and_wrong_schema() {
        assert!(CapabilityManifest::from_yaml_str("schema: 1\nid: x\nnope: true\n").is_err());
        let wrong = MANIFEST.replace("schema: 1", "schema: 2");
        assert!(CapabilityManifest::from_yaml_str(&wrong).is_err());
    }

    #[test]
    fn rejects_both_workflow_and_playbook() {
        let both = MANIFEST.replace("evals:", "playbook:\n  evidence: [notes]\nevals:");
        assert!(CapabilityManifest::from_yaml_str(&both).is_err());
    }

    #[test]
    fn rejects_inconsistent_step_shapes() {
        let tool_without_tool = MANIFEST.replace("      tool: record\n", "");
        assert!(CapabilityManifest::from_yaml_str(&tool_without_tool).is_err());
        let agent_without_handoff = MANIFEST.replace("      handoff: implementation\n", "");
        assert!(CapabilityManifest::from_yaml_str(&agent_without_handoff).is_err());
    }
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test -p powerup-core capability::model::tests --lib`
Expected: FAIL because `capability` module and manifest types do not exist.

- [ ] **Step 3: Implement the manifest types**

In `capability/model.rs`, use `#[serde(deny_unknown_fields)]` on every struct. Implement these exact shapes:

```rust
pub const CAPABILITY_MANIFEST_FILE: &str = "capability.yaml";
pub const CAPABILITY_DOC_FILE: &str = "CAPABILITY.md";
pub const CAPABILITY_SCHEMA: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CapabilityDomain {
    ProductEngineering,
    EngineeringFoundations,
    DataAi,
    Security,
    Design,
    MotionVideo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Maturity {
    #[default]
    Experimental,
    Verified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum FilesystemScope {
    #[default]
    Workspace,
    ReadOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityPermissions {
    #[serde(default)]
    pub network: bool,
    #[serde(default)]
    pub filesystem: FilesystemScope,
    #[serde(default)]
    pub commands: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputKind {
    Artifact,
    Json,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputSpec {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: OutputKind,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QualityGate {
    pub rubric: String,
    pub min_score: u8,
    #[serde(default)]
    pub required_evidence: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum StepMode {
    #[default]
    Tool,
    Agent,
    Human,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityStep {
    pub id: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub mode: StepMode,
    #[serde(default)]
    pub tool: Option<String>,
    #[serde(default)]
    pub handoff: Option<String>,
    #[serde(default)]
    pub inputs: BTreeMap<String, String>,
    #[serde(default)]
    pub needs: Option<Vec<String>>,
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowSpec {
    pub steps: Vec<CapabilityStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaybookSpec {
    #[serde(default)]
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum EvalExpectation {
    #[default]
    Passed,
    Failed,
    AwaitingAgent,
    AwaitingHuman,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityEval {
    pub id: String,
    pub workspace: String,
    #[serde(default)]
    pub expect: EvalExpectation,
    #[serde(default)]
    pub required_checks: Vec<String>,
    #[serde(default)]
    pub required_artifacts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityManifest {
    pub schema: u32,
    pub id: String,
    pub version: String,
    pub domain: CapabilityDomain,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub maturity: Maturity,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub inputs: Vec<InputSpec>,
    #[serde(default)]
    pub outputs: Vec<OutputSpec>,
    #[serde(default)]
    pub environment: Vec<String>,
    #[serde(default)]
    pub permissions: CapabilityPermissions,
    pub quality: QualityGate,
    #[serde(default)]
    pub workflow: Option<WorkflowSpec>,
    #[serde(default)]
    pub playbook: Option<PlaybookSpec>,
    #[serde(default)]
    pub evals: Vec<CapabilityEval>,
}
```

Implement `from_yaml_str` and `to_yaml_string` with `serde_yaml`. Implement `CapabilityManifest::input(&self, name: &str) -> Option<&InputSpec>`.

In `capability/mod.rs` declare `pub mod model;` and re-export the public types. In `lib.rs` add `pub mod capability;` and re-export the same types.

Make parsing enforce these invariants in `from_yaml_str`:

- `schema == CAPABILITY_SCHEMA`, otherwise `serde_yaml::Error` from a custom error using `serde::de::Error::custom`.
- exactly one of `workflow` or `playbook` is present;
- tool steps have `tool` and no `handoff`;
- agent/human steps have `handoff` and no `tool`;
- step IDs are unique;
- every `needs` entry refers to an earlier step;
- `evals` is non-empty.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p powerup-core capability::model::tests --lib`
Expected: PASS (4 tests).

- [ ] **Step 5: Commit**

```bash
git add crates/powerup-core/src/capability crates/powerup-core/src/lib.rs
git commit -m "add capability manifest types"
```

---

### Task 2: Capability paths, loading, and discovery

**Files:**
- Modify: `crates/powerup-core/src/paths.rs`
- Create: `crates/powerup-core/src/capability/store.rs`
- Modify: `crates/powerup-core/src/capability/mod.rs`
- Modify: `crates/powerup-core/src/lib.rs`
- Test: `crates/powerup-core/tests/capability_store.rs`

**Interfaces:**
- Consumes: `Paths`, `InputSpec`.
- Produces: `Paths::user_capabilities_dir() -> PathBuf` and `Paths::local_capabilities_dir() -> PathBuf`.
- Produces: `LoadedCapability { root, manifest, doc }`; `CapabilityProblem { path, error }`; `CapabilityDiscovery { capabilities, problems }`; `CapabilityStore { paths }`.
- Produces: `CapabilityStore::new(Paths)`, `discover()`, `resolve(&str)`, `LoadedCapability::load(&Path)`.
- Produces: `LoadedCapability::root()`, `manifest()`, `doc()`, `id()`, `manifest_path()`, `doc_path()`.

- [ ] **Step 1: Write the failing store test**

Create `crates/powerup-core/tests/capability_store.rs`:

```rust
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

use powerup_core::Paths;
use powerup_core::capability::{CapabilityStore, LoadedCapability};

fn write_capability(root: &Path, id: &str) {
    let dir = root.join("capabilities").join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("capability.yaml"), format!(r#"
schema: 1
id: {id}
version: 0.1.0
domain: engineering-foundations
title: Test Capability
inputs:
  - name: task
    type: string
    required: true
outputs:
  - name: result
    type: text
permissions:
  filesystem: read-only
  network: false
  commands: []
quality:
  rubric: rubric.md
  min_score: 80
  required_evidence: []
playbook:
  evidence: [notes]
evals:
  - id: static
    workspace: evals/static
    expect: passed
"#)).unwrap();
    fs::write(dir.join("CAPABILITY.md"), format!("# {id}\n\nTest.\n")).unwrap();
}

#[test]
fn discovers_local_capabilities_and_resolves_a_path() {
    let temp = tempfile::tempdir().unwrap();
    write_capability(temp.path(), "first");
    write_capability(temp.path(), "second");
    let store = CapabilityStore::new(Paths::new(temp.path().join("home"), temp.path()));

    let discovery = store.discover().unwrap();
    assert_eq!(discovery.capabilities.len(), 2);

    let loaded = store.resolve("first").unwrap();
    assert_eq!(loaded.id(), "first");
    assert_eq!(loaded.manifest().title, "Test Capability");
    assert!(loaded.doc().contains("# first"));
}

#[test]
fn missing_doc_is_a_discovery_problem_not_a_panic() {
    let temp = tempfile::tempdir().unwrap();
    write_capability(temp.path(), "broken");
    fs::remove_file(temp.path().join("capabilities/broken/CAPABILITY.md")).unwrap();
    let store = CapabilityStore::new(Paths::new(temp.path().join("home"), temp.path()));

    let discovery = store.discover().unwrap();
    assert!(discovery.capabilities.is_empty());
    assert_eq!(discovery.problems.len(), 1);
    assert!(store.resolve("broken").is_err());
}

#[test]
fn loads_a_capability_directory_directly() {
    let temp = tempfile::tempdir().unwrap();
    write_capability(temp.path(), "direct");
    let loaded = LoadedCapability::load(&temp.path().join("capabilities/direct")).unwrap();
    assert_eq!(loaded.id(), "direct");
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p powerup-core --test capability_store`
Expected: FAIL because `capability::CapabilityStore` is missing.

- [ ] **Step 3: Implement `Paths` additions and `CapabilityStore`**

Add to `paths.rs`:

```rust
pub fn user_capabilities_dir(&self) -> PathBuf {
    self.base_dir.join("capabilities")
}

pub fn local_capabilities_dir(&self) -> PathBuf {
    self.project_dir.join("capabilities")
}
```

Create `capability/store.rs`:

```rust
#[derive(Debug, Clone)]
pub struct LoadedCapability {
    root: PathBuf,
    manifest: CapabilityManifest,
    doc: String,
}

#[derive(Debug, Clone)]
pub struct CapabilityProblem {
    pub path: PathBuf,
    pub error: Error,
}

#[derive(Debug, Clone, Default)]
pub struct CapabilityDiscovery {
    pub capabilities: Vec<LoadedCapability>,
    pub problems: Vec<CapabilityProblem>,
}

#[derive(Debug, Clone)]
pub struct CapabilityStore {
    paths: Paths,
}

impl LoadedCapability {
    pub fn load(root: &Path) -> Result<Self>;
    pub fn root(&self) -> &Path;
    pub fn manifest(&self) -> &CapabilityManifest;
    pub fn doc(&self) -> &str;
    pub fn id(&self) -> &str;
    pub fn manifest_path(&self) -> PathBuf;
    pub fn doc_path(&self) -> PathBuf;
}

impl CapabilityStore {
    pub fn new(paths: Paths) -> Self;
    pub fn paths(&self) -> &Paths;
    pub fn discover(&self) -> Result<CapabilityDiscovery>;
    pub fn resolve(&self, target: &str) -> Result<LoadedCapability>;
}
```

Rules:

- `LoadedCapability::load` reads `capability.yaml` and `CAPABILITY.md`, parses the
  manifest, and returns a clear `Error` for missing files, YAML errors, and
  malformed docs. It does not run full tool validation yet.
- `discover` scans `local_capabilities_dir()` then `user_capabilities_dir()`.
  Missing directories are not errors. Each direct child directory is loaded; a
  failure becomes a `CapabilityProblem` and does not abort discovery.
- `resolve` accepts an absolute path, a path containing `/` or `\`, a leading
  `.`, a local capability ID, or a user capability ID. It does not use `~`.
- Duplicate IDs across scopes: local wins for `resolve`; both appear in
  `discover` with a warning-style problem entry naming both paths.

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test -p powerup-core --test capability_store`
Expected: PASS (3 tests).

- [ ] **Step 5: Commit**

```bash
git add crates/powerup-core/src/paths.rs crates/powerup-core/src/capability crates/powerup-core/src/lib.rs crates/powerup-core/tests/capability_store.rs
git commit -m "add capability discovery and store"
```

---

### Task 3: Capability validation and tool contracts

**Files:**
- Create: `crates/powerup-core/src/capability/validate.rs`
- Modify: `crates/powerup-core/src/capability/mod.rs`
- Modify: `crates/powerup-core/src/lib.rs`
- Modify: `crates/powerup-core/src/error.rs` only if a new path-scoped error is needed
- Test: `crates/powerup-core/tests/capability_validation.rs`

**Interfaces:**
- Consumes: `LoadedCapability`, `LoadedPowerup`, `ValidationReport`, `ValidationIssue`, `Severity`, `Permissions`.
- Produces: `validate_capability(root: &Path) -> Result<ValidationReport>`.
- Produces: `capability_manifest_issues(manifest: &CapabilityManifest, root: &Path) -> Vec<ValidationIssue>`.
- Produces: `tool_permission_issues(capability: &CapabilityManifest, tool: &Manifest, path: &Path) -> Vec<ValidationIssue>`.

- [ ] **Step 1: Write the failing validation tests**

Create `crates/powerup-core/tests/capability_validation.rs` with a helper that
writes a capability plus a valid tool powerup. Tests:

```rust
#[test]
fn rejects_a_missing_document_and_missing_tool() {
    // capability has workflow step `tool: record`, but tools/record does not exist
    let report = validate_capability(&dir).unwrap();
    assert!(!report.is_valid());
    assert!(report.errors().any(|issue| issue.message.contains("tools/record")));
}

#[test]
fn rejects_a_tool_that_is_a_skill() {
    // tools/record/powerup.yaml has kind: skill
    let report = validate_capability(&dir).unwrap();
    assert!(report.errors().any(|issue| issue.message.contains("must not be a skill")));
}

#[test]
fn rejects_tool_permissions_that_exceed_the_capability() {
    // capability commands: [echo], network: false
    // tool commands: [echo, curl], network: true
    let report = validate_capability(&dir).unwrap();
    assert!(report.errors().any(|issue| issue.message.contains("network")));
    assert!(report.errors().any(|issue| issue.message.contains("curl")));
}

#[test]
fn accepts_a_valid_capability_with_a_tool() {
    // capability commands: [echo], tool commands: [echo]
    let report = validate_capability(&dir).unwrap();
    assert!(report.is_valid(), "{report}");
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p powerup-core --test capability_validation`
Expected: FAIL because `validate_capability` is missing.

- [ ] **Step 3: Implement validation**

Use existing `ValidationIssue::error`/`warning`, `.at(path)`. Checks:

- manifest exists and parses;
- `CAPABILITY.md` exists and has an H1 whose text equals `manifest.id`;
- ID and version are valid (`validate_name`, `semver::Version::parse`);
- `min_score <= 100`;
- `environment` entries are non-empty and contain no `/`, `\`, or whitespace;
- every workflow tool step has `root/tools/<name>/powerup.yaml`;
- tool loads with `LoadedPowerup::load`, is not a skill, and its directory name
  equals its manifest name;
- tool permissions are a subset of the capability ceiling:
  - `tool.permissions.network` must be `false` when capability network is false;
  - every tool command must appear in `capability.permissions.commands`;
  - if capability filesystem is `ReadOnly`, tool file writes must be empty;
- playbook evidence names are non-empty;
- required evidence names refer to a workflow step or a playbook evidence name.

Return a `ValidationReport` even when the manifest is missing: add a single error
and leave `manifest_path`/`doc_path` pointing at the expected paths. Do not panic.

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test -p powerup-core --test capability_validation`
Expected: PASS (4 tests).

- [ ] **Step 5: Commit**

```bash
git add crates/powerup-core/src/capability crates/powerup-core/tests/capability_validation.rs
git commit -m "validate capability manifests and tool contracts"
```

---

### Task 4: Run state, run directories, and isolated worktrees

**Files:**
- Create: `crates/powerup-core/src/capability/run.rs`
- Modify: `crates/powerup-core/src/capability/mod.rs`
- Modify: `crates/powerup-core/src/lib.rs`
- Test: `crates/powerup-core/tests/capability_run_state.rs`

**Interfaces:**
- Produces: `RunStatus`, `StepStatus`, `StepState`, `RunState`, `RunPaths`, `CapabilityRunOptions`.
- Produces: `create_run(capability: &LoadedCapability, options: CapabilityRunOptions) -> Result<(RunPaths, RunState)>`.
- Produces: `load_state(run_dir: &Path) -> Result<(RunPaths, RunState)>`.
- Produces: `save_state(paths: &RunPaths, state: &RunState) -> Result<()>`.

- [ ] **Step 1: Write the failing state/worktree tests**

Create `crates/powerup-core/tests/capability_run_state.rs`:

```rust
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::process::Command;

fn init_repo(root: &std::path::Path) {
    Command::new("git").args(["init", "-q"]).current_dir(root).status().unwrap();
    std::fs::write(root.join("README.md"), "demo\n").unwrap();
    Command::new("git").args(["add", "."]).current_dir(root).status().unwrap();
    Command::new("git")
        .args(["-c", "user.email=test@example.com", "-c", "user.name=Test",
               "commit", "-qm", "init"])
        .current_dir(root).status().unwrap();
}

#[test]
fn creates_a_detached_worktree_and_persists_state() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability_dir(temp.path()); // helper from common/mod.rs
    let options = CapabilityRunOptions {
        inputs: BTreeMap::from([("task".to_owned(), "do it".to_owned())]),
        workspace: temp.path().to_path_buf(),
        isolate: true,
    };
    let (paths, state) = create_run(&capability, options).unwrap();
    assert!(paths.worktree.join("README.md").is_file());
    assert_eq!(state.status, RunStatus::Created);
    assert!(paths.state_path.is_file());
    let (loaded_paths, loaded_state) = load_state(&paths.run_dir).unwrap();
    assert_eq!(loaded_state.run_id, state.run_id);
    assert_eq!(loaded_paths.worktree, paths.worktree);
}

#[test]
fn rejects_a_non_git_workspace() {
    let temp = tempfile::tempdir().unwrap();
    let capability = write_capability_dir(temp.path());
    let options = CapabilityRunOptions {
        inputs: BTreeMap::new(),
        workspace: temp.path().to_path_buf(),
        isolate: true,
    };
    let error = create_run(&capability, options).unwrap_err().to_string();
    assert!(error.contains("git repository"));
}

#[test]
fn in_place_run_records_the_starting_head() {
    // isolate: false; assert state.workspace == state.worktree == temp.path()
    // and state.start_head is 40 hex chars
}
```

Use a shared helper in `crates/powerup-core/tests/common/mod.rs` for the capability
directory so Tasks 2-6 do not duplicate it. Add `write_capability_dir(root)` there.

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p powerup-core --test capability_run_state`
Expected: FAIL because the run types do not exist.

- [ ] **Step 3: Implement state and worktree creation**

Exact shapes:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum RunStatus {
    #[default]
    Created,
    Running,
    AwaitingAgent,
    AwaitingHuman,
    Passed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum StepStatus {
    #[default]
    Pending,
    Running,
    Succeeded,
    Failed,
    AwaitingAgent,
    AwaitingHuman,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StepState {
    pub id: String,
    pub status: StepStatus,
    pub attempts: u32,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub artifacts: Vec<PathBuf>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunState {
    pub run_id: String,
    pub capability_id: String,
    pub capability_version: String,
    pub capability_root: PathBuf,
    pub workspace: PathBuf,
    pub worktree: PathBuf,
    pub start_head: String,
    pub status: RunStatus,
    pub created_at: u64,
    pub updated_at: u64,
    pub inputs: BTreeMap<String, String>,
    pub steps: Vec<StepState>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunPaths {
    pub run_dir: PathBuf,
    pub state_path: PathBuf,
    pub worktree: PathBuf,
    pub evidence_path: PathBuf,
    pub patch_path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct CapabilityRunOptions {
    pub inputs: BTreeMap<String, String>,
    pub workspace: PathBuf,
    pub isolate: bool,
}
```

Implementation rules:

- `run_dir = workspace/.powerup/runs/<run-id>`; `run_id` is
  `run-<unix-nanos>-<pid>`. Do not add a UUID crate.
- `state_path = run_dir/run.json`; `evidence_path = run_dir/evidence.json`;
  `patch_path = run_dir/change.patch`.
- `isolate: true`: run `git -C <workspace> rev-parse HEAD`; if it fails, return a
  clear `Error` containing `"git repository"`; run
  `git -C <workspace> worktree add --detach <run_dir>/workspace <head>`.
- `isolate: false`: `worktree = workspace`; still require a git repository and
  record `start_head`.
- Create `run_dir` before `git worktree add`.
- Write `run.json` with pretty JSON and a trailing newline.
- `load_state` reads `run.json` and reconstructs `RunPaths` from `state.workspace`
  and `state.run_id`.
- Make `run.json` durable by writing to `run.json.tmp` then `fs::rename`.
- Add `run` directory to `.gitignore` by writing
  `<workspace>/.powerup/.gitignore` containing `runs/` if it does not exist.

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test -p powerup-core --test capability_run_state`
Expected: PASS (3 tests).

- [ ] **Step 5: Commit**

```bash
git add crates/powerup-core/src/capability crates/powerup-core/tests
git commit -m "add capability run state and worktree isolation"
```

---

### Task 5: Execute tool steps, handoffs, and resume

**Files:**
- Modify: `crates/powerup-core/src/capability/run.rs`
- Modify: `crates/powerup-core/src/capability/mod.rs`
- Modify: `crates/powerup-core/src/lib.rs`
- Test: `crates/powerup-core/tests/capability_execution.rs`

**Interfaces:**
- Consumes: `run_powerup`, `RunOptions`, `InputValues`, `render`, `create_run`, `save_state`.
- Produces: `CapabilityOutcome { paths, state, evidence_path }`.
- Produces: `run_capability(capability: &LoadedCapability, options: CapabilityRunOptions) -> Result<CapabilityOutcome>`.
- Produces: `ResumeInput { artifacts: Option<PathBuf>, answers: Option<PathBuf>, retry: bool }`.
- Produces: `resume_capability(run_dir: &Path, input: ResumeInput) -> Result<CapabilityOutcome>`.

- [ ] **Step 1: Write the failing execution tests**

Create `crates/powerup-core/tests/capability_execution.rs`:

```rust
#[tokio::test]
async fn runs_a_tool_step_and_captures_output() {
    // capability: one tool step `record` that runs `echo "recorded {{note}}"`
    // task input "test"
    // run_capability -> state.steps[0].status == Succeeded
    // state.steps[0].stdout contains "recorded test"
}

#[tokio::test]
async fn pauses_at_an_agent_handoff() {
    // workflow: tool record, then mode: agent handoff implementation
    // run_capability -> RunStatus::AwaitingAgent
    // handoff.json exists with step id and handoff name
}

#[tokio::test]
async fn resume_with_artifacts_continues_and_completes() {
    // create a temp artifacts dir with impl.txt
    // resume_capability(run_dir, ResumeInput { artifacts: Some(dir), .. })
    // status becomes passed; artifact is copied under run_dir/artifacts
    // and recorded in step state
}

#[tokio::test]
async fn refuses_a_failing_tool_and_keeps_its_stderr() {
    // tool command exits 7
    // run_capability -> RunStatus::Failed
    // step error contains "exited with 7", stderr is preserved
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p powerup-core --test capability_execution`
Expected: FAIL because `run_capability` is missing.

- [ ] **Step 3: Implement the runner**

Rules:

- Resolve capability inputs with `resolve_inputs(capability.manifest(), &options.inputs)`.
- Initialize a `StepState` for every workflow step as `Pending`.
- Execute steps in declaration order. Validate earlier `needs` are `Succeeded`
  before starting a step; if not, return `Error` with a clear message.
- For `StepMode::Tool`:
  - resolve `tools/<tool>` with `LoadedPowerup::load`;
  - render every entry in `step.inputs` with `powerup_core::template::render`
    against the accumulated `InputValues`;
  - run `run_powerup(&tool, RunOptions { inputs: rendered, capture: true,
    cwd: Some(worktree.clone()), sandbox: false })`;
  - on success, record stdout/stderr/exit code and insert
    `steps.<id>.stdout`, `steps.<id>.stderr`, `steps.<id>.exit_code` into the
    values map;
  - on failure, set `StepStatus::Failed`, `state.status = RunStatus::Failed`,
    write state, and return `CapabilityOutcome` (do not return `Err` for a tool
    exit failure; an execution failure is a run outcome).
- For `StepMode::Agent`:
  - write `run_dir/handoff.json` with `{ "kind": "agent", "step": id,
    "handoff": name, "needs": [...] }`;
  - set step `AwaitingAgent`, run `AwaitingAgent`, save state, return.
- For `StepMode::Human`:
  - write `run_dir/questions.json` with `{ "kind": "human", "step": id,
    "handoff": name }`;
  - set step `AwaitingHuman`, run `AwaitingHuman`, save state, return.
- If every step succeeds, set run `Running` and leave final evidence to Task 6.
  Task 6 will replace this last transition with `finalize_run`.
- `resume_capability` loads state, finds the first `AwaitingAgent` or
  `AwaitingHuman` step, and:
  - agent + `artifacts: Some(dir)`: copy each regular file from `dir` into
    `run_dir/artifacts/<step-id>/`, reject symlinks and paths outside `dir`,
    record the copied paths, mark step `Succeeded`, continue;
  - agent without artifacts: return `Error` `"agent handoff `<id>` needs --artifacts"`;
  - human + `answers: Some(file)`: copy the file to
    `run_dir/answers/<step-id>.json`, validate it is a JSON object, mark step
    `Succeeded`, continue;
  - human without answers: return `Error` `"human handoff `<id>` needs --answer"`;
  - `retry: false` never re-runs a failed step; `retry: true` re-runs it only if
    its failure is marked retryable (for now, tool exit failures are not
    retryable; return a clear error).

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p powerup-core --test capability_execution`
Expected: PASS (4 tests).

- [ ] **Step 5: Commit**

```bash
git add crates/powerup-core/src/capability crates/powerup-core/tests/capability_execution.rs
git commit -m "execute capability steps and resume handoffs"
```

---

### Task 6: Evidence gate and change patch

**Files:**
- Create: `crates/powerup-core/src/capability/evidence.rs`
- Modify: `crates/powerup-core/src/capability/run.rs`
- Modify: `crates/powerup-core/src/capability/mod.rs`
- Modify: `crates/powerup-core/src/lib.rs`
- Test: `crates/powerup-core/tests/capability_evidence.rs`

**Interfaces:**
- Consumes: `sha2::Sha256`, `RunState`, `RunPaths`, `CapabilityManifest`.
- Produces: `EvidenceStatus`, `EvidenceCheck`, `EvidenceArtifact`, `Evidence`.
- Produces: `build_evidence(capability: &LoadedCapability, paths: &RunPaths, state: &RunState) -> Result<Evidence>`.
- Produces: `write_evidence(paths: &RunPaths, evidence: &Evidence) -> Result<()>`.
- Produces: `write_change_patch(paths: &RunPaths, worktree: &Path) -> Result<PathBuf>`.
- Produces: `evidence_passes(manifest: &CapabilityManifest, evidence: &Evidence) -> bool`.

- [ ] **Step 1: Write the failing evidence tests**

Create `crates/powerup-core/tests/capability_evidence.rs`:

```rust
#[test]
fn missing_required_step_fails_evidence() {
    // quality.required_evidence = ["record", "verify"]
    // state has only record Succeeded
    // evidence.status == Failed, score < 100
}

#[test]
fn successful_required_steps_and_patch_hash_pass() {
    // state has both steps Succeeded
    // write a file into the worktree and produce change.patch
    // evidence.status == Passed, artifact sha256 is 64 lowercase hex chars
}

#[test]
fn a_failed_step_fails_evidence() {
    // state has a Failed step named in required_evidence
    // evidence.status == Failed
}

#[test]
fn writes_evidence_json_with_required_keys() {
    // write_evidence then parse JSON
    // keys: capability, version, run_id, status, score, definition_of_done,
    // checks, artifacts, risks, human_questions
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p powerup-core --test capability_evidence`
Expected: FAIL because evidence types are missing.

- [ ] **Step 3: Implement evidence**

Exact shapes:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceStatus { Passed, Failed, Pending }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceCheck {
    pub name: String,
    pub status: EvidenceStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceArtifact {
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub capability: String,
    pub version: String,
    pub run_id: String,
    pub status: EvidenceStatus,
    pub score: u8,
    pub definition_of_done: Vec<String>,
    pub checks: Vec<EvidenceCheck>,
    pub artifacts: Vec<EvidenceArtifact>,
    pub risks: Vec<String>,
    pub human_questions: Vec<String>,
}
```

Implementation:

- required evidence names are step IDs; a missing or non-`Succeeded` step is a
  failed check;
- score = passed required / total required * 100, rounded down; total 0 => 100;
- `write_change_patch` runs `git -C <worktree> add -N .` then
  `git -C <worktree> diff --binary`; writes stdout to `change.patch`; an empty
  diff is allowed;
- hash `change.patch` with SHA-256, lower-case hex;
- evidence status is `Passed` only when all checks pass and score >=
  `manifest.quality.min_score`;
- `risks` includes `"No deployment or staging check was performed."`;
- `human_questions` is empty unless a handoff is unresolved, in which case
  evidence status is `Pending`;
- `write_evidence` writes pretty JSON + newline atomically.

Modify `run_capability` and `resume_capability`: when all steps succeed, call
`write_change_patch`, `build_evidence`, `write_evidence`, set run status
`Passed`/`Failed`, save state, and return the evidence path.

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test -p powerup-core --test capability_evidence`
Expected: PASS (4 tests).

- [ ] **Step 5: Commit**

```bash
git add crates/powerup-core/src/capability crates/powerup-core/tests/capability_evidence.rs
git commit -m "add capability evidence gate"
```

---

### Task 7: CLI capability commands

**Files:**
- Create: `crates/powerup-cli/src/commands/capability.rs`
- Modify: `crates/powerup-cli/src/cli.rs`
- Modify: `crates/powerup-cli/src/app.rs`
- Modify: `crates/powerup-cli/src/commands/mod.rs`
- Test: `crates/powerup-cli/tests/cli.rs` (append tests)

**Interfaces:**
- Consumes: `CapabilityStore`, `CapabilityRunOptions`, `run_capability`, `resume_capability`, `ResumeInput`, `validate_capability`.
- Produces: `CapabilityCommand` with `List`, `Show`, `Validate`, `Run`, `Resume`.
- Produces: `commands::capability::run(command, printer, json_output) -> anyhow::Result<u8>`.

- [ ] **Step 1: Write the failing CLI tests**

Add to `crates/powerup-cli/tests/cli.rs`:

```rust
#[test]
fn capability_list_show_and_validate_work() {
    // create a valid capability under sandbox.project()/capabilities/demo
    // `powerup capability list` contains "demo"
    // `powerup capability show demo` contains title and CAPABILITY.md body
    // `powerup capability validate demo` succeeds
}

#[test]
fn capability_run_and_resume_round_trip() {
    // init git repo in sandbox.project()
    // capability has one tool step and one agent handoff
    // `powerup --json capability run demo --input task=test`
    // parse stdout: status == "awaiting-agent", runId present
    // create artifacts dir with impl.txt
    // `powerup --json capability resume <runId> --artifacts <dir>`
    // status == "passed", evidencePath exists
}

#[test]
fn capability_validate_reports_errors_with_nonzero_exit() {
    // missing CAPABILITY.md
    // command exits 1 and stderr contains "CAPABILITY.md"
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p powerup-cli --test cli capability_`
Expected: FAIL because the subcommand is unknown.

- [ ] **Step 3: Implement the CLI**

Add to `cli.rs`:

```rust
Capability { command: CapabilityCommand },

#[derive(Debug, Subcommand)]
pub enum CapabilityCommand {
    List,
    Show { name: String },
    Validate { path: Option<PathBuf> },
    Run {
        name: String,
        #[arg(short = 'i', long = "input", action = clap::ArgAction::Append)]
        input: Vec<String>,
        #[arg(long)]
        workspace: Option<PathBuf>,
        #[arg(long)]
        in_place: bool,
    },
    Resume {
        run: PathBuf,
        #[arg(long)]
        artifacts: Option<PathBuf>,
        #[arg(long)]
        answer: Option<PathBuf>,
        #[arg(long)]
        retry: bool,
    },
}
```

`commands/capability.rs` rules:

- `list`: `CapabilityStore::discover`; human output shows ID, domain, title,
  maturity, and problems; JSON:
  `{ "capabilities": [...], "problems": [...], "count": n }`.
- `show`: prints manifest fields, inputs, outputs, workflow steps, and the full
  `CAPABILITY.md`; JSON includes `manifest` and `doc`.
- `validate`: `validate_capability`; print report; exit 1 on errors.
- `run`: parse `--input` with `util::parse_inputs`; workspace defaults to
  `Paths::discover()?.project_dir()`; `isolate = !in_place`; call
  `run_capability`; print status and handoff path; JSON includes run id, status,
  worktree, evidence path, patch path and step summaries.
- `resume`: call `resume_capability`; same output shape.
- Register module in `commands/mod.rs`, dispatch in `app.rs`, and add
  `capability` to the `--json` allowlist string.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p powerup-cli --test cli capability_`
Expected: PASS (3 tests).

- [ ] **Step 5: Commit**

```bash
git add crates/powerup-cli/src crates/powerup-cli/tests/cli.rs
git commit -m "add capability CLI commands"
```

---

### Task 8: MCP capability actions

**Files:**
- Modify: `crates/powerup-mcp/src/server.rs`
- Modify: `crates/powerup-mcp/tests/protocol.rs`
- Modify: `crates/powerup-cli/tests/mcp.rs` if an end-to-end stdio test is useful

**Interfaces:**
- Consumes: `CapabilityStore`, `run_capability`, `resume_capability`, `validate_capability`.
- Produces: management actions `list-capabilities`, `show-capability`,
  `validate-capability`, `run-capability`, `resume-capability`.
- Produces: JSON payloads using the same keys as the CLI.

- [ ] **Step 1: Write the failing MCP test**

Add a `#[tokio::test]` to `crates/powerup-mcp/tests/protocol.rs`:

```rust
#[tokio::test]
async fn lists_shows_and_runs_capabilities() {
    // sandbox.project()/capabilities/demo with one tool + agent handoff
    // init git repo in sandbox.project()
    // tools/list contains "powerup" with the new action enum values
    // tools/call list-capabilities -> count == 1
    // tools/call show-capability "demo" -> id == "demo"
    // tools/call run-capability -> status == "awaiting-agent"
    // tools/call resume-capability with artifacts -> status == "passed"
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p powerup-mcp --test protocol lists_shows_and_runs_capabilities`
Expected: FAIL because the action is unknown.

- [ ] **Step 3: Implement MCP actions**

Add the five strings to the descriptor enum, the missing-action message, and the
unknown-action message. Add `tool_payload` arms:

- `list-capabilities`: optional `domain` filter; return
  `{ "count", "capabilities", "problems" }`.
- `show-capability`: required `capability`; return `{ "manifest", "doc", "root" }`.
- `validate-capability`: required `capability`; return validation report payload.
- `run-capability`: required `name`, optional `inputs`, `workspace`, `inPlace`;
  return run outcome payload.
- `resume-capability`: required `run`, optional `artifacts`, `answer`, `retry`;
  return run outcome payload.

Use `self.paths` to build `CapabilityStore`. Do not call `unwrap`/`expect` on
input. Mark execution failures with `isError: true`.

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test -p powerup-mcp --test protocol lists_shows_and_runs_capabilities`
Expected: PASS.

- [ ] **Step 5: Commit**

```bash
git add crates/powerup-mcp/src/server.rs crates/powerup-mcp/tests/protocol.rs crates/powerup-cli/tests/mcp.rs
git commit -m "expose capability runtime over MCP"
```

---

### Task 9: Checked-in example, docs, and end-to-end proof

**Files:**
- Create: `examples/capability-demo/capability.yaml`
- Create: `examples/capability-demo/CAPABILITY.md`
- Create: `examples/capability-demo/rubric.md`
- Create: `examples/capability-demo/tools/record/powerup.yaml`
- Create: `examples/capability-demo/tools/record/POWERUP.md`
- Create: `examples/capability-demo/evals/awaiting-agent/README.md`
- Modify: `README.md`
- Modify: `CHANGELOG.md`
- Modify: `examples/README.md`
- Test: `crates/powerup-cli/tests/cli.rs` checked-in example test

**Interfaces:**
- Consumes: all runtime interfaces from Tasks 1-8.
- Produces: a runnable local capability with a tool step and an agent handoff.

- [ ] **Step 1: Write the failing checked-in example test**

Add to `crates/powerup-cli/tests/cli.rs`:

```rust
#[test]
fn checked_in_capability_demo_validates_runs_and_resumes() {
    // copy examples/capability-demo into a temp project under capabilities/
    // init git repo in temp project
    // `powerup capability validate capabilities/capability-demo` succeeds
    // `powerup --json capability run capabilities/capability-demo --input task=proof`
    // status == awaiting-agent
    // resume with an artifacts dir
    // status == passed; evidence.json contains the record check
}
```

- [ ] **Step 2: Run it to verify it fails**

Run: `cargo test -p powerup-cli --test cli checked_in_capability_demo_validates_runs_and_resumes`
Expected: FAIL because the example does not exist.

- [ ] **Step 3: Add the example and docs**

Create `capability.yaml`:

```yaml
schema: 1
id: capability-demo
version: 0.1.0
domain: engineering-foundations
title: Capability Demo
description: Prove tool execution, handoff, resume and evidence.
maturity: experimental
tags: [demo, runtime]
inputs:
  - name: task
    type: string
    required: true
outputs:
  - name: change
    type: artifact
    required: true
environment: [git, echo]
permissions:
  filesystem: workspace
  network: false
  commands: [echo]
quality:
  rubric: rubric.md
  min_score: 80
  required_evidence: [record, implement]
workflow:
  steps:
    - id: record
      description: Record the requested task.
      tool: record
      inputs:
        note: "{{task}}"
    - id: implement
      mode: agent
      handoff: implementation
      needs: [record]
evals:
  - id: awaiting-agent
    workspace: evals/awaiting-agent
    expect: awaiting-agent
```

Create a tool, `tools/record/powerup.yaml`:

```yaml
name: record
version: 0.1.0
description: Record a note.
kind: executable
inputs:
  - name: note
    type: string
    required: true
run:
  command: "echo recorded {{note}}"
```

`POWERUP.md` starts with `# record`. `CAPABILITY.md` starts with
`# capability-demo` and explains the handoff. `rubric.md` contains the five
criteria from the design. `evals/awaiting-agent/README.md` explains that recorded-trace evals are
a later plan.

Update README with a `Capability runtime` section containing the commands:

```sh
powerup capability list
powerup capability show capability-demo
powerup capability validate examples/capability-demo
powerup capability run examples/capability-demo --input task="add passkeys"
```

Update CHANGELOG with version 0.18.0 and the runtime foundation. Update
`examples/README.md` with the example row.

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test -p powerup-cli --test cli checked_in_capability_demo_validates_runs_and_resumes`
Expected: PASS.

- [ ] **Step 5: Run the complete verification**

```bash
cargo fmt --all
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Expected: all tests pass, clippy clean.

- [ ] **Step 6: Commit**

```bash
git add examples/capability-demo README.md CHANGELOG.md examples/README.md crates/powerup-cli/tests/cli.rs
git commit -m "add capability runtime example and docs"
```

---

## Self-Review

**Spec coverage for this foundation plan:**

- manifest, environment, permissions, quality, workflow/playbook, evals: Task 1
- discovery and local/user catalogs: Task 2
- validation and tool permission ceiling: Task 3
- isolated worktree and state: Task 4
- tool execution, agent/human handoff, resume: Task 5
- evidence gate and patch: Task 6
- CLI: Task 7
- MCP: Task 8
- example and docs: Task 9

**Deferred to separate plans:**

- built-in flagship capabilities and six domain packs
- signed promotion and `verified` attestation
- `capability eval` and recorded traces
- capability compiler (`author`/`promote`)
- live-agent benchmarks, hidden checks, and the CI environment image

**Review Focus tests are owned by:**

- non-git workspace: Task 4
- missing artifact/answer: Task 5
- failing tool: Task 5
- permission superset: Task 3
- malformed manifest: Tasks 1 and 3
- unsafe artifact paths: Task 5
- existing JSON/NO_COLOR behavior: Task 7 and full CLI suite
