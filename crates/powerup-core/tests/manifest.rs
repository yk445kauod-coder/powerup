#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use powerup_core::model::value_to_string;
use std::path::Path;

use powerup_core::{InputKind, InputSpec, Manifest, manifest_issues};

use common::HELLO_YAML;

#[test]
fn parses_a_complete_manifest() {
    let manifest = Manifest::from_yaml_str(HELLO_YAML).unwrap();

    assert_eq!(manifest.name, "hello-powerup");
    assert_eq!(manifest.version, "0.1.0");
    assert_eq!(manifest.description, "Says hello");
    assert!(manifest.author.is_empty());
    assert!(manifest.tags.is_empty());
    assert_eq!(manifest.inputs.len(), 1);
    assert_eq!(manifest.run_command(), Some("echo Hello, {{who}}!"));

    let who = &manifest.inputs[0];
    assert_eq!(who.name, "who");
    assert_eq!(who.kind, InputKind::String);
    assert!(!who.required);
    assert_eq!(who.default_string().unwrap().as_deref(), Some("world"));
}

#[test]
fn manifest_round_trips_through_yaml() {
    let manifest = Manifest::from_yaml_str(HELLO_YAML).unwrap();
    let yaml = manifest.to_yaml_string().unwrap();
    let parsed = Manifest::from_yaml_str(&yaml).unwrap();
    assert_eq!(manifest, parsed);
}

#[test]
fn rejects_unknown_top_level_fields() {
    let yaml = format!("{HELLO_YAML}extra: true\n");
    let error = Manifest::from_yaml_str(&yaml).unwrap_err().to_string();
    assert!(error.contains("unknown field `extra`"), "{error}");
}

#[test]
fn rejects_unknown_input_fields() {
    let yaml = r#"
name: hello-powerup
version: 0.1.0
description: Says hello
inputs:
  - name: who
    type: string
    typo: true
run:
  command: "echo hi"
"#;
    let error = Manifest::from_yaml_str(yaml).unwrap_err().to_string();
    assert!(error.contains("unknown field `typo`"), "{error}");
}

#[test]
fn rejects_missing_run_section_for_an_executable() {
    let yaml = "name: hello-powerup\nversion: 0.1.0\ndescription: hi\n";
    let manifest = Manifest::from_yaml_str(yaml).unwrap();
    assert!(manifest.run_command().is_none());

    let issues = manifest_issues(&manifest, Path::new("powerup.yaml"));
    assert!(
        issues
            .iter()
            .any(|issue| issue.message.contains("run.command is required")),
        "{issues:?}"
    );
}

#[test]
fn input_type_defaults_to_string() {
    let yaml = r#"
name: hello-powerup
version: 0.1.0
description: hi
inputs:
  - name: who
run:
  command: "echo {{who}}"
"#;
    let manifest = Manifest::from_yaml_str(yaml).unwrap();
    assert_eq!(manifest.inputs[0].kind, InputKind::String);
    assert_eq!(manifest.inputs[0].normalize_raw("there").unwrap(), "there");
}

#[test]
fn rejects_an_unknown_input_type() {
    let yaml = r#"
name: hello-powerup
version: 0.1.0
description: hi
inputs:
  - name: who
    type: date
run:
  command: "echo {{who}}"
"#;
    let error = Manifest::from_yaml_str(yaml).unwrap_err().to_string();
    assert!(error.contains("unknown variant `date`"), "{error}");
}

#[test]
fn normalizes_scalar_input_types() {
    let integer = InputSpec {
        name: "count".to_owned(),
        kind: InputKind::Integer,
        required: false,
        default: None,
        description: String::new(),
        choices: Vec::new(),
    };
    assert_eq!(integer.normalize_raw(" 42 ").unwrap(), "42");
    assert!(
        integer
            .normalize_raw("4.2")
            .unwrap_err()
            .contains("integer")
    );

    let number = InputSpec {
        name: "ratio".to_owned(),
        kind: InputKind::Number,
        required: false,
        default: None,
        description: String::new(),
        choices: Vec::new(),
    };
    assert_eq!(number.normalize_raw("1.50").unwrap(), "1.5");
    assert!(number.normalize_raw("NaN").unwrap_err().contains("finite"));

    let boolean = InputSpec {
        name: "loud".to_owned(),
        kind: InputKind::Boolean,
        required: false,
        default: None,
        description: String::new(),
        choices: Vec::new(),
    };
    assert_eq!(boolean.normalize_raw("TRUE").unwrap(), "true");
    assert!(
        boolean
            .normalize_raw("maybe")
            .unwrap_err()
            .contains("boolean")
    );

    let path = InputSpec {
        name: "pdf".to_owned(),
        kind: InputKind::Path,
        required: false,
        default: None,
        description: String::new(),
        choices: Vec::new(),
    };
    let resolved = path.normalize_raw("fixtures/report.pdf").unwrap();
    assert!(Path::new(&resolved).is_absolute());
    assert!(resolved.ends_with("fixtures/report.pdf"));
    assert!(path.normalize_raw("").unwrap_err().contains("empty"));
}

#[test]
fn enforces_declared_choices() {
    let manifest = Manifest::from_yaml_str(
        r#"
name: hello-powerup
version: 0.1.0
description: hi
inputs:
  - name: level
    type: integer
    choices: [1, 2]
run:
  command: "echo {{level}}"
"#,
    )
    .unwrap();

    let level = &manifest.inputs[0];
    assert_eq!(level.normalize_raw("2").unwrap(), "2");
    let error = level.normalize_raw("3").unwrap_err();
    assert!(error.contains("not one of: 1, 2"), "{error}");
}

#[test]
fn reports_default_type_mismatches() {
    let manifest = Manifest::from_yaml_str(
        r#"
name: hello-powerup
version: 0.1.0
description: hi
inputs:
  - name: count
    type: integer
    default: lots
run:
  command: "echo {{count}}"
"#,
    )
    .unwrap();

    let error = manifest.inputs[0].default_string().unwrap_err();
    assert!(error.contains("expected an integer default"), "{error}");
}

#[test]
fn value_to_string_handles_every_scalar_kind() {
    let string = serde_yaml::Value::String("hi".to_owned());
    assert_eq!(value_to_string(InputKind::String, &string).unwrap(), "hi");

    let integer = serde_yaml::Value::Number(serde_yaml::Number::from(7));
    assert_eq!(value_to_string(InputKind::Integer, &integer).unwrap(), "7");

    let number = serde_yaml::Value::Number(serde_yaml::Number::from(1.5));
    assert_eq!(value_to_string(InputKind::Number, &number).unwrap(), "1.5");

    let boolean = serde_yaml::Value::Bool(true);
    assert_eq!(
        value_to_string(InputKind::Boolean, &boolean).unwrap(),
        "true"
    );

    let path = serde_yaml::Value::String("fixtures/report.pdf".to_owned());
    assert_eq!(
        value_to_string(InputKind::Path, &path).unwrap(),
        "fixtures/report.pdf"
    );

    let error = value_to_string(InputKind::String, &boolean).unwrap_err();
    assert!(error.contains("expected a string"), "{error}");
}

#[test]
fn exposes_input_lookup_helpers() {
    let manifest = Manifest::from_yaml_str(HELLO_YAML).unwrap();
    assert!(manifest.input("who").is_some());
    assert!(manifest.input("missing").is_none());
    assert_eq!(manifest.input_names(), vec!["who"]);
}

#[test]
fn input_kind_display_is_stable() {
    assert_eq!(InputKind::String.to_string(), "string");
    assert_eq!(InputKind::Integer.to_string(), "integer");
    assert_eq!(InputKind::Number.to_string(), "number");
    assert_eq!(InputKind::Boolean.to_string(), "boolean");
    assert_eq!(InputKind::Path.to_string(), "path");
}

#[test]
fn retry_defaults_and_backoff_are_bounded() {
    let yaml = r#"
name: retry-flow
version: 0.1.0
description: Retry flow
kind: flow
flow:
  steps:
    - id: fetch
      retry: {}
      command: "echo fetch"
"#;
    let manifest = Manifest::from_yaml_str(yaml).unwrap();
    let retry = manifest.flow.unwrap().steps[0].retry.clone().unwrap();

    assert_eq!(retry.attempts, 3);
    assert_eq!(retry.delay_ms, 250);
    assert_eq!(retry.backoff, 2.0);
    assert_eq!(retry.delay_after(1), 250);
    assert_eq!(retry.delay_after(2), 500);
    assert_eq!(retry.delay_after(50), 60_000);
}
