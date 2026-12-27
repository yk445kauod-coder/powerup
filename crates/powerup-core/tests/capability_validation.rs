#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

use powerup_core::capability::validate_capability;

fn write_capability(root: &Path, tool_yaml: &str) -> std::path::PathBuf {
    let dir = root.join("capability");
    fs::create_dir_all(dir.join("tools/record")).unwrap();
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
    fs::write(dir.join("tools/record/POWERUP.md"), "# record\n").unwrap();
    fs::write(dir.join("tools/record/powerup.yaml"), tool_yaml).unwrap();
    dir
}

fn tool_yaml(extra: &str) -> String {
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
  command: "echo {{note}}"
{extra}
"#
    )
}

#[test]
fn rejects_a_missing_document_and_missing_tool() {
    let temp = tempfile::tempdir().unwrap();
    let dir = write_capability(temp.path(), &tool_yaml(""));
    fs::remove_file(dir.join("CAPABILITY.md")).unwrap();
    fs::remove_dir_all(dir.join("tools/record")).unwrap();
    let report = validate_capability(&dir).unwrap();
    assert!(!report.is_valid());
    assert!(
        report
            .errors()
            .any(|issue| issue.message.contains("CAPABILITY.md"))
    );
    assert!(
        report
            .errors()
            .any(|issue| issue.message.contains("tools/record"))
    );
}

#[test]
fn rejects_a_tool_that_is_a_skill() {
    let temp = tempfile::tempdir().unwrap();
    let dir = write_capability(temp.path(), &tool_yaml("kind: skill\n"));
    let report = validate_capability(&dir).unwrap();
    assert!(
        report
            .errors()
            .any(|issue| issue.message.contains("must not be a skill"))
    );
}

#[test]
fn rejects_tool_permissions_that_exceed_the_capability() {
    let temp = tempfile::tempdir().unwrap();
    let permissions = "permissions:\n  network: true\n  commands: [echo, curl]\n";
    let dir = write_capability(temp.path(), &tool_yaml(permissions));
    let report = validate_capability(&dir).unwrap();
    assert!(
        report
            .errors()
            .any(|issue| issue.message.contains("network"))
    );
    assert!(report.errors().any(|issue| issue.message.contains("curl")));
}

#[test]
fn accepts_a_valid_capability_with_a_tool() {
    let temp = tempfile::tempdir().unwrap();
    let dir = write_capability(temp.path(), &tool_yaml(""));
    let report = validate_capability(&dir).unwrap();
    assert!(report.is_valid(), "{report}");
}

#[test]
fn rejects_unsafe_step_ids() {
    let temp = tempfile::tempdir().unwrap();
    let dir = write_capability(temp.path(), &tool_yaml(""));
    let manifest = dir.join("capability.yaml");
    let text = fs::read_to_string(&manifest)
        .unwrap()
        .replace("    - id: record", "    - id: ../../pwn");
    fs::write(&manifest, text).unwrap();
    let report = validate_capability(&dir).unwrap();
    assert!(
        report
            .errors()
            .any(|issue| issue.message.contains("safe single path component"))
    );
}
