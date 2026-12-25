#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

struct Sandbox {
    root: TempDir,
}

impl Sandbox {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        Self { root }
    }

    fn project(&self) -> &Path {
        self.root.path()
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn cmd(&self) -> Command {
        let mut command = Command::cargo_bin("trick").unwrap();
        command
            .current_dir(self.project())
            .env("TRICKS_HOME", self.home())
            .env("NO_COLOR", "1");
        command
    }
}

fn write_local(sandbox: &Sandbox, name: &str, command: &str, inputs: &str) -> PathBuf {
    let root = sandbox.project().join("tricks").join(name);
    fs::create_dir_all(&root).unwrap();
    let yaml = format!(
        "name: {name}\nversion: 0.1.0\ndescription: Says hello\nauthor: ''\ntags: []\ninputs:\n{inputs}\nrun:\n  command: {}\n",
        yaml_quote(command)
    );
    fs::write(root.join("trick.yaml"), yaml).unwrap();
    fs::write(
        root.join("TRICK.md"),
        format!("# {name}\n\nSays hello to someone.\n"),
    )
    .unwrap();
    root
}

fn yaml_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

const WHO_INPUT: &str =
    "  - name: who\n    type: string\n    required: false\n    default: world\n";
const REQUIRED_WHO: &str = "  - name: who\n    type: string\n    required: true\n";
const NO_INPUTS: &str = "  []\n";

#[test]
fn new_creates_a_valid_runnable_trick() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .args(["new", "hello-trick"])
        .assert()
        .success()
        .stdout(predicate::str::contains("created hello-trick"));

    let root = sandbox.project().join("hello-trick");
    assert!(root.join("trick.yaml").is_file());
    assert!(root.join("TRICK.md").is_file());
    let yaml = fs::read_to_string(root.join("trick.yaml")).unwrap();
    assert!(yaml.contains("name: hello-trick"));
    let doc = fs::read_to_string(root.join("TRICK.md")).unwrap();
    assert!(doc.starts_with("# hello-trick\n"));

    sandbox
        .cmd()
        .args(["validate", "hello-trick"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args(["run", "hello-trick"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello from hello-trick!"));
}

#[test]
fn new_refuses_to_overwrite_an_existing_directory() {
    let sandbox = Sandbox::new();
    fs::create_dir(sandbox.project().join("hello-trick")).unwrap();

    sandbox
        .cmd()
        .args(["new", "hello-trick"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("already exists"));
}

#[test]
fn new_rejects_invalid_names() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .args(["new", "BadName"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("invalid trick name"));
    assert!(!sandbox.project().join("BadName").exists());
}

#[test]
fn list_is_friendly_when_empty() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("No tricks found"));
}

#[test]
fn list_shows_local_and_installed_tricks() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "alpha", "echo alpha", NO_INPUTS);
    write_local(&sandbox, "beta", "echo beta", NO_INPUTS);

    sandbox
        .cmd()
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("alpha"))
        .stdout(predicate::str::contains("beta"))
        .stdout(predicate::str::contains("local"))
        .stdout(predicate::str::contains("2 tricks"));
}

#[test]
fn list_reports_broken_tricks_without_failing() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "good", "echo good", NO_INPUTS);
    let broken = sandbox.project().join("tricks").join("broken");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("trick.yaml"), "name: [bad\n").unwrap();
    fs::write(broken.join("TRICK.md"), "# broken\n").unwrap();

    sandbox
        .cmd()
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("good"))
        .stderr(predicate::str::contains("warning:"))
        .stderr(predicate::str::contains("broken"));
}

#[test]
fn show_prints_metadata_inputs_and_documentation() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-trick", "echo Hello, {{who}}!", WHO_INPUT);

    sandbox
        .cmd()
        .args(["show", "hello-trick"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello-trick"))
        .stdout(predicate::str::contains("Source"))
        .stdout(predicate::str::contains("default: world"))
        .stdout(predicate::str::contains("echo Hello, {{who}}!"))
        .stdout(predicate::str::contains("TRICK.md"))
        .stdout(predicate::str::contains("# hello-trick"));
}

#[test]
fn show_reports_unknown_tricks() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .args(["show", "missing-trick"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("was not found"))
        .stderr(predicate::str::contains("tricks"));
}

#[test]
fn validate_reports_a_missing_path() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .args(["validate", "nope"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("path does not exist"));
}

#[test]
fn validate_accepts_warnings() {
    let sandbox = Sandbox::new();
    let root = sandbox.project().join("tricks").join("hello-trick");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("trick.yaml"),
        "name: hello-trick\nversion: 0.1.0\ndescription: hi\nrun:\n  command: 'echo hi'\n",
    )
    .unwrap();
    fs::write(root.join("TRICK.md"), "No heading here.\n").unwrap();

    sandbox
        .cmd()
        .args(["validate", "tricks/hello-trick"])
        .assert()
        .success()
        .stdout(predicate::str::contains("is valid"))
        .stdout(predicate::str::contains("warning"));
}

#[test]
fn validate_fails_on_errors_with_clear_messages() {
    let sandbox = Sandbox::new();
    let root = sandbox.project().join("broken");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("trick.yaml"),
        "name: Bad\nversion: nope\ndescription: ''\nrun:\n  command: ''\n",
    )
    .unwrap();

    sandbox
        .cmd()
        .args(["validate", "broken"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("is invalid"))
        .stdout(predicate::str::contains("name `Bad` is invalid"))
        .stdout(predicate::str::contains("semantic versioning"))
        .stdout(predicate::str::contains("TRICK.md"));
}

#[test]
fn run_uses_defaults_and_inputs() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-trick", "echo Hello, {{who}}!", WHO_INPUT);

    sandbox
        .cmd()
        .args(["run", "hello-trick"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, world!"));

    sandbox
        .cmd()
        .args(["run", "hello-trick", "--input", "who=Rust"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, Rust!"));

    sandbox
        .cmd()
        .args(["run", "hello-trick", "-i", "who=a=b"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, a=b!"));
}

#[test]
fn run_reports_missing_required_inputs() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-trick", "echo {{who}}", REQUIRED_WHO);

    sandbox
        .cmd()
        .args(["run", "hello-trick"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("missing required input `who`"));
}

#[test]
fn run_rejects_unknown_and_duplicate_inputs() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-trick", "echo {{who}}", WHO_INPUT);

    sandbox
        .cmd()
        .args(["run", "hello-trick", "-i", "typo=x"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("unknown input `typo`"));

    sandbox
        .cmd()
        .args(["run", "hello-trick", "-i", "who=a", "-i", "who=b"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("more than once"));

    sandbox
        .cmd()
        .args(["run", "hello-trick", "-i", "who"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("KEY=VALUE"));
}

#[cfg(unix)]
#[test]
fn run_propagates_the_exit_code() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "exit-trick", "sh -c \"exit 7\"", NO_INPUTS);

    sandbox.cmd().args(["run", "exit-trick"]).assert().code(7);
}

#[cfg(unix)]
#[test]
fn run_reports_a_missing_executable() {
    let sandbox = Sandbox::new();
    write_local(
        &sandbox,
        "missing-bin",
        "trick-cli-no-such-binary-xyz",
        NO_INPUTS,
    );

    sandbox
        .cmd()
        .args(["run", "missing-bin"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("could not start command"));
}

#[test]
fn install_copies_a_trick_and_requires_force_to_replace() {
    let sandbox = Sandbox::new();
    let source = write_local(&sandbox, "hello-trick", "echo Hello, {{who}}!", WHO_INPUT);

    sandbox
        .cmd()
        .args(["install", source.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("installed"))
        .stdout(predicate::str::contains("hello-trick"));

    let installed = sandbox.home().join("tricks").join("hello-trick");
    assert!(installed.join("trick.yaml").is_file());
    assert!(installed.join("TRICK.md").is_file());

    sandbox
        .cmd()
        .arg("list")
        .assert()
        .success()
        .stdout(predicate::str::contains("installed"));

    sandbox
        .cmd()
        .args(["install", source.to_str().unwrap()])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("--force"));

    sandbox
        .cmd()
        .args(["install", source.to_str().unwrap(), "--force"])
        .assert()
        .success()
        .stdout(predicate::str::contains("replaced"));
}

#[test]
fn install_validates_the_source() {
    let sandbox = Sandbox::new();
    let root = sandbox.project().join("broken");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("trick.yaml"), "name: [bad\n").unwrap();
    fs::write(root.join("TRICK.md"), "# broken\n").unwrap();

    sandbox
        .cmd()
        .args(["install", "broken"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("invalid"));
}

#[test]
fn doctor_checks_environment_storage_and_settings() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .arg("doctor")
        .assert()
        .success()
        .stdout(predicate::str::contains("tricks doctor"))
        .stdout(predicate::str::contains("Environment"))
        .stdout(predicate::str::contains("Storage"))
        .stdout(predicate::str::contains("Settings"))
        .stdout(predicate::str::contains("TRICKS_HOME"))
        .stdout(predicate::str::contains("MCP transport"));
}

#[test]
fn doctor_fails_when_the_storage_base_is_a_file() {
    let sandbox = Sandbox::new();
    fs::write(sandbox.home(), "not a directory").unwrap();

    sandbox
        .cmd()
        .arg("doctor")
        .assert()
        .code(1)
        .stdout(predicate::str::contains("failure"));
}

#[test]
fn help_lists_every_command() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("new"))
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("show"))
        .stdout(predicate::str::contains("validate"))
        .stdout(predicate::str::contains("run"))
        .stdout(predicate::str::contains("install"))
        .stdout(predicate::str::contains("doctor"))
        .stdout(predicate::str::contains("mcp"));
}

#[test]
fn version_is_reported() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn checked_in_example_validates_and_runs() {
    let sandbox = Sandbox::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("hello-trick");

    sandbox
        .cmd()
        .args(["validate", example.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("is valid"));

    sandbox
        .cmd()
        .args(["run", example.to_str().unwrap(), "--input", "who=Rust"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, Rust!"));
}
