use anyhow::Result;
use powerup_core::{InputValues, RunOptions, Store, run_powerup};

use crate::style::Printer;
use crate::util;

pub async fn run(store: &Store, name: &str, inputs: InputValues, printer: Printer) -> Result<u8> {
    let powerup = store.resolve(name)?;
    let outcome = run_powerup(&powerup, RunOptions::new(inputs)).await?;

    if let Some(signal) = outcome.signal() {
        errln!(
            "{} command terminated by signal {signal}",
            printer.red("error:")
        );
        return Ok(1);
    }

    Ok(util::exit_code(outcome.code_or_1()))
}
