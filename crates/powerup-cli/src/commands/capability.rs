use std::path::{Path, PathBuf};

use anyhow::Result;
use powerup_core::capability::{
    CapabilityRunOptions, CapabilityStore, ResumeInput, validate_capability,
};
use powerup_core::{Paths, resume_capability, run_capability};
use serde_json::json;

use crate::cli::CapabilityCommand;
use crate::style::Printer;
use crate::util;

pub async fn run(command: CapabilityCommand, printer: Printer, json_output: bool) -> Result<u8> {
    match command {
        CapabilityCommand::List => list(printer, json_output),
        CapabilityCommand::Show { name } => show(&name, printer, json_output),
        CapabilityCommand::Validate { path } => validate(path.as_deref(), printer, json_output),
        CapabilityCommand::Run {
            name,
            input,
            workspace,
            in_place,
        } => {
            run_command(
                &name,
                &input,
                workspace.as_deref(),
                in_place,
                printer,
                json_output,
            )
            .await
        }
        CapabilityCommand::Resume {
            run,
            artifacts,
            answer,
            retry,
        } => {
            resume(
                &run,
                artifacts.as_deref(),
                answer.as_deref(),
                retry,
                printer,
                json_output,
            )
            .await
        }
    }
}

fn store() -> Result<CapabilityStore> {
    Ok(CapabilityStore::new(Paths::discover()?))
}

fn list(printer: Printer, json_output: bool) -> Result<u8> {
    let discovery = store()?.discover()?;
    if json_output {
        let capabilities = discovery
            .capabilities
            .iter()
            .map(|capability| {
                json!({
                    "id": capability.id(),
                    "version": capability.manifest().version,
                    "domain": capability.manifest().domain.as_str(),
                    "title": capability.manifest().title,
                    "maturity": capability.manifest().maturity.as_str(),
                    "root": capability.root(),
                })
            })
            .collect::<Vec<_>>();
        let problems = discovery
            .problems
            .iter()
            .map(|problem| {
                json!({
                    "path": problem.path,
                    "error": problem.error.to_string(),
                })
            })
            .collect::<Vec<_>>();
        util::print_json(&json!({
            "capabilities": capabilities,
            "problems": problems,
            "count": discovery.capabilities.len(),
        }))?;
        return Ok(0);
    }
    if discovery.capabilities.is_empty() {
        outln!("No capabilities found in ./capabilities or ~/.powerup/capabilities.");
    }
    for capability in &discovery.capabilities {
        outln!(
            "{} {} {}",
            printer.accent_bold(capability.id()),
            printer.dim(capability.manifest().version.as_str()),
            capability.manifest().title
        );
        outln!(
            "  {} · {}",
            capability.manifest().domain.as_str(),
            capability.manifest().maturity.as_str()
        );
    }
    for problem in &discovery.problems {
        errln!("warning: {}: {}", problem.path.display(), problem.error);
    }
    Ok(0)
}

fn show(name: &str, printer: Printer, json_output: bool) -> Result<u8> {
    let capability = store()?.resolve(name)?;
    if json_output {
        util::print_json(&json!({
            "manifest": capability.manifest(),
            "doc": capability.doc(),
            "root": capability.root(),
        }))?;
        return Ok(0);
    }
    outln!("{}", printer.accent_bold(capability.id()));
    outln!("{}", capability.manifest().title);
    outln!(
        "{} {} · {} · {}",
        capability.manifest().version,
        capability.manifest().domain.as_str(),
        capability.manifest().maturity.as_str(),
        capability.root().display()
    );
    if !capability.manifest().description.is_empty() {
        outln!("\n{}", capability.manifest().description);
    }
    if !capability.manifest().environment.is_empty() {
        outln!(
            "\nenvironment: {}",
            capability.manifest().environment.join(", ")
        );
    }
    if !capability.manifest().inputs.is_empty() {
        outln!("\ninputs:");
        for input in &capability.manifest().inputs {
            outln!(
                "  {} ({}){}",
                input.name,
                input.kind.as_str(),
                if input.required { " required" } else { "" }
            );
        }
    }
    if !capability.manifest().outputs.is_empty() {
        outln!("\noutputs:");
        for output in &capability.manifest().outputs {
            outln!("  {} ({:?})", output.name, output.kind);
        }
    }
    outln!("\n{}", capability.doc());
    Ok(0)
}

fn validate(path: Option<&Path>, printer: Printer, json_output: bool) -> Result<u8> {
    let path = path.unwrap_or_else(|| Path::new("."));
    let path = if path.is_file() {
        path.parent().unwrap_or(Path::new("."))
    } else {
        path
    };
    let report = validate_capability(path)?;
    if json_output {
        let issues = report
            .issues
            .iter()
            .map(|issue| {
                json!({
                    "severity": issue.severity.to_string(),
                    "message": issue.message,
                    "file": issue.file,
                    "line": issue.line,
                    "column": issue.column,
                })
            })
            .collect::<Vec<_>>();
        util::print_json(&json!({
            "valid": report.is_valid(),
            "root": report.root,
            "manifestPath": report.manifest_path,
            "docPath": report.doc_path,
            "errors": report.error_count(),
            "warnings": report.warning_count(),
            "issues": issues,
        }))?;
    } else if report.is_valid() {
        outln!("{}", printer.green("capability is valid"));
        outln!("{}", report);
    } else {
        errln!("{}", report);
    }
    Ok(if report.is_valid() { 0 } else { 1 })
}

async fn run_command(
    name: &str,
    input: &[String],
    workspace: Option<&Path>,
    in_place: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let store = store()?;
    let capability = store.resolve(name)?;
    let workspace = match workspace {
        Some(path) => path.to_path_buf(),
        None => Paths::discover()?.project_dir().to_path_buf(),
    };
    let inputs = util::parse_inputs(input)?;
    let outcome = run_capability(
        &capability,
        CapabilityRunOptions {
            inputs,
            workspace,
            isolate: !in_place,
        },
    )
    .await?;
    report_outcome(&outcome, printer, json_output)
}

async fn resume(
    run: &Path,
    artifacts: Option<&Path>,
    answer: Option<&Path>,
    retry: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let outcome = resume_capability(
        run,
        ResumeInput {
            artifacts: artifacts.map(PathBuf::from),
            answers: answer.map(PathBuf::from),
            retry,
        },
    )
    .await?;
    report_outcome(&outcome, printer, json_output)
}

fn report_outcome(
    outcome: &powerup_core::capability::CapabilityOutcome,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    if json_output {
        util::print_json(&json!({
            "runId": outcome.state.run_id,
            "status": outcome.state.status,
            "worktree": outcome.paths.worktree,
            "runDir": outcome.paths.run_dir,
            "evidencePath": outcome.evidence_path,
            "patchPath": outcome.paths.patch_path,
            "steps": outcome.state.steps.iter().map(|step| json!({
                "id": step.id,
                "status": step.status,
                "exitCode": step.exit_code,
                "stdout": step.stdout,
                "stderr": step.stderr,
                "error": step.error,
            })).collect::<Vec<_>>(),
        }))?;
    } else {
        outln!(
            "{} {}",
            printer.accent_bold(outcome.state.capability_id.as_str()),
            status_label(outcome.state.status)
        );
        outln!("run: {}", outcome.paths.run_dir.display());
        outln!("worktree: {}", outcome.paths.worktree.display());
        if let Some(path) = &outcome.evidence_path {
            outln!("evidence: {}", path.display());
        }
    }
    Ok(
        if outcome.state.status == powerup_core::capability::RunStatus::Failed {
            1
        } else {
            0
        },
    )
}

fn status_label(status: powerup_core::capability::RunStatus) -> &'static str {
    match status {
        powerup_core::capability::RunStatus::Created => "created",
        powerup_core::capability::RunStatus::Running => "running",
        powerup_core::capability::RunStatus::AwaitingAgent => "awaiting agent",
        powerup_core::capability::RunStatus::AwaitingHuman => "awaiting human",
        powerup_core::capability::RunStatus::Passed => "passed",
        powerup_core::capability::RunStatus::Failed => "failed",
        powerup_core::capability::RunStatus::Cancelled => "cancelled",
    }
}
