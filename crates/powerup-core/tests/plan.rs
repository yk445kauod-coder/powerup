#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use powerup_core::{Error, InputValues, LoadedPowerup, plan_powerup};
use tempfile::TempDir;

fn write_powerup(root: &TempDir, name: &str, manifest: &str) -> std::path::PathBuf {
    let dir = root.path().join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("powerup.yaml"), manifest).unwrap();
    fs::write(
        dir.join("POWERUP.md"),
        format!("# {name}\n\nTest powerup.\n"),
    )
    .unwrap();
    dir
}

fn inputs(pairs: &[(&str, &str)]) -> InputValues {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn plans_an_executable_with_resolved_inputs() {
    let root = TempDir::new().unwrap();
    let dir = write_powerup(
        &root,
        "hello",
        "name: hello\nversion: 0.1.0\ndescription: Says hello\ninputs:\n  - name: who\n    default: world\nrun:\n  command: \"echo Hello, {{who}}!\"\n",
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let plan = plan_powerup(&powerup, inputs(&[("who", "Rust")]), None).unwrap();

    assert_eq!(plan.kind, "executable");
    assert_eq!(plan.inputs["who"], "Rust");
    assert_eq!(plan.steps.len(), 1);
    assert_eq!(plan.steps[0].id, "run");
    assert_eq!(
        plan.steps[0].command.as_ref().unwrap(),
        &["echo", "Hello,", "Rust!"]
    );
    assert!(plan.steps[0].command_template.is_none());
    assert!(!plan.dynamic);
}

#[test]
fn keeps_step_dependent_values_as_dynamic_templates() {
    let root = TempDir::new().unwrap();
    let dir = write_powerup(
        &root,
        "flow",
        "name: flow\nversion: 0.1.0\ndescription: Test flow\nkind: flow\ninputs:\n  - name: who\n    default: world\nflow:\n  steps:\n    - id: first\n      command: \"echo {{who}}\"\n    - id: second\n      when: \"{{steps.first.success}}\"\n      command: \"echo {{steps.first.stdout}}\"\n  output: \"{{steps.second.stdout}}\"\n",
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let plan = plan_powerup(&powerup, inputs(&[("who", "Rust")]), None).unwrap();

    assert_eq!(plan.kind, "flow");
    assert_eq!(plan.steps[0].command.as_ref().unwrap(), &["echo", "Rust"]);
    assert_eq!(plan.steps[1].command, None);
    assert_eq!(
        plan.steps[1].command_template.as_deref(),
        Some("echo {{steps.first.stdout}}")
    );
    assert_eq!(
        plan.steps[1].when.as_deref(),
        Some("{{steps.first.success}}")
    );
    assert_eq!(plan.output.as_deref(), Some("{{steps.second.stdout}}"));
    assert!(plan.dynamic);
}

#[test]
fn expands_a_child_powerup_when_its_inputs_are_static() {
    let root = TempDir::new().unwrap();
    write_powerup(
        &root,
        "child",
        "name: child\nversion: 0.1.0\ndescription: Child\ninputs:\n  - name: who\n    required: true\nrun:\n  command: \"echo child-{{who}}\"\n",
    );
    let dir = write_powerup(
        &root,
        "flow",
        "name: flow\nversion: 0.1.0\ndescription: Test flow\nkind: flow\ninputs:\n  - name: who\n    default: world\nflow:\n  steps:\n    - id: child\n      powerup: ../child\n      inputs:\n        who: \"{{who}}\"\n",
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let plan = plan_powerup(&powerup, inputs(&[("who", "Rust")]), None).unwrap();

    let child = plan.steps[0].child.as_ref().unwrap();
    assert_eq!(child.name, "child");
    assert_eq!(child.inputs["who"], "Rust");
    assert_eq!(
        child.steps[0].command.as_ref().unwrap(),
        &["echo", "child-Rust"]
    );
    assert!(!plan.dynamic);
}

#[test]
fn does_not_expand_a_child_that_depends_on_earlier_output() {
    let root = TempDir::new().unwrap();
    write_powerup(
        &root,
        "child",
        "name: child\nversion: 0.1.0\ndescription: Child\ninputs:\n  - name: who\n    required: true\nrun:\n  command: \"echo child-{{who}}\"\n",
    );
    let dir = write_powerup(
        &root,
        "flow",
        "name: flow\nversion: 0.1.0\ndescription: Test flow\nkind: flow\nflow:\n  steps:\n    - id: first\n      command: \"echo Rust\"\n    - id: child\n      powerup: ../child\n      inputs:\n        who: \"{{steps.first.stdout}}\"\n",
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let plan = plan_powerup(&powerup, InputValues::new(), None).unwrap();

    assert!(plan.steps[1].child.is_none());
    assert!(plan.steps[1].dynamic);
    assert_eq!(plan.steps[1].inputs["who"], "{{steps.first.stdout}}");
}

#[test]
fn propagates_dynamic_child_plans_to_the_parent_step() {
    let root = TempDir::new().unwrap();
    write_powerup(
        &root,
        "child-flow",
        "name: child-flow
version: 0.1.0
description: Child flow
kind: flow
flow:
  steps:
    - id: first
      command: \"echo first\"
    - id: second
      command: \"echo {{steps.first.stdout}}\"
  output: \"{{steps.second.stdout}}\"
",
    );
    let dir = write_powerup(
        &root,
        "parent",
        "name: parent
version: 0.1.0
description: Parent flow
kind: flow
flow:
  steps:
    - id: child
      powerup: ../child-flow
",
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let plan = plan_powerup(&powerup, InputValues::new(), None).unwrap();

    assert!(plan.steps[0].child.as_ref().unwrap().dynamic);
    assert!(plan.steps[0].dynamic);
    assert!(plan.dynamic);
}

#[test]
fn rejects_a_skill_because_it_has_no_execution_plan() {
    let root = TempDir::new().unwrap();
    let dir = write_powerup(
        &root,
        "skill",
        "name: skill\nversion: 0.1.0\ndescription: Instructions\nkind: skill\n",
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let error = plan_powerup(&powerup, InputValues::new(), None).unwrap_err();

    assert!(matches!(error, Error::Plan { .. }), "{error}");
    assert!(error.to_string().contains("instruction-only"));
}

#[test]
fn includes_retry_policy_in_a_flow_plan() {
    let root = TempDir::new().unwrap();
    let dir = write_powerup(
        &root,
        "flow",
        "name: flow\nversion: 0.1.0\ndescription: Test flow\nkind: flow\nflow:\n  steps:\n    - id: fetch\n      retry:\n        attempts: 4\n        delay_ms: 50\n        backoff: 2.5\n      command: \"echo fetch\"\n",
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let plan = plan_powerup(&powerup, InputValues::new(), None).unwrap();
    let retry = plan.steps[0].retry.as_ref().unwrap();

    assert_eq!(retry.attempts, 4);
    assert_eq!(retry.delay_ms, 50);
    assert!((retry.backoff - 2.5).abs() < f64::EPSILON);
}

#[test]
fn includes_explicit_dependencies_in_a_flow_plan() {
    let root = TempDir::new().unwrap();
    let dir = write_powerup(
        &root,
        "flow",
        "name: flow\nversion: 0.1.0\ndescription: Test flow\nkind: flow\nflow:\n  steps:\n    - id: first\n      needs: []\n      command: \"echo first\"\n    - id: second\n      needs: [first]\n      command: \"echo second\"\n",
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let plan = plan_powerup(&powerup, InputValues::new(), None).unwrap();

    assert_eq!(plan.steps[0].needs.as_deref(), Some([].as_slice()));
    assert_eq!(
        plan.steps[1].needs.as_deref(),
        Some(["first".to_owned()].as_slice())
    );
}
