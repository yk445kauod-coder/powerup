use std::env;
use std::path::Path;

use anyhow::{Context, Result};
use powerup_core::Store;
use powerup_core::pack::{self, default_file_name};

use crate::style::Printer;

pub fn run(
    store: &Store,
    name: &str,
    output: Option<&Path>,
    force: bool,
    printer: Printer,
) -> Result<u8> {
    let powerup = store.resolve(name)?;
    let output = match output {
        Some(path) => path.to_path_buf(),
        None => env::current_dir()
            .context("could not determine the current directory")?
            .join(default_file_name(powerup.name(), powerup.version())),
    };

    let outcome = pack::pack(powerup.root(), &output, force)?;
    outln!(
        "{} packed {} {} to {}",
        printer.sparkle(),
        printer.accent_bold(&outcome.name),
        printer.dim(&outcome.version),
        printer.accent(outcome.path.display().to_string())
    );
    outln!(
        "  {} {} files, {} KiB",
        printer.bold("contents:"),
        outcome.files,
        outcome.bytes.div_ceil(1024)
    );
    outln!(
        "  {} {}",
        printer.bold("install:"),
        printer.accent(format!("powerup install {}", outcome.path.display()))
    );

    Ok(0)
}
