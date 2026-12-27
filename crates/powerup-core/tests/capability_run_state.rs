#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use powerup_core::capability::LoadedCapability;
use powerup_core::capability::{CapabilityRunOptions, RunStatus, create_run, load_state};

fn write_capability_dir(root: &Path) -> LoadedCapability {
    let dir = root.join("capability");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("capability.yaml"),
        r#"
schema: 1
id: sample
version: 0.1.0
domain: engineering-foundations
title: Sample
inputs:
  - name: task
    type: string
    required: true
outputs:
  - name: result
    type: text
permissions:
  filesystem: workspace
  network: false
  commands: [echo]
quality:
  rubric: rubric.md
  min_score: 80
  required_evidence: [record]
workflow:
  steps:
    - id: record
      tool: record
evals:
  - id: static
    workspace: evals/static
    expect: passed
"#,
    )
    .unwrap();
    fs::write(dir.join("CAPABILITY.md"), "# sample\n\nSample.\n").unwrap();
    LoadedCapability::load(&dir).unwrap()
}

fn init_repo(root: &Path) {
    Command::new("git")
        .args(["init", "-q"])
        .current_dir(root)
        .status()
        .unwrap();
    fs::write(root.join("README.md"), "demo\n").unwrap();
    Command::new("git")
        .args(["add", "."])
        .current_dir(root)
        .status()
        .unwrap();
    Command::new("git")
        .args([
            "-c",
            "user.email=test@example.com",
            "-c",
            "user.name=Test",
            "commit",
            "-qm",
            "init",
        ])
        .current_dir(root)
        .status()
        .unwrap();
}

#[test]
fn creates_a_detached_worktree_and_persists_state() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability_dir(temp.path());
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
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability_dir(temp.path());
    let options = CapabilityRunOptions {
        inputs: BTreeMap::from([("task".to_owned(), "do it".to_owned())]),
        workspace: temp.path().to_path_buf(),
        isolate: false,
    };
    let (_, state) = create_run(&capability, options).unwrap();
    assert_eq!(state.worktree, temp.path());
    assert_eq!(state.start_head.len(), 40);
}
