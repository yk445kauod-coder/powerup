use std::path::Path;

use anyhow::Result;
use powerup_core::{LoadedPowerup, Store, TestResult, run_tests_with_store};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub async fn run(store: &Store, target: &str, printer: Printer, json_output: bool) -> Result<u8> {
    let powerup = resolve(store, target)?;
    let results = run_tests_with_store(&powerup, Some(store)).await?;
    let passed = results.iter().filter(|result| result.passed).count();
    let failed = results.len() - passed;

    if json_output {
        util::print_json(&json!({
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
