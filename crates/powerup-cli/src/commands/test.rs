use std::path::Path;

use anyhow::Result;
use powerup_core::{Catalog, LoadedPowerup, Store, TestResult, run_tests_with_store};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub async fn run(
    store: &Store,
    target: Option<&str>,
    all: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    if all {
        return run_all(store, target.unwrap_or("powerups"), printer, json_output).await;
    }
    run_one(store, target.unwrap_or("."), printer, json_output).await
}

async fn run_one(store: &Store, target: &str, printer: Printer, json_output: bool) -> Result<u8> {
    let powerup = resolve(store, target)?;
    let results = run_tests_with_store(&powerup, Some(store)).await?;
    let passed = results.iter().filter(|result| result.passed).count();
    let failed = results.len() - passed;

    if json_output {
        util::print_json(&json!({
            "mode": "one",
            "name": powerup.name(),
            "version": powerup.version(),
            "path": powerup.root().display().to_string(),
            "total": results.len(),
            "passed": passed,
            "failed": failed,
            "tests": results.iter().map(test_json).collect::<Vec<_>>(),
        }))?;
    } else {
        outln!(
            "{} {} test(s) for {}: {} passed, {} failed",
            printer.sparkle(),
            results.len(),
            printer.accent_bold(powerup.name()),
            printer.green(passed),
            if failed == 0 {
                printer.dim(failed)
            } else {
                printer.red(failed)
            }
        );
        for result in &results {
            print_result(result, printer);
        }
    }

    Ok(if failed == 0 { 0 } else { 1 })
}

async fn run_all(store: &Store, root: &str, printer: Printer, json_output: bool) -> Result<u8> {
    let catalog = Catalog::scan(Path::new(root))?;
    let executable: Vec<_> = catalog
        .entries
        .iter()
        .filter(|entry| entry.powerup.manifest().is_executable())
        .collect();
    let skills = catalog.len() - executable.len();
    let mut suites = Vec::new();
    let mut missing_tests = Vec::new();
    let mut passed = 0;
    let mut failed = 0;

    for entry in &executable {
        if !entry.powerup.root().join("tests").is_dir() {
            missing_tests.push(json!({
                "name": entry.name(),
                "path": entry.path().display().to_string(),
            }));
            continue;
        }
        let results = match run_tests_with_store(&entry.powerup, Some(store)).await {
            Ok(results) => results,
            Err(error) => {
                failed += 1;
                suites.push(json!({
                    "name": entry.name(),
                    "path": entry.path().display().to_string(),
                    "total": 0,
                    "passed": 0,
                    "failed": 1,
                    "error": error.to_string(),
                    "tests": [],
                }));
                continue;
            }
        };
        let suite_passed = results.iter().filter(|result| result.passed).count();
        let suite_failed = results.len() - suite_passed;
        passed += suite_passed;
        failed += suite_failed;
        suites.push(json!({
            "name": entry.name(),
            "path": entry.path().display().to_string(),
            "total": results.len(),
            "passed": suite_passed,
            "failed": suite_failed,
            "tests": results.iter().map(test_json).collect::<Vec<_>>(),
        }));
    }

    if json_output {
        util::print_json(&json!({
            "mode": "all",
            "root": catalog.root.display().to_string(),
            "executable": executable.len(),
            "skills": skills,
            "suites": suites,
            "passed": passed,
            "failed": failed,
            "missingTests": missing_tests,
            "problems": catalog.problems.iter().map(|problem| json!({
                "path": problem.path.display().to_string(),
                "error": problem.error.to_string(),
            })).collect::<Vec<_>>(),
        }))?;
    } else {
        outln!(
            "{} test --all: {} executable, {} skill(s), {} suite(s)",
            printer.sparkle(),
            executable.len(),
            skills,
            suites.len()
        );
        for suite in &suites {
            let total = suite["total"].as_u64().unwrap_or(0);
            let suite_passed = suite["passed"].as_u64().unwrap_or(0);
            let suite_failed = suite["failed"].as_u64().unwrap_or(0);
            let mark = if suite_failed == 0 {
                printer.green("✓")
            } else {
                printer.red("✗")
            };
            outln!(
                "  {mark} {} {}/{}",
                printer.accent_bold(suite["name"].as_str().unwrap_or("powerup")),
                suite_passed,
                total
            );
            if let Some(error) = suite["error"].as_str() {
                outln!("      {}", printer.red(error));
            }
            if let Some(tests) = suite["tests"].as_array() {
                for test in tests {
                    let failed_test = test["passed"].as_bool() == Some(false);
                    if failed_test {
                        outln!(
                            "      {} {}",
                            printer.red("✗"),
                            test["name"].as_str().unwrap_or("test")
                        );
                        if let Some(failures) = test["failures"].as_array() {
                            for failure in failures {
                                outln!("        {}", failure.as_str().unwrap_or("failure"));
                            }
                        }
                    }
                }
            }
        }
        for missing in &missing_tests {
            outln!(
                "  {} {} has no tests/ directory",
                printer.yellow("!"),
                printer.accent_bold(missing["name"].as_str().unwrap_or("powerup"))
            );
        }
        for problem in &catalog.problems {
            outln!(
                "  {} {}: {}",
                printer.yellow("problem:"),
                problem.path.display(),
                problem.error
            );
        }
        outln!(
            "  {} passed, {} failed, {} missing test suite(s)",
            printer.green(passed),
            if failed == 0 {
                printer.dim(failed)
            } else {
                printer.red(failed)
            },
            missing_tests.len()
        );
    }

    Ok(
        if failed == 0 && missing_tests.is_empty() && catalog.problems.is_empty() {
            0
        } else {
            1
        },
    )
}

fn resolve(store: &Store, target: &str) -> Result<LoadedPowerup> {
    let path = Path::new(target);
    if path.exists() {
        return Ok(LoadedPowerup::load(path)?);
    }
    Ok(store.resolve(target)?)
}

fn test_json(result: &TestResult) -> serde_json::Value {
    json!({
        "name": result.name,
        "path": result.path.display().to_string(),
        "passed": result.passed,
        "exitCode": result.exit_code,
        "failures": result.failures,
        "stdout": result.stdout,
        "stderr": result.stderr,
    })
}

fn print_result(result: &TestResult, printer: Printer) {
    let mark = if result.passed {
        printer.green("✓")
    } else {
        printer.red("✗")
    };
    outln!("  {mark} {}", result.name);
    for failure in &result.failures {
        outln!("      {}", printer.red(failure));
    }
    if !result.passed {
        if let Some(stdout) = excerpt(&result.stdout) {
            outln!("      {} {stdout}", printer.dim("stdout:"));
        }
        if let Some(stderr) = excerpt(&result.stderr) {
            outln!("      {} {stderr}", printer.dim("stderr:"));
        }
    }
}

fn excerpt(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut excerpt: String = trimmed.chars().take(400).collect();
    if trimmed.chars().count() > 400 {
        excerpt.push('…');
    }
    Some(excerpt.replace('\n', "\n              "))
}
