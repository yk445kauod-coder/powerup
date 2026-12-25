#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::fs;
use std::path::Path;

use powerup_core::{
    Error, InputKind, InputSpec, InputValues, LoadedPowerup, RunOptions, resolve_inputs,
    run_powerup,
};
use tempfile::tempdir;

use common::{string_input, write_manifest};

fn loaded(dir: &Path, command: &str, inputs: Vec<InputSpec>) -> LoadedPowerup {
    let root = write_manifest(&dir.join("hello-powerup"), "hello-powerup", command, inputs);
    LoadedPowerup::load(&root).unwrap()
}

fn input_values(pairs: &[(&str, &str)]) -> InputValues {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn resolves_defaults_and_overrides() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "echo {{who}}",
        vec![string_input("who", false, Some("world"))],
    );

    let values = resolve_inputs(powerup.manifest(), &InputValues::new()).unwrap();
    assert_eq!(values.get("who").map(String::as_str), Some("world"));

    let values = resolve_inputs(powerup.manifest(), &input_values(&[("who", "there")])).unwrap();
    assert_eq!(values.get("who").map(String::as_str), Some("there"));
}

#[test]
fn optional_inputs_without_defaults_become_empty() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "echo {{note}}",
        vec![string_input("note", false, None)],
    );
    let values = resolve_inputs(powerup.manifest(), &InputValues::new()).unwrap();
    assert_eq!(values.get("note").map(String::as_str), Some(""));
}

#[test]
fn required_inputs_must_be_provided() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "echo {{who}}",
        vec![string_input("who", true, None)],
    );
    let error = resolve_inputs(powerup.manifest(), &InputValues::new()).unwrap_err();
    match error {
        Error::MissingInput { name, powerup } => {
            assert_eq!(name, "who");
            assert_eq!(powerup, "hello-powerup");
        }
        other => panic!("expected missing input, got {other}"),
    }
}

#[test]
fn unknown_inputs_are_rejected_with_the_accepted_list() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "echo hi",
        vec![string_input("who", false, Some("world"))],
    );
    let error = resolve_inputs(powerup.manifest(), &input_values(&[("typo", "x")])).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("unknown input `typo`"), "{message}");
    assert!(message.contains("who"), "{message}");
}

#[test]
fn typed_inputs_are_validated_and_normalized() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "echo {{count}}",
        vec![InputSpec {
            name: "count".to_owned(),
            kind: InputKind::Integer,
            required: false,
            default: None,
            description: String::new(),
            choices: vec![
                serde_yaml::Value::Number(serde_yaml::Number::from(1)),
                serde_yaml::Value::Number(serde_yaml::Number::from(2)),
            ],
        }],
    );

    let values = resolve_inputs(powerup.manifest(), &input_values(&[("count", "02")])).unwrap();
    assert_eq!(values.get("count").map(String::as_str), Some("2"));

    let error = resolve_inputs(powerup.manifest(), &input_values(&[("count", "3")])).unwrap_err();
    assert!(error.to_string().contains("not one of"), "{error}");
}

#[cfg(unix)]
#[tokio::test]
async fn runs_a_command_and_captures_stdout() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "echo Hello, {{who}}!",
        vec![string_input("who", false, Some("world"))],
    );

    let outcome = run_powerup(
        &powerup,
        RunOptions::captured(input_values(&[("who", "Rust")])),
    )
    .await
    .unwrap();

    assert!(outcome.success());
    assert_eq!(outcome.exit_code(), Some(0));
    assert_eq!(outcome.code_or_1(), 0);
    assert_eq!(outcome.stdout.as_deref(), Some("Hello, Rust!\n"));
    assert_eq!(outcome.stderr.as_deref(), Some(""));
    assert_eq!(outcome.command, vec!["echo", "Hello,", "Rust!"]);
}

#[cfg(unix)]
#[tokio::test]
async fn keeps_input_values_as_single_arguments() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "printf '<%s>' {{who}}",
        vec![string_input("who", false, None)],
    );

    let outcome = run_powerup(
        &powerup,
        RunOptions::captured(input_values(&[("who", "big world")])),
    )
    .await
    .unwrap();

    assert_eq!(outcome.stdout.as_deref(), Some("<big world>"));
}

#[cfg(unix)]
#[tokio::test]
async fn empty_optional_values_are_still_arguments() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "printf '<%s>' {{note}}",
        vec![string_input("note", false, None)],
    );
    let outcome = run_powerup(&powerup, RunOptions::captured(InputValues::new()))
        .await
        .unwrap();
    assert_eq!(outcome.stdout.as_deref(), Some("<>"));
}

#[cfg(unix)]
#[tokio::test]
async fn propagates_the_exit_code() {
    let dir = tempdir().unwrap();
    let powerup = loaded(dir.path(), "sh -c \"exit 7\"", Vec::new());

    let outcome = run_powerup(&powerup, RunOptions::captured(InputValues::new()))
        .await
        .unwrap();

    assert!(!outcome.success());
    assert_eq!(outcome.exit_code(), Some(7));
    assert_eq!(outcome.code_or_1(), 7);
    assert_eq!(outcome.signal(), None);
}

#[cfg(unix)]
#[tokio::test]
async fn captures_stderr_and_nonzero_exit() {
    let dir = tempdir().unwrap();
    let powerup = loaded(dir.path(), "sh -c \"printf oops >&2; exit 3\"", Vec::new());

    let outcome = run_powerup(&powerup, RunOptions::captured(InputValues::new()))
        .await
        .unwrap();

    assert_eq!(outcome.exit_code(), Some(3));
    assert_eq!(outcome.stdout.as_deref(), Some(""));
    assert_eq!(outcome.stderr.as_deref(), Some("oops"));
}

#[cfg(unix)]
#[tokio::test]
async fn runs_in_the_requested_directory_without_capturing() {
    let dir = tempdir().unwrap();
    let work = dir.path().join("work");
    fs::create_dir(&work).unwrap();
    let powerup = loaded(dir.path(), "sh -c \"printf done > out.txt\"", Vec::new());

    let mut options = RunOptions::new(InputValues::new());
    options.cwd = Some(work.clone());
    let outcome = run_powerup(&powerup, options).await.unwrap();

    assert!(outcome.success());
    assert!(outcome.stdout.is_none());
    assert!(outcome.stderr.is_none());
    assert_eq!(fs::read_to_string(work.join("out.txt")).unwrap(), "done");
}

#[cfg(unix)]
#[tokio::test]
async fn exposes_powerup_environment_variables() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "sh -c \"printf %s:%s:%s \\\"$POWERUP_NAME\\\" \\\"$POWERUP_INPUT_WHO\\\" \\\"$POWERUP_INPUT_USER_NAME\\\"\"",
        vec![
            string_input("who", false, Some("world")),
            string_input("user-name", false, Some("agent")),
        ],
    );

    let outcome = run_powerup(
        &powerup,
        RunOptions::captured(input_values(&[("who", "Rust")])),
    )
    .await
    .unwrap();

    assert_eq!(outcome.stdout.as_deref(), Some("hello-powerup:Rust:agent"));
}

#[cfg(unix)]
#[tokio::test]
async fn survives_values_with_quotes_and_newlines() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "printf '%s' {{value}}",
        vec![string_input("value", true, None)],
    );
    let value = "a b\"c'd$e\nf";

    let outcome = run_powerup(
        &powerup,
        RunOptions::captured(input_values(&[("value", value)])),
    )
    .await
    .unwrap();

    assert_eq!(outcome.stdout.as_deref(), Some(value));
}

#[cfg(unix)]
#[tokio::test]
async fn reports_a_missing_executable() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "powerup-definitely-not-a-command-xyz",
        Vec::new(),
    );

    let error = run_powerup(&powerup, RunOptions::captured(InputValues::new()))
        .await
        .unwrap_err();
    match error {
        Error::Spawn { program, .. } => {
            assert!(program.contains("powerup-definitely-not-a-command-xyz"));
        }
        other => panic!("expected spawn error, got {other}"),
    }
}

#[cfg(windows)]
#[tokio::test]
async fn runs_shell_builtins_on_windows() {
    let dir = tempdir().unwrap();
    let powerup = loaded(
        dir.path(),
        "echo Hello, {{who}}!",
        vec![string_input("who", false, Some("world"))],
    );

    let outcome = run_powerup(&powerup, RunOptions::captured(InputValues::new()))
        .await
        .unwrap();
    assert!(outcome.success());
    assert!(
        outcome
            .stdout
            .as_deref()
            .unwrap_or("")
            .contains("Hello, world!")
    );
}

#[test]
fn run_options_builders_keep_inputs() {
    let inputs = input_values(&[("who", "world")]);
    let options = RunOptions::new(inputs.clone());
    assert_eq!(options.inputs, inputs);
    assert!(!options.capture);
    assert!(options.cwd.is_none());

    let captured = RunOptions::captured(inputs.clone());
    assert_eq!(captured.inputs, inputs);
    assert!(captured.capture);
}

fn loaded_yaml(dir: &Path, name: &str, yaml: &str) -> LoadedPowerup {
    let root = dir.join(name);
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("powerup.yaml"), yaml).unwrap();
    fs::write(
        root.join("POWERUP.md"),
        format!("# {name}\n\nTest powerup.\n"),
    )
    .unwrap();
    LoadedPowerup::load(&root).unwrap()
}

#[cfg(unix)]
#[tokio::test]
async fn renders_run_env_values_with_inputs() {
    let dir = tempdir().unwrap();
    let powerup = loaded_yaml(
        dir.path(),
        "env-powerup",
        r#"name: env-powerup
version: 0.1.0
description: Renders env values
inputs:
  - name: who
    type: string
    default: world
run:
  command: sh -c "echo $GREETING"
  env:
    GREETING: "Hello, {{who}}!"
"#,
    );

    let outcome = run_powerup(
        &powerup,
        RunOptions::captured(input_values(&[("who", "env")])),
    )
    .await
    .unwrap();
    assert!(outcome.success());
    assert_eq!(outcome.stdout.as_deref(), Some("Hello, env!\n"));
}

#[cfg(unix)]
#[tokio::test]
async fn enforces_the_declared_timeout() {
    let dir = tempdir().unwrap();
    let powerup = loaded_yaml(
        dir.path(),
        "slow-powerup",
        r#"name: slow-powerup
version: 0.1.0
description: Enforces a timeout
run:
  command: sh -c "sleep 5"
  timeout_seconds: 1
"#,
    );

    let error = run_powerup(&powerup, RunOptions::captured(InputValues::new()))
        .await
        .unwrap_err();
    assert!(
        matches!(error, Error::Timeout { seconds: 1, .. }),
        "{error}"
    );
}

#[tokio::test]
async fn run_cwd_can_use_the_powerup_directory() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("cwd-powerup");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        "name: cwd-powerup\nversion: 0.1.0\ndescription: cwd test\ninputs: []\nrun:\n  command: 'cat marker.txt'\n  cwd: powerup\n",
    )
    .unwrap();
    fs::write(root.join("POWERUP.md"), "# cwd-powerup\n\nDocs.\n").unwrap();
    fs::write(root.join("marker.txt"), "inside\n").unwrap();

    let powerup = LoadedPowerup::load(&root).unwrap();
    let outcome = run_powerup(&powerup, RunOptions::captured(InputValues::new()))
        .await
        .unwrap();
    assert!(outcome.success());
    assert_eq!(outcome.stdout.as_deref(), Some("inside\n"));
}
