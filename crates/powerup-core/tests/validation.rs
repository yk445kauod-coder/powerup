#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::fs;

use powerup_core::{
    Error, LoadedPowerup, Severity, validate_input_name, validate_name, validate_path,
};
use tempfile::tempdir;

use common::{HELLO_DOC, HELLO_YAML, doc_for, manifest, write_files, write_powerup};

fn validate(manifest: &str, doc: &str) -> powerup_core::ValidationReport {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), manifest, doc);
    validate_path(&root).unwrap()
}

fn messages(report: &powerup_core::ValidationReport) -> String {
    report
        .issues
        .iter()
        .map(|issue| issue.message.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn accepts_a_valid_powerup_directory() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), HELLO_YAML, HELLO_DOC);
    let report = validate_path(&root).unwrap();

    assert!(report.is_valid());
    assert_eq!(report.error_count(), 0);
    assert_eq!(report.warning_count(), 0);
    assert_eq!(report.root, root);
}

#[test]
fn accepts_a_direct_manifest_path() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), HELLO_YAML, HELLO_DOC);
    let report = validate_path(&root.join("powerup.yaml")).unwrap();

    assert!(report.is_valid());
    assert_eq!(report.manifest_path, root.join("powerup.yaml"));
    assert_eq!(report.doc_path, root.join("POWERUP.md"));
}

#[test]
fn reports_a_missing_documentation_file() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("missing-doc");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("powerup.yaml"), HELLO_YAML).unwrap();

    let report = validate_path(&root).unwrap();
    assert!(!report.is_valid());
    assert!(messages(&report).contains("`POWERUP.md` is required"));
}

#[test]
fn reports_a_missing_manifest_file() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("POWERUP.md"), HELLO_DOC).unwrap();

    let report = validate_path(dir.path()).unwrap();
    assert!(!report.is_valid());
    assert!(messages(&report).contains("`powerup.yaml` is required"));
}

#[test]
fn reports_a_missing_path() {
    let dir = tempdir().unwrap();
    let error = validate_path(&dir.path().join("nope")).unwrap_err();
    assert!(matches!(error, Error::PathNotFound { .. }), "{error}");
}

#[test]
fn reports_yaml_errors_with_a_line_number() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), "name: [unclosed\n", HELLO_DOC);
    let report = validate_path(&root).unwrap();

    assert!(!report.is_valid());
    let issue = report.errors().next().unwrap();
    assert!(issue.message.contains("invalid YAML"), "{}", issue.message);
    assert!(issue.line.is_some());
    assert!(issue.column.is_some());
    assert!(issue.to_string().contains("powerup.yaml"));
}

#[test]
fn reports_unknown_fields_through_the_report() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), &format!("{HELLO_YAML}extra: true\n"), HELLO_DOC);
    let report = validate_path(&root).unwrap();
    assert!(messages(&report).contains("unknown field `extra`"));
}

#[test]
fn rejects_invalid_powerup_names() {
    let report = validate(&manifest("Bad_Name", "  []", "\"echo hi\""), "# Bad_Name\n");
    assert!(messages(&report).contains("name `Bad_Name` is invalid"));
}

#[test]
fn rejects_invalid_versions() {
    let yaml = "name: hello-powerup\nversion: 0.1\ndescription: hi\nrun:\n  command: \"echo hi\"\n";
    let report = validate(yaml, "# hello-powerup\n");
    assert!(messages(&report).contains("not valid semantic versioning"));
}

#[test]
fn rejects_empty_descriptions() {
    let yaml =
        "name: hello-powerup\nversion: 0.1.0\ndescription: \"   \"\nrun:\n  command: \"echo hi\"\n";
    let report = validate(yaml, "# hello-powerup\n");
    assert!(messages(&report).contains("description is required"));
}

#[test]
fn rejects_bad_tags() {
    let yaml = r#"
name: hello-powerup
version: 0.1.0
description: hi
tags: ["", "two words", "ok", "ok"]
run:
  command: "echo hi"
"#;
    let report = validate(yaml, "# hello-powerup\n");
    let text = messages(&report);
    assert!(text.contains("tags must not be empty"), "{text}");
    assert!(text.contains("must not contain whitespace"), "{text}");
    assert!(text.contains("duplicate tag `ok`"), "{text}");
}

#[test]
fn rejects_duplicate_inputs() {
    let inputs = "  - name: who\n  - name: who\n";
    let report = validate(
        &manifest("hello-powerup", inputs, "\"echo hi\""),
        "# hello-powerup\n",
    );
    assert!(messages(&report).contains("duplicate input `who`"));
}

#[test]
fn rejects_required_inputs_with_defaults() {
    let inputs = "  - name: who\n    required: true\n    default: world\n";
    let report = validate(
        &manifest("hello-powerup", inputs, "\"echo {{who}}\""),
        "# hello-powerup\n",
    );
    assert!(messages(&report).contains("required but also declares a default"));
}

#[test]
fn rejects_invalid_default_types() {
    let inputs = "  - name: count\n    type: integer\n    default: lots\n";
    let report = validate(
        &manifest("hello-powerup", inputs, "\"echo hi\""),
        "# hello-powerup\n",
    );
    assert!(messages(&report).contains("invalid default"));
}

#[test]
fn rejects_defaults_outside_choices() {
    let inputs = "  - name: level\n    type: integer\n    default: 3\n    choices: [1, 2]\n";
    let report = validate(
        &manifest("hello-powerup", inputs, "\"echo hi\""),
        "# hello-powerup\n",
    );
    assert!(messages(&report).contains("not one of its declared choices"));
}

#[test]
fn rejects_unknown_placeholders() {
    let report = validate(
        &manifest("hello-powerup", "  []", "\"echo {{missing}}\""),
        "# hello-powerup\n",
    );
    let text = messages(&report);
    assert!(text.contains("no such input is declared"), "{text}");
    assert!(text.contains("declared inputs: none"), "{text}");
}

#[test]
fn rejects_unterminated_placeholders() {
    let report = validate(
        &manifest("hello-powerup", "  []", "\"echo {{missing\""),
        "# hello-powerup\n",
    );
    assert!(messages(&report).contains("unterminated placeholder"));
}

#[test]
fn rejects_unterminated_quotes() {
    let report = validate(
        &manifest("hello-powerup", "  []", "'echo \"hi'"),
        "# hello-powerup\n",
    );
    assert!(messages(&report).contains("unterminated double quote"));
}

#[test]
fn rejects_empty_commands() {
    let report = validate(
        &manifest("hello-powerup", "  []", "\"   \""),
        "# hello-powerup\n",
    );
    assert!(messages(&report).contains("run.command must not be empty"));
}

#[test]
fn heading_mismatch_is_a_warning_not_an_error() {
    let report = validate(HELLO_YAML, "# other-name\n\nDocs.\n");
    assert!(report.is_valid());
    assert_eq!(report.error_count(), 0);
    assert_eq!(report.warning_count(), 1);
    let warning = report.warnings().next().unwrap();
    assert_eq!(warning.severity, Severity::Warning);
    assert!(warning.message.contains("does not match"));
}

#[test]
fn a_missing_heading_is_a_warning() {
    let report = validate(HELLO_YAML, "No heading here.\n");
    assert!(report.is_valid());
    assert!(messages(&report).contains("should start with an H1 heading"));
}

#[test]
fn report_display_lists_issues_with_paths() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), HELLO_YAML, "No heading here.\n");
    let report = validate_path(&root).unwrap();
    let text = report.to_string();
    assert!(text.contains("warning:"), "{text}");
    assert!(text.contains("POWERUP.md"), "{text}");
    assert!(text.contains("should start with an H1 heading"), "{text}");
}

#[test]
fn loaded_powerup_exposes_manifest_and_docs() {
    let dir = tempdir().unwrap();
    let root = write_powerup(dir.path(), "hello-powerup");
    let powerup = LoadedPowerup::load(&root).unwrap();

    assert_eq!(powerup.name(), "hello-powerup");
    assert_eq!(powerup.version(), "0.1.0");
    assert_eq!(powerup.description(), "A test powerup");
    assert!(powerup.tags().is_empty());
    assert!(powerup.inputs().is_empty());
    assert!(powerup.doc().contains("# hello-powerup"));
    assert_eq!(powerup.root(), root);
    assert_eq!(powerup.manifest_path(), root.join("powerup.yaml"));
    assert_eq!(powerup.doc_path(), root.join("POWERUP.md"));
}

#[test]
fn loading_an_invalid_powerup_returns_the_report() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), HELLO_YAML, "");
    fs::remove_file(root.join("POWERUP.md")).unwrap();

    let error = LoadedPowerup::load(&root).unwrap_err();
    match error {
        Error::Invalid { report, .. } => {
            assert!(!report.is_valid());
            assert!(report.error_count() >= 1);
        }
        other => panic!("expected invalid powerup, got {other}"),
    }
}

#[test]
fn loading_a_missing_directory_reports_the_path() {
    let dir = tempdir().unwrap();
    let error = LoadedPowerup::load(&dir.path().join("missing")).unwrap_err();
    assert!(matches!(error, Error::PathNotFound { .. }), "{error}");
}

#[test]
fn loads_from_a_manifest_file_path() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), HELLO_YAML, &doc_for("hello-powerup"));
    let powerup = LoadedPowerup::load(&root.join("powerup.yaml")).unwrap();
    assert_eq!(powerup.root(), root);
    assert_eq!(powerup.name(), "hello-powerup");
}

#[test]
fn validates_powerup_names() {
    assert!(validate_name("a").is_ok());
    assert!(validate_name("hello-powerup").is_ok());
    assert!(validate_name("a1-b2").is_ok());
    assert!(validate_name(&"a".repeat(64)).is_ok());

    for invalid in ["", "Hello", "-x", "x-", "a--b", "a_b", "a b", "hé"] {
        assert!(validate_name(invalid).is_err(), "should reject {invalid:?}");
    }
    assert!(validate_name(&"a".repeat(65)).is_err());
}

#[test]
fn validates_input_names() {
    assert!(validate_input_name("who").is_ok());
    assert!(validate_input_name("_x").is_ok());
    assert!(validate_input_name("a-b").is_ok());
    assert!(validate_input_name("A1").is_ok());
    assert!(validate_input_name("x".repeat(64).as_str()).is_ok());

    for invalid in ["", "1a", "a b", "a$", "a.b"] {
        assert!(
            validate_input_name(invalid).is_err(),
            "should reject {invalid:?}"
        );
    }
}

#[test]
fn accepts_agent_skills_frontmatter() {
    let doc = "---\nname: hello-powerup\ndescription: Says hello\nlicense: MIT\n---\n# hello-powerup\n\nSays hello.\n";
    let report = validate(HELLO_YAML, doc);
    assert!(report.is_valid());
    assert_eq!(report.error_count(), 0);
}

#[test]
fn rejects_frontmatter_that_disagrees_with_the_manifest_name() {
    let doc = "---\nname: other-name\ndescription: Says hello\n---\n# other-name\n";
    let report = validate(HELLO_YAML, doc);
    let text = messages(&report);
    assert!(
        text.contains("frontmatter name `other-name` does not match"),
        "{text}"
    );
}

#[test]
fn rejects_frontmatter_with_an_empty_description() {
    let doc = "---\nname: hello-powerup\ndescription: \"  \"\n---\n# hello-powerup\n";
    let report = validate(HELLO_YAML, doc);
    assert!(messages(&report).contains("frontmatter description must not be empty"));
}

#[test]
fn accepts_a_skill_without_a_run_section() {
    let yaml = "name: code-review\nversion: 0.1.0\ndescription: Review a diff\nkind: skill\n";
    let doc = "---\nname: code-review\ndescription: Review a diff\n---\n# code-review\n\nRead the diff.\n";
    let report = validate(yaml, doc);
    assert!(report.is_valid());
    assert_eq!(report.error_count(), 0);
}

#[test]
fn rejects_a_skill_that_also_defines_run() {
    let yaml = "name: code-review\nversion: 0.1.0\ndescription: Review a diff\nkind: skill\nrun:\n  command: \"echo hi\"\n";
    let report = validate(yaml, "# code-review\n");
    assert!(messages(&report).contains("kind: skill cannot also define run"));
}

#[test]
fn accepts_run_env_and_timeout() {
    let yaml = "name: hello-powerup\nversion: 0.1.0\ndescription: Says hello\ninputs:\n  - name: who\n    type: string\n    default: world\nrun:\n  command: \"echo {{who}}\"\n  env:\n    GREETING: \"Hello, {{who}}\"\n  timeout_seconds: 30\n";
    let report = validate(yaml, "# hello-powerup\n");
    assert!(report.is_valid(), "{}", messages(&report));
}

#[test]
fn rejects_invalid_timeouts() {
    for seconds in [0, 86_401] {
        let yaml = format!(
            "name: hello-powerup\nversion: 0.1.0\ndescription: Says hello\nrun:\n  command: \"echo hi\"\n  timeout_seconds: {seconds}\n"
        );
        let report = validate(&yaml, "# hello-powerup\n");
        assert!(
            messages(&report).contains("run.timeout_seconds must be between 1 and 86400"),
            "seconds {seconds}: {}",
            messages(&report)
        );
    }
}

#[test]
fn rejects_invalid_and_reserved_env_names() {
    for key in ["1BAD", "BAD-KEY", "POWERUP_NAME"] {
        let yaml = format!(
            "name: hello-powerup\nversion: 0.1.0\ndescription: Says hello\nrun:\n  command: \"echo hi\"\n  env:\n    {key}: value\n"
        );
        let report = validate(&yaml, "# hello-powerup\n");
        let text = messages(&report);
        assert!(
            text.contains("run.env key") || text.contains("is reserved"),
            "key {key}: {text}"
        );
    }
}

#[test]
fn rejects_env_templates_for_undeclared_inputs() {
    let yaml = "name: hello-powerup\nversion: 0.1.0\ndescription: Says hello\nrun:\n  command: \"echo hi\"\n  env:\n    GREETING: \"Hello, {{who}}\"\n";
    let report = validate(yaml, "# hello-powerup\n");
    assert!(
        messages(&report).contains("run.env `GREETING` references `{{who}}`"),
        "{}",
        messages(&report)
    );
}

#[test]
fn accepts_sandbox_permissions_when_the_command_is_allowed() {
    let yaml = manifest("hello-powerup", "  []", "\"sh -c 'echo hi'\"")
        .replace("run:\n", "sandbox: true\npermissions:\n  network: false\n  commands:\n    - sh\n  files:\n    read:\n      - .\n    write:\n      - .\nrun:\n");
    let report = validate(&yaml, "# hello-powerup\n");
    assert!(report.is_valid(), "{}", messages(&report));
    assert_eq!(report.warning_count(), 0);
}

#[test]
fn warns_when_permissions_are_declared_without_sandbox() {
    let yaml = manifest("hello-powerup", "  []", "\"echo hi\"")
        .replace("run:\n", "permissions:\n  network: true\nrun:\n");
    let report = validate(&yaml, "# hello-powerup\n");
    assert!(report.is_valid());
    assert!(messages(&report).contains("sandbox is false"));
}

#[test]
fn rejects_a_command_outside_permissions_commands() {
    let yaml = manifest("hello-powerup", "  []", "\"sh -c 'echo hi'\"").replace(
        "run:\n",
        "sandbox: true\npermissions:\n  commands:\n    - echo\nrun:\n",
    );
    let report = validate(&yaml, "# hello-powerup\n");
    assert!(!report.is_valid());
    assert!(messages(&report).contains("not allowed by permissions.commands"));
}

#[test]
fn rejects_parent_directory_permission_paths() {
    let yaml = manifest("hello-powerup", "  []", "\"echo hi\"").replace(
        "run:\n",
        "sandbox: true\npermissions:\n  files:\n    write:\n      - ../outside\nrun:\n",
    );
    let report = validate(&yaml, "# hello-powerup\n");
    assert!(!report.is_valid());
    assert!(messages(&report).contains("must not contain `..`"));
}

#[test]
fn accepts_a_valid_flow() {
    let yaml = r#"
name: report-flow
version: 0.1.0
description: Build a report
kind: flow
inputs:
  - name: who
    default: world
flow:
  steps:
    - id: greet
      command: "printf 'hello {{who}}'"
    - id: shout
      when: "{{steps.greet.stdout}} contains hello"
      command: "printf '{{steps.greet.stdout}}!'"
  output: "{{steps.shout.stdout}}"
"#;
    let report = validate(yaml, "# report-flow\n");
    assert!(report.is_valid(), "{}", messages(&report));
}

#[test]
fn rejects_a_flow_without_the_flow_kind() {
    let yaml = r#"
name: report-flow
version: 0.1.0
description: Build a report
flow:
  steps:
    - id: greet
      command: "printf hi"
"#;
    let report = validate(yaml, "# report-flow\n");
    assert!(messages(&report).contains("flow requires `kind: flow`"));
}

#[test]
fn rejects_duplicate_step_ids_and_ambiguous_steps() {
    let yaml = r#"
name: report-flow
version: 0.1.0
description: Build a report
kind: flow
flow:
  steps:
    - id: same
      command: "printf one"
    - id: same
      command: "printf two"
      powerup: child
"#;
    let report = validate(yaml, "# report-flow\n");
    let text = messages(&report);
    assert!(text.contains("duplicate flow step id `same`"), "{text}");
    assert!(text.contains("either `powerup` or `command`"), "{text}");
}

#[test]
fn rejects_unknown_flow_placeholders() {
    let yaml = r#"
name: report-flow
version: 0.1.0
description: Build a report
kind: flow
flow:
  steps:
    - id: greet
      command: "printf '{{steps.later.stdout}}'"
  output: "{{nope}}"
"#;
    let report = validate(yaml, "# report-flow\n");
    let text = messages(&report);
    assert!(text.contains("steps.later.stdout"), "{text}");
    assert!(text.contains("`{{nope}}`"), "{text}");
}

#[test]
fn rejects_flow_step_commands_outside_permissions() {
    let yaml = r#"
name: report-flow
version: 0.1.0
description: Build a report
kind: flow
sandbox: true
permissions:
  commands:
    - echo
flow:
  steps:
    - id: greet
      command: "rm -rf /"
"#;
    let report = validate(yaml, "# report-flow\n");
    assert!(
        messages(&report).contains("flow step `greet` command `rm` is not allowed"),
        "{}",
        messages(&report)
    );
}

#[test]
fn rejects_invalid_retry_policies() {
    let yaml = r#"
name: retry-flow
version: 0.1.0
description: Retry flow
kind: flow
flow:
  steps:
    - id: fetch
      retry:
        attempts: 0
        delay_ms: 70000
        backoff: 0.5
      command: "echo fetch"
"#;
    let report = validate(yaml, "# retry-flow\n");
    let text = messages(&report);

    assert!(
        text.contains("retry.attempts must be between 1 and 10"),
        "{text}"
    );
    assert!(
        text.contains("retry.delay_ms must be between 0 and 60000"),
        "{text}"
    );
    assert!(
        text.contains("retry.backoff must be a finite number"),
        "{text}"
    );
}

#[test]
fn accepts_explicit_flow_dependencies() {
    let report = validate(
        r#"name: dependency-flow
version: 0.1.0
description: Dependency flow
kind: flow
flow:
  steps:
    - id: first
      needs: []
      command: "echo first"
    - id: second
      needs: []
      command: "echo second"
    - id: join
      needs: [first, second]
      command: "echo join"
"#,
        "# dependency-flow\n",
    );

    assert!(report.is_valid(), "{report}");
}

#[test]
fn rejects_unknown_flow_dependencies() {
    let report = validate(
        r#"name: dependency-flow
version: 0.1.0
description: Dependency flow
kind: flow
flow:
  steps:
    - id: first
      needs: [missing]
      command: "echo first"
"#,
        "# dependency-flow\n",
    );

    let text = messages(&report);
    assert!(text.contains("unknown step `missing`"), "{text}");
}

#[test]
fn rejects_self_and_duplicate_flow_dependencies() {
    let report = validate(
        r#"name: dependency-flow
version: 0.1.0
description: Dependency flow
kind: flow
flow:
  steps:
    - id: first
      needs: []
      command: "echo first"
    - id: second
      needs: [first, first, second]
      command: "echo second"
"#,
        "# dependency-flow\n",
    );

    let text = messages(&report);
    assert!(text.contains("cannot depend on itself"), "{text}");
    assert!(text.contains("more than once"), "{text}");
}

#[test]
fn rejects_forward_flow_dependencies() {
    let report = validate(
        r#"name: dependency-flow
version: 0.1.0
description: Dependency flow
kind: flow
flow:
  steps:
    - id: first
      needs: [second]
      command: "echo first"
    - id: second
      command: "echo second"
"#,
        "# dependency-flow\n",
    );

    let text = messages(&report);
    assert!(text.contains("only depend on an earlier step"), "{text}");
}

#[test]
fn rejects_references_to_a_step_outside_the_dependency_closure() {
    let report = validate(
        r#"name: dependency-flow
version: 0.1.0
description: Dependency flow
kind: flow
flow:
  steps:
    - id: first
      needs: []
      command: "echo first"
    - id: second
      needs: []
      command: "echo second"
    - id: third
      needs: [first]
      command: "echo {{steps.second.stdout}}"
"#,
        "# dependency-flow\n",
    );

    let text = messages(&report);
    assert!(
        text.contains("not an input or a dependency output"),
        "{text}"
    );
}

#[test]
fn validates_internal_skill_tools_recursively() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("toolbox");
    let tool = root.join("tools").join("lookup");
    fs::create_dir_all(tool.parent().unwrap()).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        "name: toolbox\nversion: 0.1.0\ndescription: A toolbox\nkind: skill\n",
    )
    .unwrap();
    fs::write(root.join("POWERUP.md"), "# toolbox\n").unwrap();

    fs::create_dir_all(&tool).unwrap();
    fs::write(
        tool.join("powerup.yaml"),
        "name: lookup\nversion: 0.1.0\ndescription: Look up\nrun:\n  command: echo hi\n",
    )
    .unwrap();
    fs::write(tool.join("POWERUP.md"), "# lookup\n").unwrap();

    let report = validate_path(&root).unwrap();
    assert!(report.is_valid(), "{report}");

    fs::write(
        tool.join("powerup.yaml"),
        "name: lookup\nversion: 0.1.0\ndescription: Look up\nrun:\n  command: echo {{missing}}\n",
    )
    .unwrap();
    let report = validate_path(&root).unwrap();
    assert!(!report.is_valid());
    assert!(messages(&report).contains("internal tool `lookup`"));
    assert!(messages(&report).contains("missing"));
}
