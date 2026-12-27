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
        let mut command = Command::cargo_bin("powerup").unwrap();
        command
            .current_dir(self.project())
            .env("POWERUP_HOME", self.home())
            .env("NO_COLOR", "1");
        command
    }
}

fn file_url(path: &Path) -> String {
    #[cfg(windows)]
    {
        format!("file:///{}", path.display().to_string().replace('\\', "/"))
    }
    #[cfg(not(windows))]
    {
        format!("file://{}", path.display())
    }
}

fn write_local(sandbox: &Sandbox, name: &str, command: &str, inputs: &str) -> PathBuf {
    let root = sandbox.project().join("powerups").join(name);
    fs::create_dir_all(&root).unwrap();
    let yaml = format!(
        "name: {name}\nversion: 0.1.0\ndescription: Says hello\nauthor: ''\ntags: []\ninputs:\n{inputs}\nrun:\n  command: {}\n",
        yaml_quote(command)
    );
    fs::write(root.join("powerup.yaml"), yaml).unwrap();
    fs::write(
        root.join("POWERUP.md"),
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
fn new_creates_a_valid_runnable_powerup() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .args(["new", "hello-powerup"])
        .assert()
        .success()
        .stdout(predicate::str::contains("created hello-powerup"));

    let root = sandbox.project().join("hello-powerup");
    assert!(root.join("powerup.yaml").is_file());
    assert!(root.join("POWERUP.md").is_file());
    let yaml = fs::read_to_string(root.join("powerup.yaml")).unwrap();
    assert!(yaml.contains("name: hello-powerup"));
    let doc = fs::read_to_string(root.join("POWERUP.md")).unwrap();
    assert!(doc.starts_with("---\nname: hello-powerup\n"));
    assert!(doc.contains("# hello-powerup\n"));
    assert!(root.join("tests/hello.yaml").is_file());

    sandbox
        .cmd()
        .args(["validate", "hello-powerup"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args(["test", "hello-powerup"])
        .assert()
        .success()
        .stdout(predicate::str::contains("1 passed"));

    sandbox
        .cmd()
        .args(["run", "hello-powerup"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello from hello-powerup!"));
}

#[test]
fn new_accepts_a_catalog_category() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .args([
            "new",
            "review-helper",
            "--skill",
            "--category",
            "engineering",
        ])
        .assert()
        .success();
    let yaml = fs::read_to_string(sandbox.project().join("review-helper/powerup.yaml")).unwrap();
    assert!(yaml.contains("category: engineering"));
    sandbox
        .cmd()
        .args(["validate", "review-helper"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args(["new", "bad-category", "--category", "Not A Category"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("invalid category"));
}

#[test]
fn new_refuses_to_overwrite_an_existing_directory() {
    let sandbox = Sandbox::new();
    fs::create_dir(sandbox.project().join("hello-powerup")).unwrap();

    sandbox
        .cmd()
        .args(["new", "hello-powerup"])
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
        .stderr(predicate::str::contains("invalid powerup name"));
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
        .stdout(predicate::str::contains("No powerups found"));
}

#[test]
fn list_shows_local_and_installed_powerups() {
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
        .stdout(predicate::str::contains("2 powerups"));
}

#[test]
fn list_reports_broken_powerups_without_failing() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "good", "echo good", NO_INPUTS);
    let broken = sandbox.project().join("powerups").join("broken");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("powerup.yaml"), "name: [bad\n").unwrap();
    fs::write(broken.join("POWERUP.md"), "# broken\n").unwrap();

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
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    sandbox
        .cmd()
        .args(["show", "hello-powerup"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello-powerup"))
        .stdout(predicate::str::contains("Source"))
        .stdout(predicate::str::contains("default: world"))
        .stdout(predicate::str::contains("echo Hello, {{who}}!"))
        .stdout(predicate::str::contains("POWERUP.md"))
        .stdout(predicate::str::contains("# hello-powerup"));
}

#[test]
fn show_reports_unknown_powerups() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .args(["show", "missing-powerup"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("was not found"))
        .stderr(predicate::str::contains("powerups"));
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
    let root = sandbox.project().join("powerups").join("hello-powerup");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        "name: hello-powerup\nversion: 0.1.0\ndescription: hi\nrun:\n  command: 'echo hi'\n",
    )
    .unwrap();
    fs::write(root.join("POWERUP.md"), "No heading here.\n").unwrap();

    sandbox
        .cmd()
        .args(["validate", "powerups/hello-powerup"])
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
        root.join("powerup.yaml"),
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
        .stdout(predicate::str::contains("POWERUP.md"));
}

#[test]
fn run_uses_defaults_and_inputs() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    sandbox
        .cmd()
        .args(["run", "hello-powerup"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, world!"));

    sandbox
        .cmd()
        .args(["run", "hello-powerup", "--input", "who=Rust"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, Rust!"));

    sandbox
        .cmd()
        .args(["run", "hello-powerup", "-i", "who=a=b"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, a=b!"));
}

#[test]
fn run_reports_missing_required_inputs() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo {{who}}", REQUIRED_WHO);

    sandbox
        .cmd()
        .args(["run", "hello-powerup"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("missing required input `who`"));
}

#[test]
fn run_rejects_unknown_and_duplicate_inputs() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo {{who}}", WHO_INPUT);

    sandbox
        .cmd()
        .args(["run", "hello-powerup", "-i", "typo=x"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("unknown input `typo`"));

    sandbox
        .cmd()
        .args(["run", "hello-powerup", "-i", "who=a", "-i", "who=b"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("more than once"));

    sandbox
        .cmd()
        .args(["run", "hello-powerup", "-i", "who"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("KEY=VALUE"));
}

#[cfg(unix)]
#[test]
fn run_propagates_the_exit_code() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "exit-powerup", "sh -c \"exit 7\"", NO_INPUTS);

    sandbox.cmd().args(["run", "exit-powerup"]).assert().code(7);
}

#[cfg(unix)]
#[test]
fn run_reports_a_missing_executable() {
    let sandbox = Sandbox::new();
    write_local(
        &sandbox,
        "missing-bin",
        "powerup-cli-no-such-binary-xyz",
        NO_INPUTS,
    );

    sandbox
        .cmd()
        .args(["run", "missing-bin"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("could not start command"));
}

#[cfg(unix)]
#[test]
fn plan_shows_the_command_without_running_it() {
    let sandbox = Sandbox::new();
    let root = write_local(
        &sandbox,
        "marker-powerup",
        "sh -c 'echo ran > marker'",
        NO_INPUTS,
    );

    sandbox
        .cmd()
        .args(["plan", "marker-powerup"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Command"))
        .stdout(predicate::str::contains("echo ran > marker"));

    assert!(
        !root.join("marker").exists(),
        "plan must not execute the command"
    );
}

#[test]
fn plan_json_marks_step_dependent_values_as_dynamic() {
    let sandbox = Sandbox::new();
    write_flow(&sandbox, "greeting-flow");

    sandbox
        .cmd()
        .args(["--json", "plan", "greeting-flow", "--input", "who=Rust"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"dynamic\": true"))
        .stdout(predicate::str::contains("\"id\": \"banner\""))
        .stdout(predicate::str::contains(
            "\"commandTemplate\": \"echo [{{steps.greet.stdout}}]\"",
        ));
}

#[test]
fn plan_rejects_a_skill_with_a_clear_message() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .args(["new", "helper", "--skill"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args(["plan", "helper"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("instruction-only"));
}

#[test]
fn install_copies_a_powerup_and_requires_force_to_replace() {
    let sandbox = Sandbox::new();
    let source = write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    sandbox
        .cmd()
        .args(["install", source.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("installed"))
        .stdout(predicate::str::contains("hello-powerup"))
        .stdout(predicate::str::contains("checksum-verified").not());

    let installed = sandbox.home().join("powerups").join("hello-powerup");
    assert!(installed.join("powerup.yaml").is_file());
    assert!(installed.join("POWERUP.md").is_file());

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
    fs::write(root.join("powerup.yaml"), "name: [bad\n").unwrap();
    fs::write(root.join("POWERUP.md"), "# broken\n").unwrap();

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
        .stdout(predicate::str::contains("powerup doctor"))
        .stdout(predicate::str::contains("Environment"))
        .stdout(predicate::str::contains("Storage"))
        .stdout(predicate::str::contains("Settings"))
        .stdout(predicate::str::contains("POWERUP_HOME"))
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
        .stdout(predicate::str::contains("catalog"))
        .stdout(predicate::str::contains("show"))
        .stdout(predicate::str::contains("validate"))
        .stdout(predicate::str::contains("test"))
        .stdout(predicate::str::contains("run"))
        .stdout(predicate::str::contains("install"))
        .stdout(predicate::str::contains("verify"))
        .stdout(predicate::str::contains("integrate"))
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
        .join("hello-powerup");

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

fn write_skill(sandbox: &Sandbox) -> PathBuf {
    let root = sandbox.project().join("incoming-skill");
    fs::create_dir_all(root.join("scripts")).unwrap();
    fs::write(
        root.join("SKILL.md"),
        "---\nname: code-review\ndescription: Review a diff and cite concrete defects\nmetadata:\n  version: \"1.0.0\"\n---\n# code-review\n\nRead the diff.\n",
    )
    .unwrap();
    fs::write(root.join("scripts").join("check.sh"), "echo ok\n").unwrap();
    root
}

#[test]
fn import_skill_creates_a_skill_powerup() {
    let sandbox = Sandbox::new();
    let source = write_skill(&sandbox);

    sandbox
        .cmd()
        .args(["import", "skill", source.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("imported code-review"));

    let root = sandbox.project().join("code-review");
    assert!(root.join("powerup.yaml").is_file());
    assert!(root.join("POWERUP.md").is_file());
    assert!(root.join("scripts/check.sh").is_file());
    let yaml = fs::read_to_string(root.join("powerup.yaml")).unwrap();
    assert!(yaml.contains("kind: skill"));
    assert!(!yaml.contains("run:"));

    sandbox
        .cmd()
        .args(["show", "code-review"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Kind         skill"))
        .stdout(predicate::str::contains("instruction-only"));
}

#[test]
fn import_skill_reports_missing_frontmatter() {
    let sandbox = Sandbox::new();
    let source = sandbox.project().join("plain.md");
    fs::write(&source, "# no metadata\n").unwrap();

    sandbox
        .cmd()
        .args(["import", "skill", source.to_str().unwrap()])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("YAML frontmatter"));
}

#[test]
fn export_skill_writes_a_skill_directory() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo hi", "  []\n");
    let output = sandbox.project().join("exported-skill");

    sandbox
        .cmd()
        .args([
            "export",
            "skill",
            "hello-powerup",
            "--output",
            output.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("exported hello-powerup"));

    let skill = fs::read_to_string(output.join("SKILL.md")).unwrap();
    assert!(skill.starts_with("---\nname: hello-powerup\n"));
    assert!(skill.contains("description: Says hello"));
    assert!(skill.contains("# hello-powerup"));
}

#[test]
fn new_skill_scaffolds_an_instruction_only_powerup() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .args(["new", "review-helper", "--skill"])
        .assert()
        .success()
        .stdout(predicate::str::contains("created review-helper"));

    let root = sandbox.project().join("review-helper");
    let yaml = fs::read_to_string(root.join("powerup.yaml")).unwrap();
    assert!(yaml.contains("kind: skill"));
    assert!(!yaml.contains("run:"));
    let doc = fs::read_to_string(root.join("POWERUP.md")).unwrap();
    assert!(doc.contains("## When to use"));
    assert!(doc.contains("## Workflow"));

    sandbox
        .cmd()
        .args(["validate", "review-helper"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args(["show", "review-helper"])
        .assert()
        .success()
        .stdout(predicate::str::contains("skill"));
}

#[test]
fn pack_creates_an_archive_that_installs_and_runs() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);
    let archive = sandbox.project().join("dist/hello.powerup.tar.gz");
    fs::create_dir(sandbox.project().join("dist")).unwrap();

    sandbox
        .cmd()
        .args([
            "pack",
            "hello-powerup",
            "--output",
            archive.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("packed hello-powerup"))
        .stdout(predicate::str::contains("checksum:"));
    assert!(powerup_core::pack::checksum_path(&archive).is_file());

    sandbox
        .cmd()
        .args(["install", archive.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("installed hello-powerup"))
        .stdout(predicate::str::contains("checksum-verified").not());

    sandbox
        .cmd()
        .args(["run", "hello-powerup", "--input", "who=pack"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, pack!"));
}

#[test]
fn json_list_returns_the_catalog_as_data() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    let output = sandbox.cmd().args(["--json", "list"]).output().unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["powerups"][0]["name"], "hello-powerup");
    assert_eq!(value["powerups"][0]["scope"], "local");
    assert_eq!(value["powerups"][0]["kind"], "executable");
    assert_eq!(value["problems"].as_array().unwrap().len(), 0);
}

#[test]
fn json_show_returns_manifest_and_documentation() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    let output = sandbox
        .cmd()
        .args(["--json", "show", "hello-powerup"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["name"], "hello-powerup");
    assert_eq!(value["manifest"]["inputs"][0]["name"], "who");
    assert!(
        value["documentation"]
            .as_str()
            .unwrap()
            .contains("hello-powerup")
    );
}

#[test]
fn json_validate_reports_issues_and_exit_code() {
    let sandbox = Sandbox::new();
    let root = sandbox.project().join("broken");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("powerup.yaml"), "name: [broken\n").unwrap();

    let output = sandbox
        .cmd()
        .args(["--json", "validate", root.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["valid"], false);
    assert!(value["errors"].as_u64().unwrap() > 0);
    assert!(!value["issues"].as_array().unwrap().is_empty());
}

#[test]
fn json_doctor_returns_structured_checks() {
    let sandbox = Sandbox::new();
    let output = sandbox.cmd().args(["--json", "doctor"]).output().unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["ok"], true);
    assert!(!value["sections"].as_array().unwrap().is_empty());
}

#[test]
fn json_is_rejected_for_commands_without_json_output() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .args(["--json", "export", "skill", "hello-powerup"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains(
            "--json is supported by new, list, catalog, show, tool, blueprint, capability, run, graph, plan, validate, build, test, pack, install, verify, search, key, sign, integrate and doctor",
        ));
}

#[test]
fn json_run_captures_stdout_and_exit_code() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    let output = sandbox
        .cmd()
        .args(["--json", "run", "hello-powerup", "--input", "who=agent"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["name"], "hello-powerup");
    assert_eq!(value["success"], true);
    assert_eq!(value["exitCode"], 0);
    assert_eq!(value["stdout"], "Hello, agent!\n");
    assert_eq!(value["stderr"], "");
}

#[test]
fn json_run_keeps_the_powerup_exit_code() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "fails", "sh -c \"exit 7\"", NO_INPUTS);

    let output = sandbox
        .cmd()
        .args(["--json", "run", "fails"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(7));
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["success"], false);
    assert_eq!(value["exitCode"], 7);
}

#[test]
fn json_pack_and_install_return_structured_outcomes() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);
    let archive = sandbox.project().join("hello.powerup.tar.gz");

    let output = sandbox
        .cmd()
        .args([
            "--json",
            "pack",
            "hello-powerup",
            "--output",
            archive.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let packed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(packed["name"], "hello-powerup");
    assert_eq!(packed["path"], archive.display().to_string());
    assert!(packed["files"].as_u64().unwrap() >= 2);

    let output = sandbox
        .cmd()
        .args(["--json", "install", archive.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let installed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(installed["name"], "hello-powerup");
    assert_eq!(installed["kind"], "executable");
    assert_eq!(installed["replaced"], false);
    assert_eq!(installed["skill"], false);
}

#[test]
fn json_new_reports_the_scaffolded_files() {
    let sandbox = Sandbox::new();
    let output = sandbox
        .cmd()
        .args(["--json", "new", "agent-kit", "--skill"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["name"], "agent-kit");
    assert_eq!(value["kind"], "skill");
    assert!(
        value["files"]["manifest"]
            .as_str()
            .unwrap()
            .ends_with("powerup.yaml")
    );
    assert!(
        value["files"]["doc"]
            .as_str()
            .unwrap()
            .ends_with("POWERUP.md")
    );
    assert!(value["files"]["test"].is_null());
    assert!(sandbox.project().join("agent-kit/POWERUP.md").is_file());
}

#[test]
fn verify_accepts_a_pack_and_rejects_tampering() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);
    let archive = sandbox.project().join("hello.powerup.tar.gz");
    sandbox
        .cmd()
        .args([
            "pack",
            "hello-powerup",
            "--output",
            archive.to_str().unwrap(),
        ])
        .assert()
        .success();

    sandbox
        .cmd()
        .args(["verify", archive.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("verified").and(predicate::str::contains("checksum:")));

    let mut bytes = fs::read(&archive).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 0xff;
    fs::write(&archive, bytes).unwrap();
    sandbox
        .cmd()
        .args(["verify", archive.to_str().unwrap()])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("checksum mismatch"));
}

#[test]
fn json_verify_returns_the_verified_digest() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);
    let archive = sandbox.project().join("hello.powerup.tar.gz");
    let packed = sandbox
        .cmd()
        .args([
            "--json",
            "pack",
            "hello-powerup",
            "--output",
            archive.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    let packed: serde_json::Value = serde_json::from_slice(&packed.stdout).unwrap();

    let output = sandbox
        .cmd()
        .args(["--json", "verify", archive.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["verified"], true);
    assert_eq!(value["checksum"], packed["checksum"]);
}

#[test]
fn integrate_creates_a_catalog_and_merges_mcp_config() {
    let sandbox = Sandbox::new();
    let config = sandbox.project().join(".mcp.json");
    fs::write(
        &config,
        r#"{"mcpServers":{"other":{"command":"other","args":[]}}}"#,
    )
    .unwrap();

    sandbox
        .cmd()
        .args(["integrate", sandbox.project().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("integrated Powerup"));

    let value: serde_json::Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
    assert_eq!(value["mcpServers"]["other"]["command"], "other");
    assert_eq!(value["mcpServers"]["powerup"]["command"], "powerup");
    assert_eq!(value["mcpServers"]["powerup"]["args"][0], "mcp");
    assert!(sandbox.project().join("powerups").is_dir());
}

#[test]
fn integrate_refuses_to_replace_without_force() {
    let sandbox = Sandbox::new();
    sandbox
        .cmd()
        .args(["integrate", sandbox.project().to_str().unwrap()])
        .assert()
        .success();
    sandbox
        .cmd()
        .args(["integrate", sandbox.project().to_str().unwrap()])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("already configures"));
    sandbox
        .cmd()
        .args(["integrate", sandbox.project().to_str().unwrap(), "--force"])
        .assert()
        .success();
}

#[test]
fn json_integrate_reports_paths_and_update_state() {
    let sandbox = Sandbox::new();
    let output = sandbox
        .cmd()
        .args(["--json", "integrate", sandbox.project().to_str().unwrap()])
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["server"], "powerup");
    assert_eq!(value["updated"], false);
    assert!(value["configPath"].as_str().unwrap().ends_with(".mcp.json"));
}

#[test]
fn wowdgits_skill_example_validates_and_exports() {
    let sandbox = Sandbox::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("wowdgits");
    let output = sandbox.project().join("wowdgits-skill");

    sandbox
        .cmd()
        .args(["validate", example.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("is valid"));

    sandbox
        .cmd()
        .args([
            "export",
            "skill",
            example.to_str().unwrap(),
            "--output",
            output.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("exported"));

    assert!(output.join("SKILL.md").is_file());
    let skill = fs::read_to_string(output.join("SKILL.md")).unwrap();
    assert!(skill.contains("https://wowdgits.pages.dev/mcp"));
    assert!(output.join("scripts/wowdgits-mcp.sh").is_file());
}

#[test]
fn generates_keys_signs_and_verifies_packs() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);
    let archive = sandbox.project().join("hello.powerup.tar.gz");
    let key_output = sandbox
        .cmd()
        .args(["--json", "key", "generate"])
        .output()
        .unwrap();
    assert!(key_output.status.success());
    let key_json: serde_json::Value = serde_json::from_slice(&key_output.stdout).unwrap();
    let public = key_json["publicKey"].as_str().unwrap().to_owned();

    sandbox
        .cmd()
        .args([
            "pack",
            "hello-powerup",
            "--output",
            archive.to_str().unwrap(),
        ])
        .assert()
        .success();
    sandbox
        .cmd()
        .args(["sign", archive.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("signed"));
    sandbox
        .cmd()
        .args([
            "verify",
            archive.to_str().unwrap(),
            "--public-key",
            &public,
            "--require-signature",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("signature:"));

    let signature = powerup_core::signing::signature_path(&archive);
    let mut sidecar: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&signature).unwrap()).unwrap();
    sidecar["signature"] = serde_json::Value::String("00".repeat(64));
    fs::write(&signature, sidecar.to_string()).unwrap();
    sandbox
        .cmd()
        .args(["verify", archive.to_str().unwrap(), "--public-key", &public])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("signature does not match"));
}

#[test]
fn searches_a_local_registry_index() {
    let sandbox = Sandbox::new();
    let index = sandbox.project().join("registry.json");
    fs::write(
        &index,
        r#"{
          "schemaVersion": 1,
          "name": "Test registry",
          "powerups": [{
            "name": "hello-powerup",
            "version": "0.1.0",
            "description": "Says hello",
            "tags": ["demo"],
            "download": "hello.powerup.tar.gz",
            "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
          }]
        }"#,
    )
    .unwrap();
    let registry = index.display().to_string();
    sandbox
        .cmd()
        .args(["--json", "search", "hello", "--registry", &registry])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"count\": 1"))
        .stdout(predicate::str::contains("hello-powerup"));
    sandbox
        .cmd()
        .args(["search", "missing", "--registry", &registry])
        .assert()
        .success()
        .stdout(predicate::str::contains("no powerups matched"));
}

#[test]
fn installs_a_pack_from_a_url_only_with_a_checksum() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);
    let archive = sandbox.project().join("hello.powerup.tar.gz");
    sandbox
        .cmd()
        .args([
            "pack",
            "hello-powerup",
            "--output",
            archive.to_str().unwrap(),
        ])
        .assert()
        .success();
    let url = file_url(&archive);
    sandbox
        .cmd()
        .args(["install", &url])
        .assert()
        .success()
        .stdout(predicate::str::contains("installed hello-powerup"))
        .stdout(predicate::str::contains("verified:"));
    sandbox
        .cmd()
        .args(["run", "hello-powerup", "--input", "who=url"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, url!"));

    let no_sidecar = sandbox.project().join("copy.powerup.tar.gz");
    fs::copy(&archive, &no_sidecar).unwrap();
    sandbox
        .cmd()
        .args(["install", &file_url(&no_sidecar)])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("checksum file"));
}

#[test]
fn installs_a_signed_registry_powerup_by_name() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);
    let archive = sandbox.project().join("hello.powerup.tar.gz");
    sandbox
        .cmd()
        .args([
            "pack",
            "hello-powerup",
            "--output",
            archive.to_str().unwrap(),
        ])
        .assert()
        .success();
    let key_output = sandbox
        .cmd()
        .args(["--json", "key", "generate"])
        .output()
        .unwrap();
    let key_json: serde_json::Value = serde_json::from_slice(&key_output.stdout).unwrap();
    let public = key_json["publicKey"].as_str().unwrap().to_owned();
    sandbox
        .cmd()
        .args(["sign", archive.to_str().unwrap()])
        .assert()
        .success();

    let digest = powerup_core::pack::sha256_file(&archive).unwrap();
    let index = sandbox.project().join("registry.json");
    fs::write(
        &index,
        serde_json::json!({
            "schemaVersion": 1,
            "name": "Signed registry",
            "powerups": [{
                "name": "hello-powerup",
                "version": "0.1.0",
                "description": "Says hello",
                "tags": ["demo"],
                "download": "hello.powerup.tar.gz",
                "sha256": digest,
                "signature": "hello.powerup.tar.gz.sig",
                "publicKey": public,
            }],
        })
        .to_string(),
    )
    .unwrap();

    sandbox
        .cmd()
        .args([
            "install",
            "hello-powerup",
            "--registry",
            &index.display().to_string(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("signature:"))
        .stdout(predicate::str::contains("installed hello-powerup"));
    sandbox
        .cmd()
        .args(["run", "hello-powerup", "--input", "who=registry"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, registry!"));
}

#[cfg(target_os = "linux")]
#[test]
fn sandboxed_example_validates_and_runs() {
    let sandbox = Sandbox::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("sandboxed-hello");
    sandbox
        .cmd()
        .args(["validate", example.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("is valid"));
    sandbox
        .cmd()
        .args(["run", example.to_str().unwrap(), "--input", "who=sandbox"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, sandbox! (sandboxed)"));
}

#[cfg(target_os = "linux")]
#[test]
fn run_sandbox_flag_enforces_a_minimal_policy() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);
    sandbox
        .cmd()
        .args([
            "run",
            "hello-powerup",
            "--sandbox",
            "--input",
            "who=sandbox",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, sandbox!"));
}

#[test]
fn discovers_nested_catalog_entries_and_filters_them() {
    let sandbox = Sandbox::new();
    let source = write_local(&sandbox, "threat-model", "echo threat", NO_INPUTS);
    let category = sandbox.project().join("powerups").join("security");
    fs::create_dir_all(&category).unwrap();
    fs::rename(source, category.join("threat-model")).unwrap();

    sandbox
        .cmd()
        .args(["--json", "catalog", "powerups"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"count\": 1"))
        .stdout(predicate::str::contains("\"category\": \"security\""))
        .stdout(predicate::str::contains("\"problems\": []"));

    sandbox
        .cmd()
        .args(["--json", "list", "--category", "security"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"count\": 1"))
        .stdout(predicate::str::contains("\"category\": \"security\""));

    sandbox
        .cmd()
        .args(["--json", "search", "threat", "--category", "security"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"source\": \"local\""))
        .stdout(predicate::str::contains("\"count\": 1"));

    sandbox
        .cmd()
        .args(["search", "missing-entry"])
        .assert()
        .success()
        .stdout(predicate::str::contains("no powerups matched"));
}

#[test]
fn catalog_writes_json_and_markdown_and_rejects_duplicates() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "hello-powerup", "echo Hello", NO_INPUTS);
    let json_path = sandbox.project().join("generated-catalog.json");
    let markdown_path = sandbox.project().join("generated-catalog.md");

    sandbox
        .cmd()
        .args([
            "catalog",
            "powerups",
            "--output",
            json_path.to_str().unwrap(),
        ])
        .assert()
        .success();
    let value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&json_path).unwrap()).unwrap();
    assert_eq!(value["count"], 1);
    assert_eq!(value["powerups"][0]["name"], "hello-powerup");

    sandbox
        .cmd()
        .args([
            "catalog",
            "powerups",
            "--output",
            markdown_path.to_str().unwrap(),
        ])
        .assert()
        .success();
    let markdown = fs::read_to_string(markdown_path).unwrap();
    assert!(markdown.starts_with("# Powerup Library\n"));
    assert!(markdown.contains("](hello-powerup/POWERUP.md)"));

    let duplicate = sandbox.project().join("powerups").join("duplicate");
    fs::create_dir_all(&duplicate).unwrap();
    fs::copy(
        sandbox
            .project()
            .join("powerups")
            .join("hello-powerup")
            .join("powerup.yaml"),
        duplicate.join("powerup.yaml"),
    )
    .unwrap();
    fs::copy(
        sandbox
            .project()
            .join("powerups")
            .join("hello-powerup")
            .join("POWERUP.md"),
        duplicate.join("POWERUP.md"),
    )
    .unwrap();

    sandbox
        .cmd()
        .args(["catalog", "powerups"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("hello-powerup"));
}

#[test]
fn test_command_runs_declarative_tests_and_reports_failures() {
    let sandbox = Sandbox::new();
    let root = write_local(&sandbox, "tested-powerup", "echo Hello", NO_INPUTS);
    fs::create_dir(root.join("tests")).unwrap();
    fs::write(
        root.join("tests/passing.yaml"),
        "name: says hello\ninputs: {}\nexpect:\n  stdout_contains:\n    - Hello\n",
    )
    .unwrap();
    fs::write(
        root.join("tests/failing.yaml"),
        "name: catches a missing string\ninputs: {}\nexpect:\n  stdout_contains:\n    - Nope\n",
    )
    .unwrap();

    sandbox
        .cmd()
        .args(["test", root.to_str().unwrap()])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("2 test(s)"))
        .stdout(predicate::str::contains("says hello"))
        .stdout(predicate::str::contains("catches a missing string"))
        .stdout(predicate::str::contains("stdout did not contain `Nope`"));

    sandbox
        .cmd()
        .args(["--json", "test", root.to_str().unwrap()])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("\"total\": 2"))
        .stdout(predicate::str::contains("\"passed\": 1"))
        .stdout(predicate::str::contains("\"failed\": 1"));
}

#[test]
fn test_all_reports_missing_suites_and_passes_with_them() {
    let sandbox = Sandbox::new();
    let tested = write_local(&sandbox, "tested-powerup", "echo Hello", NO_INPUTS);
    fs::create_dir(tested.join("tests")).unwrap();
    fs::write(
        tested.join("tests/passing.yaml"),
        "name: says hello\ninputs: {}\nexpect:\n  stdout_contains:\n    - Hello\n",
    )
    .unwrap();
    write_local(&sandbox, "untested-powerup", "echo Hello", NO_INPUTS);

    sandbox
        .cmd()
        .args(["test", "--all"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("tested-powerup"))
        .stdout(predicate::str::contains(
            "untested-powerup has no tests/ directory",
        ));

    fs::create_dir(sandbox.project().join("powerups/untested-powerup/tests")).unwrap();
    fs::write(
        sandbox
            .project()
            .join("powerups/untested-powerup/tests/passing.yaml"),
        "name: says hello\ninputs: {}\nexpect:\n  stdout_contains:\n    - Hello\n",
    )
    .unwrap();

    sandbox
        .cmd()
        .args(["test", "--all"])
        .assert()
        .success()
        .stdout(predicate::str::contains("2 passed, 0 failed, 0 missing"));
}

#[test]
fn test_command_requires_a_tests_directory() {
    let sandbox = Sandbox::new();
    let root = write_local(&sandbox, "untested-powerup", "echo Hello", NO_INPUTS);

    sandbox
        .cmd()
        .args(["test", root.to_str().unwrap()])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("no test files found"));
}

fn write_flow(sandbox: &Sandbox, name: &str) -> PathBuf {
    let root = sandbox.project().join("powerups").join(name);
    fs::create_dir_all(root.join("tests")).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        format!(
            "name: {name}\nversion: 0.1.0\ndescription: A greeting flow\nkind: flow\ninputs:\n  - name: who\n    default: world\nflow:\n  steps:\n    - id: greet\n      command: 'echo Hello, {{{{who}}}}!'\n    - id: banner\n      when: '{{{{steps.greet.stdout}}}} contains Hello'\n      command: 'echo [{{{{steps.greet.stdout}}}}]'\n  output: '{{{{steps.banner.stdout}}}}'\n"
        ),
    )
    .unwrap();
    fs::write(
        root.join("POWERUP.md"),
        format!("# {name}\n\nA greeting flow.\n"),
    )
    .unwrap();
    fs::write(
        root.join("tests/greeting.yaml"),
        "name: greets\ninputs:\n  who: Rust\nexpect:\n  stdout_contains:\n    - Hello, Rust\n",
    )
    .unwrap();
    root
}

#[test]
fn run_executes_a_flow_and_passes_state_between_steps() {
    let sandbox = Sandbox::new();
    write_flow(&sandbox, "greeting-flow");

    sandbox
        .cmd()
        .args(["run", "greeting-flow", "--input", "who=Rust"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, Rust!"))
        .stdout(predicate::str::contains("[Hello, Rust!"));

    sandbox
        .cmd()
        .args(["--json", "run", "greeting-flow", "--input", "who=Rust"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"kind\": \"flow\""))
        .stdout(predicate::str::contains("\"id\": \"greet\""))
        .stdout(predicate::str::contains("\"skipped\": false"))
        .stdout(predicate::str::contains("\"attempts\": 1"));
}

#[test]
fn test_command_runs_flow_tests() {
    let sandbox = Sandbox::new();
    write_flow(&sandbox, "greeting-flow");

    sandbox
        .cmd()
        .args(["test", "greeting-flow"])
        .assert()
        .success()
        .stdout(predicate::str::contains("1 passed"));
}

#[test]
fn new_flow_scaffolds_a_passing_flow() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .args(["new", "hello-flow", "--flow"])
        .assert()
        .success()
        .stdout(predicate::str::contains("created hello-flow"));

    let yaml = fs::read_to_string(sandbox.project().join("hello-flow/powerup.yaml")).unwrap();
    assert!(yaml.contains("kind: flow"), "{yaml}");
    assert!(yaml.contains("flow:"), "{yaml}");
    assert!(!yaml.contains("run:"), "{yaml}");

    sandbox
        .cmd()
        .args(["validate", "hello-flow"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args(["test", "hello-flow"])
        .assert()
        .success()
        .stdout(predicate::str::contains("1 passed"));

    sandbox
        .cmd()
        .args(["run", "hello-flow"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Flow complete."));
}

#[test]
fn graph_command_resolves_edges_and_checks_the_catalog() {
    let sandbox = Sandbox::new();
    write_local(&sandbox, "child", "echo child", NO_INPUTS);

    let parent = sandbox.project().join("powerups").join("parent");
    fs::create_dir_all(&parent).unwrap();
    fs::write(
        parent.join("powerup.yaml"),
        "name: parent\nversion: 0.1.0\ndescription: Parent flow\nkind: flow\nflow:\n  steps:\n    - id: greet\n      powerup: child\n",
    )
    .unwrap();
    fs::write(parent.join("POWERUP.md"), "# parent\n\nParent flow.\n").unwrap();

    sandbox
        .cmd()
        .args(["graph"])
        .assert()
        .success()
        .stdout(predicate::str::contains("2 nodes"))
        .stdout(predicate::str::contains("1 edges"))
        .stdout(predicate::str::contains("parent greet → child"));

    sandbox.cmd().args(["graph", "--check"]).assert().success();

    sandbox
        .cmd()
        .args(["--json", "graph"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"resolved\": true"))
        .stdout(predicate::str::contains("\"to\": \"child\""));

    sandbox
        .cmd()
        .args(["graph", "--dot"])
        .assert()
        .success()
        .stdout(predicate::str::contains("digraph powerups"))
        .stdout(predicate::str::contains("\"parent\" -> \"child\""));

    let missing = sandbox.project().join("powerups").join("missing");
    fs::create_dir_all(&missing).unwrap();
    fs::write(
        missing.join("powerup.yaml"),
        "name: missing\nversion: 0.1.0\ndescription: Missing flow\nkind: flow\nflow:\n  steps:\n    - id: lost\n      powerup: nowhere\n",
    )
    .unwrap();
    fs::write(missing.join("POWERUP.md"), "# missing\n\nMissing flow.\n").unwrap();

    sandbox
        .cmd()
        .args(["graph", "--check"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("nowhere"));
}

#[test]
fn flow_needs_are_exposed_and_executed_through_the_cli() {
    let sandbox = Sandbox::new();
    let root = sandbox.project().join("powerups").join("parallel-flow");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        "name: parallel-flow\nversion: 0.1.0\ndescription: Parallel flow\nkind: flow\nflow:\n  steps:\n    - id: first\n      needs: []\n      command: \"echo first\"\n    - id: second\n      needs: []\n      command: \"echo second\"\n    - id: join\n      needs: [first, second]\n      command: \"echo joined\"\n  output: \"{{steps.join.stdout}}\"\n",
    )
    .unwrap();
    fs::write(
        root.join("POWERUP.md"),
        "# parallel-flow\n\nA parallel flow.\n",
    )
    .unwrap();

    let output = sandbox
        .cmd()
        .args(["--json", "plan", "parallel-flow"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let plan: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(plan["dynamic"], true);
    assert_eq!(
        plan["steps"][2]["needs"],
        serde_json::json!(["first", "second"])
    );
    let steps = plan["steps"].as_array().unwrap();
    assert_eq!(steps[0]["needs"], serde_json::json!([]));

    sandbox
        .cmd()
        .args(["run", "parallel-flow"])
        .assert()
        .success()
        .stdout(predicate::str::contains("joined"));
}

#[test]
fn creates_lists_runs_and_validates_skill_tools() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .args(["new", "toolbox", "--skill"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args([
            "tool",
            "new",
            "toolbox",
            "lookup",
            "--description",
            "Look up a term",
            "--command",
            "echo looked up {{query}}",
            "--input",
            "query:string:required",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "created internal tool toolbox__lookup",
        ));

    sandbox
        .cmd()
        .args(["tool", "list", "toolbox"])
        .assert()
        .success()
        .stdout(predicate::str::contains("lookup"))
        .stdout(predicate::str::contains("Look up a term"));

    sandbox
        .cmd()
        .args(["tool", "run", "toolbox", "lookup", "--input", "query=rust"])
        .assert()
        .success()
        .stdout(predicate::str::contains("looked up rust"));

    sandbox
        .cmd()
        .args(["validate", "toolbox"])
        .assert()
        .success()
        .stdout(predicate::str::contains("is valid"));

    let output = sandbox
        .cmd()
        .args(["--json", "tool", "show", "toolbox", "lookup"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let payload: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(payload["call"], "toolbox__lookup");
    assert_eq!(payload["inputs"][0]["required"], true);
}

#[test]
fn validate_reports_invalid_internal_tools() {
    let sandbox = Sandbox::new();
    let root = sandbox.project().join("broken-skill");
    let tool = root.join("tools").join("broken");
    fs::create_dir_all(&tool).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        "name: broken-skill\nversion: 0.1.0\ndescription: Has a broken tool\nkind: skill\n",
    )
    .unwrap();
    fs::write(root.join("POWERUP.md"), "# broken-skill\n").unwrap();
    fs::write(tool.join("powerup.yaml"), "name: [bad\n").unwrap();
    fs::write(tool.join("POWERUP.md"), "# broken\n").unwrap();

    sandbox
        .cmd()
        .args(["validate", "broken-skill"])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("internal tool `broken`"));
}

#[test]
fn checked_in_skill_toolbox_example_validates_and_runs_its_tools() {
    let sandbox = Sandbox::new();
    let example = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("skill-toolbox");

    sandbox
        .cmd()
        .args(["validate", example.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("is valid"));

    sandbox
        .cmd()
        .args([
            "tool",
            "run",
            example.to_str().unwrap(),
            "lookup",
            "--input",
            "query=Rust",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("looked up: Rust"));

    sandbox
        .cmd()
        .args(["tool", "run", example.to_str().unwrap(), "repo-check"])
        .assert()
        .success()
        .stdout(predicate::str::contains("toolbelt-ready"))
        .stdout(predicate::str::contains("checks-complete"));
}

#[test]
fn blueprint_list_and_show_expose_deep_templates() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .args(["blueprint", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("6 blueprint(s)"))
        .stdout(predicate::str::contains("research-desk"))
        .stdout(predicate::str::contains("release-conductor"));

    sandbox
        .cmd()
        .args(["blueprint", "list", "--category", "security"])
        .assert()
        .success()
        .stdout(predicate::str::contains("security-sweep"))
        .stdout(predicate::str::contains("research-desk").not());

    sandbox
        .cmd()
        .args(["blueprint", "show", "research-desk"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Research Desk"))
        .stdout(predicate::str::contains("tools/scout/powerup.yaml"))
        .stdout(predicate::str::contains("depth"))
        .stdout(predicate::str::contains("quick, deep, exhaustive"));
}

#[test]
fn blueprint_create_renders_a_valid_runnable_skill() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .args([
            "blueprint",
            "create",
            "research-desk",
            "team-research",
            "--set",
            "depth=exhaustive",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("created research-desk"))
        .stdout(predicate::str::contains("powerups   4"));

    let root = sandbox.project().join("team-research");
    assert!(root.join("powerup.yaml").is_file());
    assert!(root.join("references/evidence-ledger.md").is_file());
    assert!(root.join("tools/scout/tests/scout.yaml").is_file());
    assert!(
        fs::read_to_string(root.join("POWERUP.md"))
            .unwrap()
            .contains("exhaustive")
    );

    sandbox
        .cmd()
        .args(["validate", "team-research"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args(["tool", "list", "team-research"])
        .assert()
        .success()
        .stdout(predicate::str::contains("scout"))
        .stdout(predicate::str::contains("ledger"))
        .stdout(predicate::str::contains("brief"));

    sandbox
        .cmd()
        .args([
            "tool",
            "run",
            "team-research",
            "scout",
            "--input",
            "question=Will this ship?",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("question=Will this ship?"));

    sandbox
        .cmd()
        .args(["test", "team-research/tools/scout"])
        .assert()
        .success()
        .stdout(predicate::str::contains("1 passed"));
}

#[test]
fn blueprint_create_is_guarded_against_typos_and_overwrites() {
    let sandbox = Sandbox::new();

    sandbox
        .cmd()
        .args([
            "blueprint",
            "create",
            "content-foundry",
            "editorial",
            "--set",
            "typo=value",
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("unknown blueprint variable"));

    sandbox
        .cmd()
        .args(["blueprint", "create", "content-foundry", "editorial"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args(["blueprint", "create", "content-foundry", "editorial"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("already exists"))
        .stderr(predicate::str::contains("--force"));

    sandbox
        .cmd()
        .args([
            "blueprint",
            "create",
            "content-foundry",
            "editorial",
            "--force",
        ])
        .assert()
        .success();
}

#[test]
fn blueprint_create_builds_a_suite_and_json_reports_it() {
    let sandbox = Sandbox::new();
    let output = sandbox
        .cmd()
        .args([
            "blueprint",
            "create",
            "release-conductor",
            "ship-lab",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["name"], "ship-lab");
    assert_eq!(value["shape"], "suite");
    assert!(value["powerups"].as_array().unwrap().len() >= 4);

    let suite = sandbox.project().join("ship-lab");
    assert!(suite.join(".mcp.json").is_file());
    assert!(
        suite
            .join("powerups/release-conductor/tools/checklist/tests/checklist.yaml")
            .is_file()
    );

    sandbox
        .cmd()
        .args(["validate", "ship-lab/powerups/release-conductor"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args([
            "run",
            "ship-lab/powerups/release-gate",
            "--input",
            "version=1.4.0",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("release=1.4.0"))
        .stdout(predicate::str::contains(
            "ship-only-if-evidence-complete-and-rollback-ready",
        ));
}

fn init_capability_git(project: &Path) {
    std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(project)
        .status()
        .unwrap();
    fs::write(project.join("README.md"), "demo\n").unwrap();
    std::process::Command::new("git")
        .args(["add", "."])
        .current_dir(project)
        .status()
        .unwrap();
    std::process::Command::new("git")
        .args([
            "-c",
            "user.email=test@example.com",
            "-c",
            "user.name=Test",
            "commit",
            "-qm",
            "init",
        ])
        .current_dir(project)
        .status()
        .unwrap();
}

fn write_capability_fixture(project: &Path, valid_doc: bool) -> PathBuf {
    let dir = project.join("capabilities/demo");
    fs::create_dir_all(dir.join("tools/record")).unwrap();
    fs::write(
        dir.join("capability.yaml"),
        r#"
schema: 1
id: demo
version: 0.1.0
domain: engineering-foundations
title: Demo Capability
description: A capability used by CLI tests.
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
  required_evidence: [record, implement]
workflow:
  steps:
    - id: record
      tool: record
      inputs:
        note: "{{task}}"
    - id: implement
      mode: agent
      handoff: implementation
      needs: [record]
evals:
  - id: awaiting-agent
    workspace: evals/awaiting-agent
    expect: awaiting-agent
"#,
    )
    .unwrap();
    if valid_doc {
        fs::write(
            dir.join("CAPABILITY.md"),
            "# demo\n\nA CLI test capability.\n",
        )
        .unwrap();
    }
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
    fs::write(dir.join("tools/record/POWERUP.md"), "# record\n").unwrap();
    dir
}

#[test]
fn capability_list_show_and_validate_work() {
    let sandbox = Sandbox::new();
    write_capability_fixture(sandbox.project(), true);

    sandbox
        .cmd()
        .args(["capability", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("demo"));

    sandbox
        .cmd()
        .args(["capability", "show", "demo"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Demo Capability"))
        .stdout(predicate::str::contains("A CLI test capability."));

    sandbox
        .cmd()
        .args(["capability", "validate", "capabilities/demo"])
        .assert()
        .success();
}

#[test]
fn capability_run_and_resume_round_trip() {
    let sandbox = Sandbox::new();
    init_capability_git(sandbox.project());
    write_capability_fixture(sandbox.project(), true);

    let output = sandbox
        .cmd()
        .args([
            "--json",
            "capability",
            "run",
            "demo",
            "--input",
            "task=test",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(run["status"], "awaiting-agent");
    let run_dir = run["runDir"].as_str().unwrap();
    let run_id = run["runId"].as_str().unwrap();
    assert!(!run_id.is_empty());

    let artifacts = sandbox.project().join("artifacts");
    fs::create_dir_all(&artifacts).unwrap();
    fs::write(artifacts.join("impl.txt"), "done\n").unwrap();
    let output = sandbox
        .cmd()
        .args([
            "--json",
            "capability",
            "resume",
            run_dir,
            "--artifacts",
            artifacts.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let resumed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(resumed["status"], "passed");
    assert!(Path::new(resumed["evidencePath"].as_str().unwrap()).is_file());
}

#[test]
fn capability_validate_reports_errors_with_nonzero_exit() {
    let sandbox = Sandbox::new();
    write_capability_fixture(sandbox.project(), false);
    sandbox
        .cmd()
        .args(["capability", "validate", "capabilities/demo"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("CAPABILITY.md"));
}

fn copy_tree(source: &Path, target: &Path) {
    fs::create_dir_all(target).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let file_type = entry.file_type().unwrap();
        let destination = target.join(entry.file_name());
        if file_type.is_dir() {
            copy_tree(&entry.path(), &destination);
        } else if file_type.is_file() {
            fs::copy(entry.path(), destination).unwrap();
        }
    }
}

#[test]
fn checked_in_capability_demo_validates_runs_and_resumes() {
    let sandbox = Sandbox::new();
    init_capability_git(sandbox.project());
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/capability-demo")
        .canonicalize()
        .unwrap();
    copy_tree(
        &source,
        &sandbox.project().join("capabilities/capability-demo"),
    );

    sandbox
        .cmd()
        .args(["capability", "validate", "capabilities/capability-demo"])
        .assert()
        .success();

    let output = sandbox
        .cmd()
        .args([
            "--json",
            "capability",
            "run",
            "capability-demo",
            "--input",
            "task=proof",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(run["status"], "awaiting-agent");
    let run_dir = run["runDir"].as_str().unwrap();
    let artifacts = sandbox.project().join("artifacts");
    fs::create_dir_all(&artifacts).unwrap();
    fs::write(artifacts.join("impl.txt"), "done\n").unwrap();

    let output = sandbox
        .cmd()
        .args([
            "--json",
            "capability",
            "resume",
            run_dir,
            "--artifacts",
            artifacts.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let resumed: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(resumed["status"], "passed");
    let evidence: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(resumed["evidencePath"].as_str().unwrap()).unwrap(),
    )
    .unwrap();
    assert!(
        evidence["checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|check| check["name"] == "record")
    );
}
