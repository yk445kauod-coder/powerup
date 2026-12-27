#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use powerup_core::{InputValues, LoadedPowerup, RunOptions, run_powerup};

fn pdf_powerup() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../powerups/data/pdf-table")
}

#[tokio::test]
async fn runs_the_rust_wasm_powerup_with_captured_output() {
    let root = pdf_powerup();
    let powerup = LoadedPowerup::load(&root).unwrap();
    let pdf = root.join("fixtures/compressed-invoice.pdf");
    let mut inputs = InputValues::new();
    inputs.insert("pdf".to_owned(), pdf.display().to_string());
    let outcome = run_powerup(&powerup, RunOptions::captured(inputs))
        .await
        .unwrap();
    assert!(outcome.success());
    let stdout = outcome.stdout.unwrap();
    assert!(stdout.contains("Product,Qty,Price"));
    assert!(stdout.contains("Widget,2,10.00"));
    assert!(!stdout.contains("Total"));
}

#[test]
fn wasm_field_serializes_and_round_trips() {
    let yaml = r#"
name: wasm-demo
version: 0.1.0
description: A Wasm demo
wasm:
  artifact: demo.wasm
  source: src/lib.rs
  timeout_seconds: 30
"#;
    let manifest = powerup_core::Manifest::from_yaml_str(yaml).unwrap();
    let spec = manifest.wasm.as_ref().unwrap();
    assert_eq!(spec.artifact, "demo.wasm");
    assert_eq!(spec.source, "src/lib.rs");
    assert_eq!(spec.timeout_seconds, Some(30));
    let encoded = manifest.to_yaml_string().unwrap();
    assert!(encoded.contains("artifact: demo.wasm"));
    let again = powerup_core::Manifest::from_yaml_str(&encoded).unwrap();
    assert_eq!(again.wasm, manifest.wasm);
}

#[test]
fn executable_cannot_mix_run_and_wasm() {
    let yaml = r#"
name: mixed
version: 0.1.0
description: Mixed execution modes
run:
  command: "echo hi"
wasm:
  artifact: mixed.wasm
"#;
    let manifest = powerup_core::Manifest::from_yaml_str(yaml).unwrap();
    let issues = powerup_core::manifest_issues(&manifest, std::path::Path::new("powerup.yaml"));
    assert!(
        issues
            .iter()
            .any(|issue| issue.message.contains("both run and wasm")),
        "{issues:?}"
    );
}

#[test]
fn wasm_artifact_must_be_relative_wasm() {
    let yaml = r#"
name: bad-wasm
version: 0.1.0
description: Bad artifact
wasm:
  artifact: ../escape.bin
"#;
    let manifest = powerup_core::Manifest::from_yaml_str(yaml).unwrap();
    let issues = powerup_core::manifest_issues(&manifest, std::path::Path::new("powerup.yaml"));
    assert!(
        issues
            .iter()
            .any(|issue| issue.message.contains("relative path")),
        "{issues:?}"
    );
}
