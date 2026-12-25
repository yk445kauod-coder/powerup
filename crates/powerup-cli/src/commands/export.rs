use std::path::PathBuf;

use anyhow::{Context, Result};
use powerup_core::{Store, export_skill};

use crate::style::Printer;

pub fn run(
    store: &Store,
    name: &str,
    output: Option<PathBuf>,
    force: bool,
    printer: Printer,
) -> Result<u8> {
    let powerup = store.resolve(name)?;
    let target = match output {
        Some(output) => output,
        None => std::env::current_dir()
            .context("could not determine the current directory")?
            .join(format!("{}-skill", powerup.name())),
    };

    let outcome = export_skill(&powerup, &target, force)?;
    outln!(
        "{} exported {} to {}",
        printer.sparkle(),
        printer.accent_bold(&outcome.name),
        printer.dim(outcome.root.display().to_string())
    );
    outln!(
        "  {} {}",
        printer.bold("skill:"),
        printer.accent(outcome.skill_path.display().to_string())
    );
    Ok(0)
}
