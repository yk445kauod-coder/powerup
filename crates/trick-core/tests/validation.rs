#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

use std::fs;

use tempfile::tempdir;
use trick_core::{Error, LoadedTrick, Severity, validate_input_name, validate_name, validate_path};

use common::{HELLO_DOC, HELLO_YAML, doc_for, manifest, write_files, write_trick};

fn validate(manifest: &str, doc: &str) -> trick_core::ValidationReport {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), manifest, doc);
    validate_path(&root).unwrap()
}

fn messages(report: &trick_core::ValidationReport) -> String {
    report
        .issues
        .iter()
        .map(|issue| issue.message.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn accepts_a_valid_trick_directory() {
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
    let report = validate_path(&root.join("trick.yaml")).unwrap();

    assert!(report.is_valid());
    assert_eq!(report.manifest_path, root.join("trick.yaml"));
    assert_eq!(report.doc_path, root.join("TRICK.md"));
}

#[test]
fn reports_a_missing_documentation_file() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("missing-doc");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("trick.yaml"), HELLO_YAML).unwrap();

    let report = validate_path(&root).unwrap();
    assert!(!report.is_valid());
    assert!(messages(&report).contains("`TRICK.md` is required"));
}

#[test]
fn reports_a_missing_manifest_file() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("TRICK.md"), HELLO_DOC).unwrap();

    let report = validate_path(dir.path()).unwrap();
    assert!(!report.is_valid());
    assert!(messages(&report).contains("`trick.yaml` is required"));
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
    assert!(issue.to_string().contains("trick.yaml"));
}

#[test]
fn reports_unknown_fields_through_the_report() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), &format!("{HELLO_YAML}extra: true\n"), HELLO_DOC);
    let report = validate_path(&root).unwrap();
    assert!(messages(&report).contains("unknown field `extra`"));
}

#[test]
fn rejects_invalid_trick_names() {
    let report = validate(&manifest("Bad_Name", "  []", "\"echo hi\""), "# Bad_Name\n");
    assert!(messages(&report).contains("name `Bad_Name` is invalid"));
}

#[test]
fn rejects_invalid_versions() {
    let yaml = "name: hello-trick\nversion: 0.1\ndescription: hi\nrun:\n  command: \"echo hi\"\n";
    let report = validate(yaml, "# hello-trick\n");
    assert!(messages(&report).contains("not valid semantic versioning"));
}

#[test]
fn rejects_empty_descriptions() {
    let yaml =
        "name: hello-trick\nversion: 0.1.0\ndescription: \"   \"\nrun:\n  command: \"echo hi\"\n";
    let report = validate(yaml, "# hello-trick\n");
    assert!(messages(&report).contains("description is required"));
}

#[test]
fn rejects_bad_tags() {
    let yaml = r#"
name: hello-trick
version: 0.1.0
description: hi
tags: ["", "two words", "ok", "ok"]
run:
  command: "echo hi"
"#;
    let report = validate(yaml, "# hello-trick\n");
    let text = messages(&report);
    assert!(text.contains("tags must not be empty"), "{text}");
    assert!(text.contains("must not contain whitespace"), "{text}");
    assert!(text.contains("duplicate tag `ok`"), "{text}");
}

#[test]
fn rejects_duplicate_inputs() {
    let inputs = "  - name: who\n  - name: who\n";
    let report = validate(
        &manifest("hello-trick", inputs, "\"echo hi\""),
        "# hello-trick\n",
    );
    assert!(messages(&report).contains("duplicate input `who`"));
}

#[test]
fn rejects_required_inputs_with_defaults() {
    let inputs = "  - name: who\n    required: true\n    default: world\n";
    let report = validate(
        &manifest("hello-trick", inputs, "\"echo {{who}}\""),
        "# hello-trick\n",
    );
    assert!(messages(&report).contains("required but also declares a default"));
}

#[test]
fn rejects_invalid_default_types() {
    let inputs = "  - name: count\n    type: integer\n    default: lots\n";
    let report = validate(
        &manifest("hello-trick", inputs, "\"echo hi\""),
        "# hello-trick\n",
    );
    assert!(messages(&report).contains("invalid default"));
}

#[test]
fn rejects_defaults_outside_choices() {
    let inputs = "  - name: level\n    type: integer\n    default: 3\n    choices: [1, 2]\n";
    let report = validate(
        &manifest("hello-trick", inputs, "\"echo hi\""),
        "# hello-trick\n",
    );
    assert!(messages(&report).contains("not one of its declared choices"));
}

#[test]
fn rejects_unknown_placeholders() {
    let report = validate(
        &manifest("hello-trick", "  []", "\"echo {{missing}}\""),
        "# hello-trick\n",
    );
    let text = messages(&report);
    assert!(text.contains("no such input is declared"), "{text}");
    assert!(text.contains("declared inputs: none"), "{text}");
}

#[test]
fn rejects_unterminated_placeholders() {
    let report = validate(
        &manifest("hello-trick", "  []", "\"echo {{missing\""),
        "# hello-trick\n",
    );
    assert!(messages(&report).contains("unterminated placeholder"));
}

#[test]
fn rejects_unterminated_quotes() {
    let report = validate(
        &manifest("hello-trick", "  []", "'echo \"hi'"),
        "# hello-trick\n",
    );
    assert!(messages(&report).contains("unterminated double quote"));
}

#[test]
fn rejects_empty_commands() {
    let report = validate(
        &manifest("hello-trick", "  []", "\"   \""),
        "# hello-trick\n",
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
    assert!(text.contains("TRICK.md"), "{text}");
    assert!(text.contains("should start with an H1 heading"), "{text}");
}

#[test]
fn loaded_trick_exposes_manifest_and_docs() {
    let dir = tempdir().unwrap();
    let root = write_trick(dir.path(), "hello-trick");
    let trick = LoadedTrick::load(&root).unwrap();

    assert_eq!(trick.name(), "hello-trick");
    assert_eq!(trick.version(), "0.1.0");
    assert_eq!(trick.description(), "A test trick");
    assert!(trick.tags().is_empty());
    assert!(trick.inputs().is_empty());
    assert!(trick.doc().contains("# hello-trick"));
    assert_eq!(trick.root(), root);
    assert_eq!(trick.manifest_path(), root.join("trick.yaml"));
    assert_eq!(trick.doc_path(), root.join("TRICK.md"));
}

#[test]
fn loading_an_invalid_trick_returns_the_report() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), HELLO_YAML, "");
    fs::remove_file(root.join("TRICK.md")).unwrap();

    let error = LoadedTrick::load(&root).unwrap_err();
    match error {
        Error::Invalid { report, .. } => {
            assert!(!report.is_valid());
            assert!(report.error_count() >= 1);
        }
        other => panic!("expected invalid trick, got {other}"),
    }
}

#[test]
fn loading_a_missing_directory_reports_the_path() {
    let dir = tempdir().unwrap();
    let error = LoadedTrick::load(&dir.path().join("missing")).unwrap_err();
    assert!(matches!(error, Error::PathNotFound { .. }), "{error}");
}

#[test]
fn loads_from_a_manifest_file_path() {
    let dir = tempdir().unwrap();
    let root = write_files(dir.path(), HELLO_YAML, &doc_for("hello-trick"));
    let trick = LoadedTrick::load(&root.join("trick.yaml")).unwrap();
    assert_eq!(trick.root(), root);
    assert_eq!(trick.name(), "hello-trick");
}

#[test]
fn validates_trick_names() {
    assert!(validate_name("a").is_ok());
    assert!(validate_name("hello-trick").is_ok());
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
