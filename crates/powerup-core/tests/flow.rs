#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use powerup_core::{InputValues, LoadedPowerup, RunOptions, run_flow};
use tempfile::TempDir;

fn write_flow(root: &TempDir, body: &str) -> std::path::PathBuf {
    let dir = root.path().join("flow");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("powerup.yaml"),
        format!(
            "name: flow\nversion: 0.1.0\ndescription: test flow\nkind: flow\ninputs:\n  - name: who\n    default: world\n  - name: mode\n    default: csv\n{body}"
        ),
    )
    .unwrap();
    fs::write(dir.join("POWERUP.md"), "# flow\n\nTest flow.\n").unwrap();
    dir
}

#[cfg(unix)]
fn failing_command(code: u8) -> String {
    format!("sh -c 'exit {code}'")
}

#[cfg(windows)]
fn failing_command(code: u8) -> String {
    format!("cmd /C exit {code}")
}

fn captured(who: &str, mode: &str) -> RunOptions {
    RunOptions::captured(InputValues::from([
        ("who".to_owned(), who.to_owned()),
        ("mode".to_owned(), mode.to_owned()),
    ]))
}

#[tokio::test]
async fn runs_steps_and_passes_captured_output_forward() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        r#"flow:
  steps:
    - id: first
      command: "echo alpha"
    - id: second
      command: "echo {{steps.first.stdout}}-{{who}}"
  output: "{{steps.second.stdout}}"
"#,
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("Rust", "csv"), None)
        .await
        .unwrap();

    assert!(outcome.success);
    assert!(outcome.output.contains("alpha"));
    assert!(outcome.output.contains("-Rust"));
    assert_eq!(outcome.steps.len(), 2);
    assert!(outcome.steps.iter().all(|step| step.success));
}

#[tokio::test]
async fn skips_a_step_when_its_condition_is_false() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        r#"flow:
  steps:
    - id: csv
      when: "{{mode}} == csv"
      command: "echo csv"
    - id: always
      command: "echo done"
  output: "{{steps.csv.success}}|{{steps.always.stdout}}"
"#,
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "json"), None)
        .await
        .unwrap();

    assert!(outcome.success);
    assert!(outcome.steps[0].skipped);
    assert!(outcome.output.starts_with("true|"));
    assert!(outcome.output.contains("done"));
}

#[tokio::test]
async fn a_failing_step_stops_the_flow_and_keeps_its_exit_code() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        &format!(
            r#"flow:
  steps:
    - id: fail
      command: "{}"
    - id: never
      command: "echo never"
"#,
            failing_command(7)
        ),
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();

    assert!(!outcome.success);
    assert_eq!(outcome.exit_code(), 7);
    assert_eq!(outcome.steps.len(), 1);
    assert!(!outcome.steps[0].success);
}

#[tokio::test]
async fn continue_on_error_runs_later_steps_but_still_reports_failure() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        &format!(
            r#"flow:
  steps:
    - id: fail
      continue_on_error: true
      command: "{}"
    - id: later
      command: "echo later"
  output: "{{steps.later.stdout}}"
"#,
            failing_command(3)
        ),
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();

    assert!(!outcome.success);
    assert_eq!(outcome.steps.len(), 2);
    assert!(outcome.steps[1].success);
    assert!(outcome.output.contains("later"));
}

#[tokio::test]
async fn a_step_can_run_a_child_powerup_by_relative_path() {
    let root = TempDir::new().unwrap();
    let child = root.path().join("child");
    fs::create_dir_all(&child).unwrap();
    fs::write(
        child.join("powerup.yaml"),
        "name: child\nversion: 0.1.0\ndescription: child\ninputs:\n  - name: who\n    required: true\nrun:\n  command: 'echo hello-{{who}}'\n",
    )
    .unwrap();
    fs::write(child.join("POWERUP.md"), "# child\n\nChild.\n").unwrap();
    let dir = write_flow(
        &root,
        r#"flow:
  steps:
    - id: child
      powerup: ../child
      inputs:
        who: "{{who}}"
  output: "{{steps.child.stdout}}"
"#,
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("Rust", "csv"), None)
        .await
        .unwrap();

    assert!(outcome.success);
    assert!(outcome.output.contains("hello-Rust"));
    assert_eq!(outcome.steps[0].kind, "powerup");
}

#[tokio::test]
async fn stops_runaway_flow_nesting() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        r#"flow:
  steps:
    - id: child
      powerup: ../child
"#,
    );
    let child = root.path().join("child");
    fs::create_dir_all(&child).unwrap();
    fs::write(
        child.join("powerup.yaml"),
        "name: child\nversion: 0.1.0\ndescription: child\nkind: flow\nflow:\n  steps:\n    - id: parent\n      powerup: ../flow\n",
    )
    .unwrap();
    fs::write(child.join("POWERUP.md"), "# child\n\nChild.\n").unwrap();

    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();
    assert!(!outcome.success);
    let error = outcome.steps[0].error.as_deref().unwrap_or_default();
    assert!(error.contains("maximum nesting depth"), "{error}");
}

#[tokio::test]
async fn retries_a_failing_step_until_attempts_are_exhausted() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        &format!(
            r#"flow:
  steps:
    - id: fail
      retry:
        attempts: 3
        delay_ms: 1
        backoff: 1.0
      command: "{}"
"#,
            failing_command(7)
        ),
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();

    assert!(!outcome.success);
    assert_eq!(outcome.exit_code(), 7);
    assert_eq!(outcome.steps[0].attempts, 3);
    assert!(!outcome.steps[0].success);
}

#[cfg(unix)]
#[tokio::test]
async fn retry_succeeds_and_exposes_the_attempt_count_to_later_steps() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        r#"flow:
  steps:
    - id: flaky
      cwd: powerup
      retry:
        attempts: 2
        delay_ms: 1
        backoff: 1.0
      command: "sh -c 'if [ -f retry-marker ]; then echo recovered; else touch retry-marker; exit 9; fi'"
  output: "{{steps.flaky.attempts}}|{{steps.flaky.stdout}}"
"#,
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();

    assert!(outcome.success);
    assert_eq!(outcome.steps[0].attempts, 2);
    assert_eq!(outcome.output, "2|recovered\n");
}

#[cfg(unix)]
#[tokio::test]
async fn independent_needs_run_concurrently() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        r#"flow:
  steps:
    - id: first
      needs: []
      command: "sh -c 'sleep 0.6; echo first'"
    - id: second
      needs: []
      command: "sh -c 'sleep 0.6; echo second'"
  output: "{{steps.first.stdout}}{{steps.second.stdout}}"
"#,
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let started = std::time::Instant::now();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();
    let elapsed = started.elapsed();

    assert!(outcome.success, "{:?}", outcome.steps);
    assert!(outcome.output.contains("first"));
    assert!(outcome.output.contains("second"));
    assert!(
        elapsed < std::time::Duration::from_millis(1100),
        "independent steps took {elapsed:?}; expected concurrent execution"
    );
}

#[tokio::test]
async fn needs_gates_a_step_on_multiple_earlier_steps() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        r#"flow:
  steps:
    - id: left
      needs: []
      command: "echo left"
    - id: right
      needs: []
      command: "echo right"
    - id: join
      needs: [left, right]
      command: "echo {{steps.left.stdout}}-{{steps.right.stdout}}"
  output: "{{steps.join.stdout}}"
"#,
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();

    assert!(outcome.success, "{:?}", outcome.steps);
    assert!(outcome.output.contains("left"));
    assert!(outcome.output.contains("right"));
}

#[tokio::test]
async fn a_failed_dependency_blocks_its_dependent_step() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        &format!(
            r#"flow:
  steps:
    - id: fail
      needs: []
      command: "{}"
    - id: dependent
      needs: [fail]
      command: "echo should-not-run"
    - id: independent
      needs: []
      command: "echo independent"
"#,
            failing_command(5)
        ),
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();

    assert!(!outcome.success);
    assert_eq!(outcome.exit_code(), 5);
    let dependent = outcome
        .steps
        .iter()
        .find(|step| step.id == "dependent")
        .unwrap();
    assert!(dependent.skipped);
    assert!(!dependent.success);
    assert!(
        dependent
            .error
            .as_deref()
            .unwrap_or_default()
            .contains("fail")
    );
}

#[tokio::test]
async fn continue_on_error_allows_a_dependent_step_to_run() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        &format!(
            r#"flow:
  steps:
    - id: fail
      needs: []
      continue_on_error: true
      command: "{}"
    - id: dependent
      needs: [fail]
      command: "echo after-failure"
  output: "{{{{steps.dependent.stdout}}}}"
"#,
            failing_command(4)
        ),
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();

    assert!(!outcome.success);
    let dependent = outcome
        .steps
        .iter()
        .find(|step| step.id == "dependent")
        .unwrap();
    assert!(dependent.success);
    assert!(!dependent.skipped);
    assert!(outcome.output.contains("after-failure"));
}

#[tokio::test]
async fn transitive_dependencies_are_available_to_dependent_steps() {
    let root = TempDir::new().unwrap();
    let dir = write_flow(
        &root,
        r#"flow:
  steps:
    - id: first
      needs: []
      command: "echo alpha"
    - id: second
      needs: [first]
      command: "echo {{steps.first.stdout}}"
    - id: third
      needs: [second]
      command: "echo {{steps.first.stdout}}{{steps.second.stdout}}"
  output: "{{steps.third.stdout}}"
"#,
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let outcome = run_flow(&powerup, captured("world", "csv"), None)
        .await
        .unwrap();

    assert!(outcome.success, "{:?}", outcome.steps);
    assert!(outcome.output.contains("alpha"));
    assert_eq!(outcome.output.matches("alpha").count(), 2);
}
