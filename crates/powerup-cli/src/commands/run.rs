use anyhow::Result;
use powerup_core::{InputValues, RunOptions, Store, run_flow, run_powerup};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub async fn run(
    store: &Store,
    name: &str,
    inputs: InputValues,
    sandbox: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let powerup = store.resolve(name)?;
    let mut options = if json_output {
        RunOptions::captured(inputs)
    } else {
        RunOptions::new(inputs)
    };
    options.sandbox = sandbox;

    if powerup.manifest().is_flow() {
        let outcome = run_flow(&powerup, options, Some(store)).await?;
        if json_output {
            util::print_json(&json!({
                "name": powerup.name(),
                "version": powerup.version(),
                "kind": "flow",
                "success": outcome.success,
                "exitCode": outcome.exit_code(),
                "output": outcome.output,
                "steps": outcome.steps.iter().map(step_json).collect::<Vec<_>>(),
            }))?;
            return Ok(if outcome.success {
                0
            } else {
                util::exit_code(outcome.exit_code())
            });
        }

        for step in &outcome.steps {
            let mark = if step.skipped {
                printer.dim("·")
            } else if step.success {
                printer.green("✓")
            } else {
                printer.red("✗")
            };
            let label = if step.description.is_empty() {
                step.id.clone()
            } else {
                format!("{}  {}", step.id, step.description)
            };
            outln!("{mark} {label}");
            if let Some(error) = &step.error {
                outln!("    {}", printer.red(error));
            } else if !step.success && !step.stderr.trim().is_empty() {
                outln!("    {}", printer.red(step.stderr.trim_end()));
            }
        }
        if !outcome.output.is_empty() {
            outln!();
            out!("{}", outcome.output);
            if !outcome.output.ends_with('\n') {
                outln!();
            }
        }
        return Ok(if outcome.success {
            0
        } else {
            util::exit_code(outcome.exit_code())
        });
    }

    let outcome = run_powerup(&powerup, options).await?;

    if json_output {
        util::print_json(&json!({
            "name": powerup.name(),
            "version": powerup.version(),
            "kind": powerup.manifest().kind.as_str(),
            "command": outcome.command,
            "success": outcome.success(),
            "exitCode": outcome.exit_code(),
            "signal": outcome.signal(),
            "stdout": outcome.stdout,
            "stderr": outcome.stderr,
        }))?;
        return Ok(if outcome.success() {
            0
        } else {
            util::exit_code(outcome.code_or_1())
        });
    }

    if let Some(signal) = outcome.signal() {
        errln!(
            "{} command terminated by signal {signal}",
            printer.red("error:")
        );
        return Ok(1);
    }

    Ok(util::exit_code(outcome.code_or_1()))
}

fn step_json(step: &powerup_core::FlowStepOutcome) -> serde_json::Value {
    json!({
        "id": step.id,
        "kind": step.kind,
        "description": step.description,
        "command": step.command,
        "success": step.success,
        "skipped": step.skipped,
        "attempts": step.attempts,
        "exitCode": step.exit_code,
        "stdout": step.stdout,
        "stderr": step.stderr,
        "error": step.error,
    })
}
