#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

use powerup_core::Paths;
use powerup_core::capability::{CapabilityStore, LoadedCapability};

fn write_capability(root: &Path, id: &str) {
    let dir = root.join("capabilities").join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("capability.yaml"),
        format!(
            r#"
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
"#
        ),
    )
    .unwrap();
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
