use std::path::Path;

use anyhow::Result;
use powerup_core::{Severity, validate_path};

use crate::style::Printer;

pub fn run(path: &Path, printer: Printer) -> Result<u8> {
    let report = validate_path(path)?;
    let valid = report.is_valid();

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
