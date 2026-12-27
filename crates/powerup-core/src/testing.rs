//! Declarative tests for executable powerups.
//!
//! A powerup ships `tests/*.yaml`. Each file describes inputs and assertions,
//! so an agent can verify a capability before installing or trusting it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, Result};
use crate::flow::run_flow;
use crate::runner::{RunOptions, run_powerup};
use crate::store::Store;
use crate::validate::LoadedPowerup;

/// One `tests/*.yaml` file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestSpec {
    /// Optional display name; defaults to the file stem.
    #[serde(default)]
    pub name: String,
    /// Inputs passed to the powerup.
    #[serde(default)]
    pub inputs: BTreeMap<String, String>,
    /// Assertions checked after the run.
    #[serde(default)]
    pub expect: TestExpectation,
}

/// Assertions for one test.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct TestExpectation {
    /// Expected process exit code. Defaults to 0.
    #[serde(default)]
    pub exit_code: Option<i32>,
    /// Substrings that must appear in stdout.
    #[serde(default)]
    pub stdout_contains: Vec<String>,
    /// Substrings that must not appear in stdout.
    #[serde(default)]
    pub stdout_not_contains: Vec<String>,
    /// Substrings that must appear in stderr.
    #[serde(default)]
    pub stderr_contains: Vec<String>,
    /// Substrings that must not appear in stderr.
    #[serde(default)]
    pub stderr_not_contains: Vec<String>,
}

impl TestSpec {
    pub fn name_or(&self, path: &Path) -> String {
        if self.name.is_empty() {
            path.file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or("test")
                .to_owned()
        } else {
            self.name.clone()
        }
    }
}

/// The outcome of one test.
#[derive(Debug, Clone)]
pub struct TestResult {
    pub name: String,
    pub path: PathBuf,
    pub passed: bool,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub failures: Vec<String>,
}

/// A loaded test file.
#[derive(Debug, Clone)]
pub struct TestCase {
    pub path: PathBuf,
    pub spec: TestSpec,
}

/// Finds and parses `tests/*.yaml` and `tests/*.yml`.
pub fn load_tests(powerup: &LoadedPowerup) -> Result<Vec<TestCase>> {
    let tests_dir = powerup.root().join("tests");
    if !tests_dir.is_dir() {
        return Err(Error::TestsMissing { dir: tests_dir });
    }

    let mut paths = Vec::new();
    for entry in fs::read_dir(&tests_dir).map_err(|source| Error::Inspect {
        path: tests_dir.clone(),
        source,
    })? {
        let entry = entry.map_err(|source| Error::Inspect {
            path: tests_dir.clone(),
            source,
        })?;
        let path = entry.path();
        if path.is_file()
            && matches!(
                path.extension().and_then(|value| value.to_str()),
                Some("yaml" | "yml")
            )
        {
            paths.push(path);
        }
    }
    paths.sort();

    if paths.is_empty() {
        return Err(Error::TestsMissing { dir: tests_dir });
    }

    paths
        .into_iter()
        .map(|path| {
            let yaml = fs::read_to_string(&path).map_err(|source| Error::Read {
                path: path.clone(),
                source,
            })?;
            let spec = serde_yaml::from_str(&yaml).map_err(|source| Error::Yaml {
                path: path.clone(),
                source,
            })?;
            Ok(TestCase { path, spec })
        })
        .collect()
}

/// Runs one test case with captured output.
pub async fn run_test(powerup: &LoadedPowerup, case: &TestCase) -> Result<TestResult> {
    run_test_with_store(powerup, case, None).await
}

/// Runs one test case, resolving child powerups through the store when needed.
pub async fn run_test_with_store(
    powerup: &LoadedPowerup,
    case: &TestCase,
    store: Option<&Store>,
) -> Result<TestResult> {
    if !powerup.manifest().is_executable() {
        return Err(Error::NotExecutable {
            name: powerup.name().to_owned(),
        });
    }

    let options = RunOptions {
        inputs: case.spec.inputs.clone(),
        capture: true,
        cwd: Some(powerup.root().to_path_buf()),
        sandbox: false,
    };
    let (stdout, stderr, exit_code) = if powerup.manifest().is_flow() {
        let outcome = run_flow(powerup, options, store).await?;
        let stderr = outcome
            .steps
            .iter()
            .flat_map(|step| step.stderr.lines().chain(step.error.as_deref()))
            .collect::<Vec<_>>()
            .join("\n");
        let exit_code = outcome.exit_code();
        (outcome.output, stderr, Some(exit_code))
    } else {
        let outcome = run_powerup(powerup, options).await?;
        (
            outcome.stdout.clone().unwrap_or_default(),
            outcome.stderr.clone().unwrap_or_default(),
            outcome.exit_code(),
        )
    };
    let expected_code = case.spec.expect.exit_code.unwrap_or(0);
    let actual_code = exit_code.unwrap_or(1);

    let mut failures = Vec::new();
    if actual_code != expected_code {
        failures.push(format!(
            "expected exit code {expected_code}, got {actual_code}"
        ));
    }
    for expected in &case.spec.expect.stdout_contains {
        if !stdout.contains(expected) {
            failures.push(format!("stdout did not contain `{expected}`"));
        }
    }
    for unexpected in &case.spec.expect.stdout_not_contains {
        if stdout.contains(unexpected) {
            failures.push(format!("stdout unexpectedly contained `{unexpected}`"));
        }
    }
    for expected in &case.spec.expect.stderr_contains {
        if !stderr.contains(expected) {
            failures.push(format!("stderr did not contain `{expected}`"));
        }
    }
    for unexpected in &case.spec.expect.stderr_not_contains {
        if stderr.contains(unexpected) {
            failures.push(format!("stderr unexpectedly contained `{unexpected}`"));
        }
    }

    Ok(TestResult {
        name: case.spec.name_or(&case.path),
        path: case.path.clone(),
        passed: failures.is_empty(),
        exit_code,
        stdout,
        stderr,
        failures,
    })
}

/// Runs every test in a powerup.
pub async fn run_tests(powerup: &LoadedPowerup) -> Result<Vec<TestResult>> {
    run_tests_with_store(powerup, None).await
}

/// Runs every test in a powerup, resolving flow children through the store.
pub async fn run_tests_with_store(
    powerup: &LoadedPowerup,
    store: Option<&Store>,
) -> Result<Vec<TestResult>> {
    let cases = load_tests(powerup)?;
    let mut results = Vec::with_capacity(cases.len());
    for case in &cases {
        results.push(run_test_with_store(powerup, case, store).await?);
    }
    Ok(results)
}
