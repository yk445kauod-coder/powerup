#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

use powerup_core::capability::{
    CapabilityRunOptions, LoadedCapability, ResumeInput, RunStatus, StepStatus, resume_capability,
    run_capability,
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

fn write_capability(root: &Path, command: &str, agent: bool) -> LoadedCapability {
    let dir = root.join("capability");
    fs::create_dir_all(dir.join("tools/record")).unwrap();
    let workflow = if agent {
        r#"workflow:
  steps:
    - id: record
      tool: record
      inputs:
        note: "{{task}}"
    - id: implement
      mode: agent
      handoff: implementation
      needs: [record]
"#
    } else {
        r#"workflow:
  steps:
    - id: record
      tool: record
      inputs:
        note: "{{task}}"
"#
    };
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
outputs:
  - name: result
    type: text
permissions:
  filesystem: workspace
  network: false
  commands: [echo, sh]
quality:
  rubric: rubric.md
  min_score: 80
  required_evidence: [record]
{workflow}evals:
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

#[tokio::test]
async fn runs_a_tool_step_and_captures_output() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability(temp.path(), "echo recorded {{note}}", false);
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
    assert_eq!(outcome.state.steps[0].status, StepStatus::Succeeded);
    assert!(outcome.state.steps[0].stdout.contains("recorded test"));
}

#[tokio::test]
async fn pauses_at_an_agent_handoff() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability(temp.path(), "echo recorded {{note}}", true);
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
    assert_eq!(outcome.state.status, RunStatus::AwaitingAgent);
    let handoff = fs::read_to_string(outcome.paths.run_dir.join("handoff.json")).unwrap();
    assert!(handoff.contains("implementation"));
}

#[tokio::test]
async fn resume_with_artifacts_continues_and_completes() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability(temp.path(), "echo recorded {{note}}", true);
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
    let artifacts = temp.path().join("artifacts");
    fs::create_dir_all(&artifacts).unwrap();
    fs::write(artifacts.join("impl.txt"), "done\n").unwrap();
    let resumed = resume_capability(
        &outcome.paths.run_dir,
        ResumeInput {
            artifacts: Some(artifacts),
            answers: None,
            retry: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(resumed.state.steps[1].status, StepStatus::Succeeded);
    assert!(
        resumed
            .paths
            .run_dir
            .join("artifacts/implement/impl.txt")
            .is_file()
    );
}

#[tokio::test]
async fn refuses_a_failing_tool_and_keeps_its_stderr() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability(temp.path(), "sh -c 'exit 7'", false);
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
    assert_eq!(outcome.state.status, RunStatus::Failed);
    assert!(
        outcome.state.steps[0]
            .error
            .as_deref()
            .unwrap()
            .contains("exited with 7")
    );
}

#[tokio::test]
async fn rejects_missing_and_unknown_inputs_before_running() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability(temp.path(), "echo recorded {{note}}", false);
    let missing = run_capability(
        &capability,
        CapabilityRunOptions {
            inputs: BTreeMap::new(),
            workspace: temp.path().to_path_buf(),
            isolate: true,
        },
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(missing.contains("missing required input `task`"));
    let unknown = run_capability(
        &capability,
        CapabilityRunOptions {
            inputs: BTreeMap::from([
                ("task".to_owned(), "test".to_owned()),
                ("extra".to_owned(), "value".to_owned()),
            ]),
            workspace: temp.path().to_path_buf(),
            isolate: true,
        },
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(unknown.contains("unknown input `extra`"));
}

#[tokio::test]
async fn retry_reruns_a_failed_tool_after_a_fix() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability(temp.path(), "sh -c 'exit 7'", false);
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
    assert_eq!(outcome.state.status, RunStatus::Failed);
    fs::write(
        temp.path().join("capability/tools/record/powerup.yaml"),
        r#"
name: record
version: 0.1.0
description: Record.
inputs:
  - name: note
    type: string
    required: true
run:
  command: "echo recovered {{note}}"
"#,
    )
    .unwrap();
    let resumed = resume_capability(
        &outcome.paths.run_dir,
        ResumeInput {
            artifacts: None,
            answers: None,
            retry: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(resumed.state.status, RunStatus::Passed);
    assert!(resumed.state.steps[0].stdout.contains("recovered test"));
}

#[tokio::test]
async fn rejects_an_empty_artifact_directory() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability(temp.path(), "echo recorded {{note}}", true);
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
    let empty = temp.path().join("empty-artifacts");
    fs::create_dir_all(&empty).unwrap();
    let error = resume_capability(
        &outcome.paths.run_dir,
        ResumeInput {
            artifacts: Some(empty),
            answers: None,
            retry: false,
        },
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(error.contains("at least one artifact"));
}

#[tokio::test]
async fn refuses_retry_when_the_manifest_changed() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let capability = write_capability(temp.path(), "sh -c 'exit 7'", false);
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
    let manifest = temp.path().join("capability/capability.yaml");
    let text = fs::read_to_string(&manifest).unwrap().replace(
        "evals:\n",
        "    - id: verify\n      mode: human\n      handoff: test\n      needs: [record]\nevals:\n",
    );
    fs::write(&manifest, text).unwrap();
    let error = resume_capability(
        &outcome.paths.run_dir,
        ResumeInput {
            artifacts: None,
            answers: None,
            retry: true,
        },
    )
    .await
    .unwrap_err()
    .to_string();
    assert!(error.contains("changed since this run started"));
}

#[tokio::test]
async fn in_place_runs_leave_the_git_index_alone() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    fs::write(temp.path().join("notes.txt"), "local notes\n").unwrap();
    let capability = write_capability(temp.path(), "echo recorded {{note}}", false);
    run_capability(
        &capability,
        CapabilityRunOptions {
            inputs: BTreeMap::from([("task".to_owned(), "test".to_owned())]),
            workspace: temp.path().to_path_buf(),
            isolate: false,
        },
    )
    .await
    .unwrap();
    let tracked = Command::new("git")
        .arg("-C")
        .arg(temp.path())
        .args(["ls-files", "--error-unmatch", "notes.txt"])
        .output()
        .unwrap();
    assert!(!tracked.status.success());
    let status = Command::new("git")
        .arg("-C")
        .arg(temp.path())
        .args(["status", "--porcelain", "notes.txt"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&status.stdout).starts_with("??"));
}

#[tokio::test]
async fn human_answers_are_available_to_later_steps() {
    let temp = tempfile::tempdir().unwrap();
    init_repo(temp.path());
    let dir = temp.path().join("capability");
    fs::create_dir_all(dir.join("tools/record")).unwrap();
    fs::write(
        dir.join("capability.yaml"),
        r#"
schema: 1
id: sample
version: 0.1.0
domain: engineering-foundations
title: Sample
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
    - id: ask
      mode: human
      handoff: decision
    - id: record
      tool: record
      needs: [ask]
      inputs:
        note: "{{steps.ask.answers.decision}}"
evals:
  - id: static
    workspace: evals/static
    expect: passed
"#,
    )
    .unwrap();
    fs::write(dir.join("CAPABILITY.md"), "# sample\n\nSample.\n").unwrap();
    fs::write(
        dir.join("tools/record/powerup.yaml"),
        r#"
name: record
version: 0.1.0
description: Record.
inputs:
  - name: note
    type: string
    required: true
run:
  command: "echo recorded {{note}}"
"#,
    )
    .unwrap();
    fs::write(
        dir.join("tools/record/POWERUP.md"),
        "# record\n\nRecord a note.\n",
    )
    .unwrap();
    let capability = LoadedCapability::load(&dir).unwrap();
    let outcome = run_capability(
        &capability,
        CapabilityRunOptions {
            inputs: BTreeMap::new(),
            workspace: temp.path().to_path_buf(),
            isolate: true,
        },
    )
    .await
    .unwrap();
    assert_eq!(outcome.state.status, RunStatus::AwaitingHuman);
    let answers = temp.path().join("answers.json");
    fs::write(&answers, r#"{"decision":"yes"}"#).unwrap();
    let resumed = resume_capability(
        &outcome.paths.run_dir,
        ResumeInput {
            artifacts: None,
            answers: Some(answers),
            retry: false,
        },
    )
    .await
    .unwrap();
    assert_eq!(resumed.state.status, RunStatus::Passed);
    assert_eq!(resumed.state.steps[0].answers["decision"], "yes");
    assert!(resumed.state.steps[1].stdout.contains("recorded yes"));
}
