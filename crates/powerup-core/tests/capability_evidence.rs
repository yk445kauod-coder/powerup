#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use powerup_core::capability::{
    CapabilityRunOptions, EvidenceStatus, LoadedCapability, RunStatus, run_capability,
};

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

fn write_capability(root: &Path, required: &str, command: &str) -> LoadedCapability {
    let dir = root.join("capability");
    fs::create_dir_all(dir.join("tools/record")).unwrap();
    fs::write(
        dir.join("capability.yaml"),
        format!(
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
workflow:
  steps:
    - id: record
      tool: record
      inputs:
        note: "{{{{task}}}}"
permissions:
  filesystem: workspace
  network: false
  commands: [echo, sh]
quality:
  rubric: rubric.md
  min_score: 80
  required_evidence: [{required}]
evals:
  - id: static
    workspace: evals/static
    expect: passed
"#
        ),
    )
    .unwrap();
    fs::write(dir.join("CAPABILITY.md"), "# sample\n\nSample.\n").unwrap();
    fs::write(
        dir.join("tools/record/powerup.yaml"),
        format!(
            r#"
name: record
version: 0.1.0
description: Record.
inputs:
  - name: note
    type: string
    required: true
run:
  command: "{command}"
"#
        ),
    )
    .unwrap();
    fs::write(dir.join("tools/record/POWERUP.md"), "# record\n").unwrap();
    LoadedCapability::load(&dir).unwrap()
}

async fn run_fixture(
    required: &str,
    command: &str,
) -> (
    tempfile::TempDir,
    powerup_core::capability::CapabilityOutcome,
) {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability(temp.path(), required, command);
    let outcome = run_capability(
        &capability,
        CapabilityRunOptions {
            inputs: BTreeMap::from([("task".to_owned(), "test".to_owned())]),
            workspace: temp.path().to_path_buf(),
            isolate: true,
        },
    )
    .await
    .unwrap();
    (temp, outcome)
}

#[tokio::test]
async fn missing_required_step_fails_evidence() {
    let (_temp, outcome) = run_fixture("record, verify", "echo recorded {{note}}").await;
    assert_eq!(outcome.state.status, RunStatus::Failed);
    let evidence = fs::read_to_string(outcome.paths.evidence_path).unwrap();
    assert!(evidence.contains("\"status\": \"failed\""));
}

#[tokio::test]
async fn successful_required_steps_and_patch_hash_pass() {
    let (_temp, outcome) = run_fixture("record", "echo recorded {{note}}").await;
    assert_eq!(outcome.state.status, RunStatus::Passed);
    let evidence = fs::read_to_string(outcome.paths.evidence_path).unwrap();
    let value: serde_json::Value = serde_json::from_str(&evidence).unwrap();
    assert_eq!(value["status"], "passed");
    let hash = value["artifacts"][0]["sha256"].as_str().unwrap();
    assert_eq!(hash.len(), 64);
    assert!(hash.chars().all(|character| character.is_ascii_hexdigit()));
}

#[tokio::test]
async fn a_failed_step_fails_evidence() {
    let (_temp, outcome) = run_fixture("record", "sh -c 'exit 7'").await;
    assert_eq!(outcome.state.status, RunStatus::Failed);
    let evidence = fs::read_to_string(outcome.paths.evidence_path).unwrap();
    assert!(evidence.contains("\"status\": \"failed\""));
}

#[tokio::test]
async fn writes_evidence_json_with_required_keys() {
    let (_temp, outcome) = run_fixture("record", "echo recorded {{note}}").await;
    let value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(outcome.paths.evidence_path).unwrap()).unwrap();
    for key in [
        "capability",
        "version",
        "run_id",
        "status",
        "score",
        "definition_of_done",
        "checks",
        "artifacts",
        "risks",
        "human_questions",
    ] {
        assert!(value.get(key).is_some(), "missing {key}");
    }
    assert_eq!(value["status"], "passed");
    assert_eq!(value["checks"][0]["status"], "passed");
    assert_eq!(value["artifacts"][0]["path"], "change.patch");
    assert_eq!(EvidenceStatus::Passed, EvidenceStatus::Passed);
}
