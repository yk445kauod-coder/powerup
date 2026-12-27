#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;

use powerup_core::{LoadedPowerup, run_tests};
use tempfile::TempDir;

fn write_powerup(root: &TempDir, tests: &[(&str, &str)]) -> std::path::PathBuf {
    let dir = root.path().join("tested");
    fs::create_dir_all(dir.join("tests")).unwrap();
    fs::write(
        dir.join("powerup.yaml"),
        "name: tested\nversion: 0.1.0\ndescription: test\ninputs: []\nrun:\n  command: 'echo Hello'\n",
    )
    .unwrap();
    fs::write(dir.join("POWERUP.md"), "# tested\n\nTest docs.\n").unwrap();
    for (name, body) in tests {
        fs::write(dir.join("tests").join(name), body).unwrap();
    }
    dir
}

#[tokio::test]
async fn runs_passing_and_failing_tests() {
    let root = TempDir::new().unwrap();
    let dir = write_powerup(
        &root,
        &[
            (
                "pass.yaml",
                "name: pass\nexpect:\n  stdout_contains:\n    - Hello\n",
            ),
            (
                "fail.yaml",
                "name: fail\nexpect:\n  stdout_contains:\n    - Nope\n",
            ),
        ],
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let results = run_tests(&powerup).await.unwrap();

    assert_eq!(results.len(), 2);
    let pass = results.iter().find(|result| result.name == "pass").unwrap();
    let fail = results.iter().find(|result| result.name == "fail").unwrap();
    assert!(pass.passed);
    assert!(!fail.passed);
    assert_eq!(fail.failures, vec!["stdout did not contain `Nope`"]);
}

#[tokio::test]
async fn missing_tests_directory_is_an_error() {
    let root = TempDir::new().unwrap();
    let dir = write_powerup(&root, &[]);
    fs::remove_dir(dir.join("tests")).unwrap();
    let powerup = LoadedPowerup::load(&dir).unwrap();

    let error = run_tests(&powerup).await.unwrap_err();
    assert!(error.to_string().contains("no test files found"));
}

#[tokio::test]
async fn negative_assertions_reject_unwanted_output() {
    let root = TempDir::new().unwrap();
    let dir = write_powerup(
        &root,
        &[
            (
                "pass.yaml",
                "name: pass\nexpect:\n  stdout_not_contains:\n    - Nope\n",
            ),
            (
                "fail.yaml",
                "name: fail\nexpect:\n  stdout_not_contains:\n    - Hello\n",
            ),
        ],
    );
    let powerup = LoadedPowerup::load(&dir).unwrap();
    let results = run_tests(&powerup).await.unwrap();

    let pass = results.iter().find(|result| result.name == "pass").unwrap();
    let fail = results.iter().find(|result| result.name == "fail").unwrap();
    assert!(pass.passed);
    assert!(!fail.passed);
    assert_eq!(fail.failures, vec!["stdout unexpectedly contained `Hello`"]);
}
