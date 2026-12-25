use std::path::Path;

use anyhow::Result;
use powerup_core::{Severity, validate_path};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(path: &Path, printer: Printer, json_output: bool) -> Result<u8> {
    let report = validate_path(path)?;
    let valid = report.is_valid();

    if json_output {
        let issues = report
            .issues
            .iter()
            .map(|issue| {
                json!({
                    "severity": match issue.severity {
                        Severity::Error => "error",
                        Severity::Warning => "warning",
                    },
                    "message": issue.message,
                    "file": issue.file.as_ref().map(|file| file.display().to_string()),
                    "line": issue.line,
                    "column": issue.column,
                })
            })
            .collect::<Vec<_>>();
        util::print_json(&json!({
            "valid": valid,
            "root": report.root.display().to_string(),
            "manifestPath": report.manifest_path.display().to_string(),
            "docPath": report.doc_path.display().to_string(),
            "errors": report.error_count(),
            "warnings": report.warning_count(),
            "issues": issues,
        }))?;
        return Ok(if valid { 0 } else { 1 });
    }

    let mark = if valid {
        printer.green("✓")
    } else {
        printer.red("✗")
    };
    let verdict = if valid { "is valid" } else { "is invalid" };
    outln!(
        "{} {} {}",
        mark,
        printer.accent_bold(report.root.display()),
        verdict
    );

    if report.issues.is_empty() {
        outln!("  {}", printer.dim("no issues found"));
    }

    for issue in &report.issues {
        let severity = match issue.severity {
            Severity::Error => printer.red("error"),
            Severity::Warning => printer.yellow("warning"),
        };
        let mut location = String::new();
        if let Some(file) = &issue.file {
            location.push_str(&file.display().to_string());
            if let Some(line) = issue.line {
                location.push_str(&format!(":{line}"));
                if let Some(column) = issue.column {
                    location.push_str(&format!(":{column}"));
                }
            }
            location.push_str(": ");
        }
        outln!("  {severity}: {location}{}", issue.message);
    }

    let errors = report.error_count();
    let warnings = report.warning_count();
    if errors > 0 || warnings > 0 {
        outln!(
            "{}",
            printer.dim(format!("{errors} error(s), {warnings} warning(s)"))
        );
    }

    Ok(if valid { 0 } else { 1 })
}
