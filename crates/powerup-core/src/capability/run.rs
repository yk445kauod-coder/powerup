use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::capability::model::CapabilityManifest;
use crate::capability::store::LoadedCapability;
use crate::error::{Error, Result};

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

pub fn create_run(
    capability: &LoadedCapability,
    options: CapabilityRunOptions,
) -> Result<(RunPaths, RunState)> {
    let start_head = git_stdout(&options.workspace, &["rev-parse", "HEAD"])?;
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
    let run_dir = options
        .workspace
        .join(".powerup")
        .join("runs")
        .join(&run_id);
    fs::create_dir_all(&run_dir).map_err(|source| Error::CreateDir {
        path: run_dir.clone(),
        source,
    })?;
    let ignore_path = options.workspace.join(".powerup").join(".gitignore");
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
            .arg(&options.workspace)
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
        options.workspace.clone()
    };

    let paths = RunPaths {
        run_dir: run_dir.clone(),
        state_path: run_dir.join("run.json"),
        worktree: worktree.clone(),
        evidence_path: run_dir.join("evidence.json"),
        patch_path: run_dir.join("change.patch"),
    };
    let now = now_secs()?;
    let state = RunState {
        run_id,
        capability_id: capability.id().to_owned(),
        capability_version: capability.manifest().version.clone(),
        capability_root: capability.root().to_path_buf(),
        workspace: options.workspace,
        worktree,
        start_head,
        status: RunStatus::Created,
        created_at: now,
        updated_at: now,
        inputs: options.inputs,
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
