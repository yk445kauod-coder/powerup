use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::capability::model::CapabilityManifest;
use crate::capability::store::LoadedCapability;
use crate::error::{Error, Result};
use crate::model::value_to_string;
use crate::runner::{InputValues, RunOptions, run_powerup};
use crate::template::render_value;
use crate::validate::Severity;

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
    #[serde(default)]
    pub answers: BTreeMap<String, String>,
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

pub fn create_run(
    capability: &LoadedCapability,
    options: CapabilityRunOptions,
) -> Result<(RunPaths, RunState)> {
    let workspace = canonicalize(&options.workspace)?;
    let capability_root = canonicalize(capability.root())?;
    let start_head = git_stdout(&workspace, &["rev-parse", "HEAD"])?;
    let run_id = format!(
        "run-{}-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| Error::CapabilityRun {
                message: format!("system clock error: {error}"),
            })?
            .as_nanos(),
        std::process::id()
    );
    let run_dir = workspace.join(".powerup").join("runs").join(&run_id);
    fs::create_dir_all(&run_dir).map_err(|source| Error::CreateDir {
        path: run_dir.clone(),
        source,
    })?;
    let ignore_path = workspace.join(".powerup").join(".gitignore");
    if !ignore_path.exists() {
        fs::write(&ignore_path, "runs/\n").map_err(|source| Error::Write {
            path: ignore_path,
            source,
        })?;
    }

    let worktree = if options.isolate {
        let worktree = run_dir.join("workspace");
        let worktree_text = worktree.to_string_lossy();
        let output = Command::new("git")
            .arg("-C")
            .arg(&workspace)
            .args(["worktree", "add", "--detach", &worktree_text, &start_head])
            .output()
            .map_err(|source| Error::Spawn {
                program: "git".to_owned(),
                source,
            })?;
        if !output.status.success() {
            let _ = fs::remove_dir_all(&run_dir);
            return Err(Error::CapabilityRun {
                message: format!(
                    "could not create a git worktree: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            });
        }
        worktree
    } else {
        workspace.clone()
    };

    let paths = RunPaths {
        run_dir: run_dir.clone(),
        state_path: run_dir.join("run.json"),
        worktree: worktree.clone(),
        evidence_path: run_dir.join("evidence.json"),
        patch_path: run_dir.join("change.patch"),
    };
    let inputs = resolve_capability_inputs(capability, &options.inputs)?;
    let now = now_secs()?;
    let state = RunState {
        run_id,
        capability_id: capability.id().to_owned(),
        capability_version: capability.manifest().version.clone(),
        capability_root,
        workspace,
        worktree,
        start_head,
        status: RunStatus::Created,
        created_at: now,
        updated_at: now,
        inputs,
        steps: initial_steps(capability.manifest()),
    };
    save_state(&paths, &state)?;
    Ok((paths, state))
}

pub fn load_state(run_dir: &Path) -> Result<(RunPaths, RunState)> {
    let state_path = run_dir.join("run.json");
    let text = fs::read_to_string(&state_path).map_err(|source| Error::Read {
        path: state_path.clone(),
        source,
    })?;
    let state: RunState = serde_json::from_str(&text).map_err(|error| Error::CapabilityRun {
        message: format!("invalid run state `{}`: {error}", state_path.display()),
    })?;
    let paths = RunPaths {
        run_dir: run_dir.to_path_buf(),
        state_path,
        worktree: state.worktree.clone(),
        evidence_path: run_dir.join("evidence.json"),
        patch_path: run_dir.join("change.patch"),
    };
    Ok((paths, state))
}

pub fn save_state(paths: &RunPaths, state: &RunState) -> Result<()> {
    let text = serde_json::to_string_pretty(state).map_err(|error| Error::CapabilityRun {
        message: format!("could not serialize run state: {error}"),
    })?;
    let temporary = paths.state_path.with_extension("json.tmp");
    fs::write(&temporary, format!("{text}\n")).map_err(|source| Error::Write {
        path: temporary.clone(),
        source,
    })?;
    fs::rename(&temporary, &paths.state_path).map_err(|source| Error::Write {
        path: paths.state_path.clone(),
        source,
    })
}

fn initial_steps(manifest: &CapabilityManifest) -> Vec<StepState> {
    manifest
        .workflow
        .as_ref()
        .map(|workflow| {
            workflow
                .steps
                .iter()
                .map(|step| StepState {
                    id: step.id.clone(),
                    status: StepStatus::Pending,
                    attempts: 0,
                    exit_code: None,
                    stdout: String::new(),
                    stderr: String::new(),
                    artifacts: Vec::new(),
                    error: None,
                    answers: BTreeMap::new(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn git_stdout(workspace: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(workspace)
        .args(args)
        .output()
        .map_err(|source| Error::Spawn {
            program: "git".to_owned(),
            source,
        })?;
    if !output.status.success() {
        return Err(Error::CapabilityRun {
            message: format!(
                "workspace `{}` is not a git repository: {}",
                workspace.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn now_secs() -> Result<u64> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|error| Error::CapabilityRun {
            message: format!("system clock error: {error}"),
        })
}

pub fn add_step_stdout(state: &mut RunState, step_id: &str, stdout: &str) {
    if let Some(step) = state.steps.iter_mut().find(|step| step.id == step_id) {
        step.stdout.push_str(stdout);
    }
}

pub fn step_mut<'a>(state: &'a mut RunState, step_id: &str) -> Option<&'a mut StepState> {
    state.steps.iter_mut().find(|step| step.id == step_id)
}

pub fn step<'a>(state: &'a RunState, step_id: &str) -> Option<&'a StepState> {
    state.steps.iter().find(|step| step.id == step_id)
}

#[derive(Debug, Clone)]
pub struct CapabilityOutcome {
    pub paths: RunPaths,
    pub state: RunState,
    pub evidence_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct ResumeInput {
    pub artifacts: Option<PathBuf>,
    pub answers: Option<PathBuf>,
    pub retry: bool,
}

pub async fn run_capability(
    capability: &LoadedCapability,
    options: CapabilityRunOptions,
) -> Result<CapabilityOutcome> {
    let (paths, mut state) = create_run(capability, options)?;
    if capability.manifest().workflow.is_none() {
        return Err(Error::CapabilityRun {
            message: "this capability has a playbook but no workflow; run it with an agent using CAPABILITY.md"
                .to_owned(),
        });
    }
    if let Err(error) = execute_workflow(capability, &paths, &mut state, 0).await {
        state.status = RunStatus::Failed;
        save_state(&paths, &state)?;
        return Err(error);
    }
    let evidence_path = finalize_run(capability, &paths, &mut state)?;
    Ok(CapabilityOutcome {
        paths,
        state,
        evidence_path,
    })
}

pub async fn resume_capability(run_dir: &Path, input: ResumeInput) -> Result<CapabilityOutcome> {
    let (paths, mut state) = load_state(run_dir)?;
    let capability = LoadedCapability::load(&state.capability_root)?;
    ensure_workflow_matches(&capability, &state)?;
    let mut start = None;
    if input.retry
        && let Some(index) = state
            .steps
            .iter()
            .position(|step| step.status == StepStatus::Failed)
    {
        for step in state.steps.iter_mut().skip(index) {
            step.status = StepStatus::Pending;
            step.exit_code = None;
            step.stdout.clear();
            step.stderr.clear();
            step.error = None;
        }
        state.status = RunStatus::Running;
        state.updated_at = now_secs()?;
        save_state(&paths, &state)?;
        start = Some(index);
    }
    if start.is_none() {
        let Some(index) = state.steps.iter().position(|step| {
            matches!(
                step.status,
                StepStatus::AwaitingAgent | StepStatus::AwaitingHuman
            )
        }) else {
            return Err(Error::CapabilityRun {
                message: "the run is not waiting for an agent or human handoff".to_owned(),
            });
        };
        let step_id = state.steps[index].id.clone();
        match state.steps[index].status {
            StepStatus::AwaitingAgent => {
                let Some(artifacts) = input.artifacts else {
                    return Err(Error::CapabilityRun {
                        message: format!("agent handoff `{step_id}` needs --artifacts"),
                    });
                };
                let copied = copy_artifacts(&artifacts, &paths.run_dir, &step_id)?;
                state.steps[index].artifacts = copied;
                state.steps[index].status = StepStatus::Succeeded;
            }
            StepStatus::AwaitingHuman => {
                let Some(answers) = input.answers else {
                    return Err(Error::CapabilityRun {
                        message: format!("human handoff `{step_id}` needs --answer"),
                    });
                };
                state.steps[index].answers = copy_answers(&answers, &paths.run_dir, &step_id)?;
                state.steps[index].status = StepStatus::Succeeded;
            }
            _ => {}
        }
        state.status = RunStatus::Running;
        state.updated_at = now_secs()?;
        save_state(&paths, &state)?;
        start = Some(index + 1);
    }
    if let Err(error) = execute_workflow(&capability, &paths, &mut state, start.unwrap_or(0)).await
    {
        state.status = RunStatus::Failed;
        save_state(&paths, &state)?;
        return Err(error);
    }
    let evidence_path = match finalize_run(&capability, &paths, &mut state) {
        Ok(path) => path,
        Err(error) => {
            state.status = RunStatus::Failed;
            save_state(&paths, &state)?;
            return Err(error);
        }
    };
    Ok(CapabilityOutcome {
        paths,
        state,
        evidence_path,
    })
}

async fn execute_workflow(
    capability: &LoadedCapability,
    paths: &RunPaths,
    state: &mut RunState,
    start: usize,
) -> Result<()> {
    let Some(workflow) = capability.manifest().workflow.as_ref() else {
        return Ok(());
    };
    let mut values: InputValues = state.inputs.clone();
    for step_state in &state.steps {
        if !step_state.stdout.is_empty() {
            values.insert(
                format!("steps.{}.stdout", step_state.id),
                step_state.stdout.clone(),
            );
        }
        for (key, value) in &step_state.answers {
            values.insert(
                format!("steps.{}.answers.{}", step_state.id, key),
                value.clone(),
            );
        }
    }
    for index in start..workflow.steps.len() {
        if state.steps[index].status == StepStatus::Succeeded {
            continue;
        }
        let step = &workflow.steps[index];
        if let Some(needs) = &step.needs {
            for need in needs {
                if state
                    .steps
                    .iter()
                    .find(|candidate| candidate.id == *need)
                    .map(|candidate| candidate.status)
                    != Some(StepStatus::Succeeded)
                {
                    return Err(Error::CapabilityRun {
                        message: format!("step `{}` needs `{need}` before it can run", step.id),
                    });
                }
            }
        }
        state.status = RunStatus::Running;
        state.steps[index].status = StepStatus::Running;
        state.steps[index].attempts = state.steps[index].attempts.saturating_add(1);
        state.updated_at = now_secs()?;
        save_state(paths, state)?;

        match step.mode {
            crate::capability::model::StepMode::Tool => {
                let Some(tool_name) = step.tool.as_deref() else {
                    return Err(Error::CapabilityRun {
                        message: format!("tool step `{}` has no tool", step.id),
                    });
                };
                let tool_root = capability
                    .root()
                    .join(crate::tools::TOOLS_DIR)
                    .join(tool_name);
                let tool = crate::validate::LoadedPowerup::load(&tool_root)?;
                let permission_issues = crate::capability::validate::tool_permission_issues(
                    &capability.manifest().permissions,
                    tool.manifest(),
                    &tool_root.join(crate::model::MANIFEST_FILE),
                );
                if let Some(issue) = permission_issues
                    .iter()
                    .find(|issue| issue.severity == Severity::Error)
                {
                    state.steps[index].status = StepStatus::Failed;
                    state.steps[index].error = Some(issue.message.clone());
                    state.status = RunStatus::Failed;
                    state.updated_at = now_secs()?;
                    save_state(paths, state)?;
                    return Ok(());
                }
                let mut rendered = BTreeMap::new();
                for (key, value) in &step.inputs {
                    let value = render_value(value, &values).map_err(|error| Error::Template {
                        message: error.to_string(),
                    })?;
                    rendered.insert(key.clone(), value);
                }
                let tool_options = RunOptions {
                    inputs: rendered,
                    capture: true,
                    cwd: Some(paths.worktree.clone()),
                    sandbox: false,
                };
                let timeout = Duration::from_secs(step.timeout_seconds.unwrap_or(300));
                match tokio::time::timeout(timeout, run_powerup(&tool, tool_options)).await {
                    Err(_) => {
                        state.steps[index].status = StepStatus::Failed;
                        state.steps[index].error = Some(format!(
                            "tool `{tool_name}` timed out after {} seconds",
                            timeout.as_secs()
                        ));
                        state.status = RunStatus::Failed;
                        state.updated_at = now_secs()?;
                        save_state(paths, state)?;
                        return Ok(());
                    }
                    Ok(Err(error)) => {
                        state.steps[index].status = StepStatus::Failed;
                        state.steps[index].error = Some(error.to_string());
                        state.status = RunStatus::Failed;
                        state.updated_at = now_secs()?;
                        save_state(paths, state)?;
                        return Ok(());
                    }
                    Ok(Ok(outcome)) => {
                        let stdout = outcome.stdout.clone().unwrap_or_default();
                        let stderr = outcome.stderr.clone().unwrap_or_default();
                        state.steps[index].stdout = stdout.clone();
                        state.steps[index].stderr = stderr.clone();
                        state.steps[index].exit_code = outcome.exit_code();
                        if outcome.success() {
                            state.steps[index].status = StepStatus::Succeeded;
                            values.insert(format!("steps.{}.stdout", step.id), stdout.clone());
                            values.insert(format!("steps.{}.stderr", step.id), stderr);
                            values.insert(
                                format!("steps.{}.exit_code", step.id),
                                outcome.exit_code().unwrap_or(0).to_string(),
                            );
                        } else {
                            let code = outcome.exit_code().unwrap_or(1);
                            state.steps[index].status = StepStatus::Failed;
                            state.steps[index].error =
                                Some(format!("tool `{tool_name}` exited with {code}"));
                            state.status = RunStatus::Failed;
                            state.updated_at = now_secs()?;
                            save_state(paths, state)?;
                            return Ok(());
                        }
                    }
                }
            }
            crate::capability::model::StepMode::Agent => {
                write_handoff(paths, step, "agent")?;
                state.steps[index].status = StepStatus::AwaitingAgent;
                state.status = RunStatus::AwaitingAgent;
                state.updated_at = now_secs()?;
                save_state(paths, state)?;
                return Ok(());
            }
            crate::capability::model::StepMode::Human => {
                write_handoff(paths, step, "human")?;
                state.steps[index].status = StepStatus::AwaitingHuman;
                state.status = RunStatus::AwaitingHuman;
                state.updated_at = now_secs()?;
                save_state(paths, state)?;
                return Ok(());
            }
        }
        state.updated_at = now_secs()?;
        save_state(paths, state)?;
    }
    Ok(())
}

fn write_handoff(
    paths: &RunPaths,
    step: &crate::capability::model::CapabilityStep,
    kind: &str,
) -> Result<()> {
    let path = if kind == "human" {
        paths.run_dir.join("questions.json")
    } else {
        paths.run_dir.join("handoff.json")
    };
    write_json(
        &path,
        &serde_json::json!({
            "kind": kind,
            "step": step.id,
            "handoff": step.handoff,
            "description": step.description,
            "needs": step.needs,
        }),
    )
}

fn copy_artifacts(source: &Path, run_dir: &Path, step_id: &str) -> Result<Vec<PathBuf>> {
    if !crate::capability::model::is_safe_component(step_id) {
        return Err(Error::CapabilityRun {
            message: format!("step id `{step_id}` is not a safe path component"),
        });
    }
    let target = run_dir.join("artifacts").join(step_id);
    fs::create_dir_all(&target).map_err(|source| Error::CreateDir {
        path: target.clone(),
        source,
    })?;
    let entries = fs::read_dir(source).map_err(|error| Error::Read {
        path: source.to_path_buf(),
        source: error,
    })?;
    let mut copied = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| Error::Read {
            path: source.to_path_buf(),
            source: error,
        })?;
        let file_type = entry.file_type().map_err(|error| Error::Read {
            path: entry.path(),
            source: error,
        })?;
        if file_type.is_symlink() {
            return Err(Error::CapabilityRun {
                message: format!("artifact `{}` is a symlink", entry.path().display()),
            });
        }
        if !file_type.is_file() {
            return Err(Error::CapabilityRun {
                message: format!(
                    "artifact `{}` must be a regular file",
                    entry.path().display()
                ),
            });
        }
        let name = entry.file_name();
        if name.to_string_lossy().contains('/') || name.to_string_lossy().contains('\\') {
            return Err(Error::CapabilityRun {
                message: "artifact file name is not safe".to_owned(),
            });
        }
        let destination = target.join(name);
        fs::copy(entry.path(), &destination).map_err(|error| Error::Copy {
            from: entry.path(),
            to: destination.clone(),
            source: error,
        })?;
        copied.push(destination);
    }
    if copied.is_empty() {
        return Err(Error::CapabilityRun {
            message: format!("agent handoff `{step_id}` requires at least one artifact"),
        });
    }
    Ok(copied)
}

fn copy_answers(source: &Path, run_dir: &Path, step_id: &str) -> Result<BTreeMap<String, String>> {
    if !crate::capability::model::is_safe_component(step_id) {
        return Err(Error::CapabilityRun {
            message: format!("step id `{step_id}` is not a safe path component"),
        });
    }
    let text = fs::read_to_string(source).map_err(|error| Error::Read {
        path: source.to_path_buf(),
        source: error,
    })?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| Error::CapabilityRun {
            message: format!("answers must be a JSON object: {error}"),
        })?;
    let object = value.as_object().ok_or_else(|| Error::CapabilityRun {
        message: "answers must be a JSON object".to_owned(),
    })?;
    let mut answers = BTreeMap::new();
    for (key, value) in object {
        let text = value.as_str().ok_or_else(|| Error::CapabilityRun {
            message: format!("answer `{key}` must be a string"),
        })?;
        answers.insert(key.clone(), text.to_owned());
    }
    let target = run_dir.join("answers").join(format!("{step_id}.json"));
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|error| Error::CreateDir {
            path: parent.to_path_buf(),
            source: error,
        })?;
    }
    fs::write(&target, format!("{text}\n")).map_err(|error| Error::Write {
        path: target.clone(),
        source: error,
    })?;
    Ok(answers)
}

fn write_json(path: &Path, value: &serde_json::Value) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| Error::CreateDir {
            path: parent.to_path_buf(),
            source: error,
        })?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|error| Error::CapabilityRun {
        message: format!("could not serialize handoff: {error}"),
    })?;
    fs::write(path, format!("{text}\n")).map_err(|error| Error::Write {
        path: path.to_path_buf(),
        source: error,
    })
}

fn finalize_run(
    capability: &LoadedCapability,
    paths: &RunPaths,
    state: &mut RunState,
) -> Result<Option<PathBuf>> {
    if matches!(
        state.status,
        RunStatus::AwaitingAgent | RunStatus::AwaitingHuman
    ) {
        return Ok(None);
    }
    if state
        .steps
        .iter()
        .any(|step| step.status != StepStatus::Succeeded)
        && state.status != RunStatus::Failed
    {
        state.status = RunStatus::Failed;
    }
    crate::capability::evidence::write_change_patch(paths, &paths.worktree)?;
    let evidence = crate::capability::evidence::build_evidence(capability, paths, state)?;
    crate::capability::evidence::write_evidence(paths, &evidence)?;
    state.status = if crate::capability::evidence::evidence_passes(capability.manifest(), &evidence)
    {
        RunStatus::Passed
    } else {
        RunStatus::Failed
    };
    state.updated_at = now_secs()?;
    save_state(paths, state)?;
    Ok(Some(paths.evidence_path.clone()))
}

fn canonicalize(path: &Path) -> Result<PathBuf> {
    // `canonicalize` returns a verbatim `\\?\` path on Windows, which git
    // worktrees reject; `absolute` is enough for a stable working directory.
    std::path::absolute(path).map_err(|source| Error::CapabilityRun {
        message: format!("cannot resolve `{}`: {source}", path.display()),
    })
}

fn ensure_workflow_matches(capability: &LoadedCapability, state: &RunState) -> Result<()> {
    let expected = capability
        .manifest()
        .workflow
        .as_ref()
        .map(|workflow| {
            workflow
                .steps
                .iter()
                .map(|step| step.id.as_str())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let actual = state
        .steps
        .iter()
        .map(|step| step.id.as_str())
        .collect::<Vec<_>>();
    if expected != actual {
        return Err(Error::CapabilityRun {
            message: "capability workflow changed since this run started; start a new run"
                .to_owned(),
        });
    }
    Ok(())
}

fn resolve_capability_inputs(
    capability: &LoadedCapability,
    provided: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>> {
    let specs = &capability.manifest().inputs;
    let accepted = specs
        .iter()
        .map(|input| input.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    for name in provided.keys() {
        if !specs.iter().any(|input| input.name == *name) {
            return Err(Error::UnknownInput {
                powerup: capability.id().to_owned(),
                name: name.clone(),
                accepted: accepted.clone(),
            });
        }
    }
    let mut resolved = BTreeMap::new();
    for input in specs {
        if let Some(raw) = provided.get(&input.name) {
            let value = input
                .normalize_raw(raw)
                .map_err(|message| Error::InvalidInput {
                    name: input.name.clone(),
                    message,
                })?;
            resolved.insert(input.name.clone(), value);
        } else if let Some(default) = &input.default {
            let value =
                value_to_string(input.kind, default).map_err(|message| Error::InvalidInput {
                    name: input.name.clone(),
                    message,
                })?;
            resolved.insert(input.name.clone(), value);
        } else if input.required {
            return Err(Error::MissingInput {
                powerup: capability.id().to_owned(),
                name: input.name.clone(),
            });
        }
    }
    Ok(resolved)
}
