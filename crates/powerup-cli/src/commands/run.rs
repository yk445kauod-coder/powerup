use anyhow::Result;
use powerup_core::{InputValues, RunOptions, Store, run_powerup};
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
    let outcome = run_powerup(&powerup, options).await?;

    if json_output {
        util::print_json(&json!({
            "name": powerup.name(),
            "version": powerup.version(),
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
