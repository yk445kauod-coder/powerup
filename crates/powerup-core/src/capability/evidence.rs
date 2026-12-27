use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::capability::model::CapabilityManifest;
use crate::capability::run::{RunPaths, RunState, RunStatus, StepStatus};
use crate::capability::store::LoadedCapability;
use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceStatus {
    Passed,
    Failed,
    Pending,
}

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

pub fn build_evidence(
    capability: &LoadedCapability,
    paths: &RunPaths,
    state: &RunState,
) -> Result<Evidence> {
    let required = &capability.manifest().quality.required_evidence;
    let mut checks = Vec::new();
    for name in required {
        let step = state.steps.iter().find(|step| step.id == *name);
        let (status, detail) = match step {
            Some(step) if step.status == StepStatus::Succeeded => {
                (EvidenceStatus::Passed, "step completed".to_owned())
            }
            Some(step) => (
                EvidenceStatus::Failed,
                format!("step status is {:?}", step.status),
            ),
            None => (
                EvidenceStatus::Failed,
                "required step was not present in the run".to_owned(),
            ),
        };
        checks.push(EvidenceCheck {
            name: name.clone(),
            status,
            detail,
        });
    }
    let total = checks.len();
    let passed = checks
        .iter()
        .filter(|check| check.status == EvidenceStatus::Passed)
        .count();
    let score = (passed * 100)
        .checked_div(total)
        .and_then(|value| u8::try_from(value).ok())
        .unwrap_or(100);

    let patch = if paths.patch_path.is_file() {
        paths.patch_path.clone()
    } else {
        write_change_patch(paths, &paths.worktree)?
    };
    let hash = sha256_file(&patch)?;
    let artifacts = vec![EvidenceArtifact {
        path: "change.patch".to_owned(),
        sha256: hash,
    }];
    let awaiting = state.steps.iter().any(|step| {
        matches!(
            step.status,
            StepStatus::AwaitingAgent | StepStatus::AwaitingHuman
        )
    });
    let failed = checks
        .iter()
        .any(|check| check.status == EvidenceStatus::Failed)
        || state.status == RunStatus::Failed;
    let status = if awaiting {
        EvidenceStatus::Pending
    } else if failed || score < capability.manifest().quality.min_score {
        EvidenceStatus::Failed
    } else {
        EvidenceStatus::Passed
    };
    Ok(Evidence {
        capability: capability.id().to_owned(),
        version: capability.manifest().version.clone(),
        run_id: state.run_id.clone(),
        status,
        score,
        definition_of_done: required.clone(),
        checks,
        artifacts,
        risks: vec!["No deployment or staging check was performed.".to_owned()],
        human_questions: Vec::new(),
    })
}

pub fn evidence_passes(manifest: &CapabilityManifest, evidence: &Evidence) -> bool {
    evidence.status == EvidenceStatus::Passed && evidence.score >= manifest.quality.min_score
}

pub fn write_evidence(paths: &RunPaths, evidence: &Evidence) -> Result<()> {
    let text = serde_json::to_string_pretty(evidence).map_err(|error| Error::CapabilityRun {
        message: format!("could not serialize evidence: {error}"),
    })?;
    let temporary = paths.evidence_path.with_extension("json.tmp");
    fs::write(&temporary, format!("{text}\n")).map_err(|source| Error::Write {
        path: temporary.clone(),
        source,
    })?;
    fs::rename(&temporary, &paths.evidence_path).map_err(|source| Error::Write {
        path: paths.evidence_path.clone(),
        source,
    })
}

pub fn write_change_patch(paths: &RunPaths, worktree: &Path) -> Result<PathBuf> {
    let index = paths.run_dir.join("patch.index");
    let _ = fs::remove_file(&index);
    let run = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(worktree)
            .env("GIT_INDEX_FILE", &index)
            .args(args)
            .output()
            .map_err(|source| Error::Spawn {
                program: "git".to_owned(),
                source,
            })
    };
    let read_tree = run(&["read-tree", "HEAD"])?;
    if !read_tree.status.success() {
        let _ = fs::remove_file(&index);
        return Err(Error::CapabilityRun {
            message: format!(
                "could not prepare the change patch: {}",
                String::from_utf8_lossy(&read_tree.stderr).trim()
            ),
        });
    }
    let add = run(&["add", "-N", "."])?;
    if !add.status.success() {
        let _ = fs::remove_file(&index);
        return Err(Error::CapabilityRun {
            message: format!(
                "could not stage capability changes: {}",
                String::from_utf8_lossy(&add.stderr).trim()
            ),
        });
    }
    let output = run(&["diff", "--binary"])?;
    let _ = fs::remove_file(&index);
    if !output.status.success() {
        return Err(Error::CapabilityRun {
            message: format!(
                "could not create change patch: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        });
    }
    fs::write(&paths.patch_path, &output.stdout).map_err(|source| Error::Write {
        path: paths.patch_path.clone(),
        source,
    })?;
    Ok(paths.patch_path.clone())
}

fn sha256_file(path: &Path) -> Result<String> {
    let bytes = fs::read(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let digest = Sha256::digest(&bytes);
    Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
}
