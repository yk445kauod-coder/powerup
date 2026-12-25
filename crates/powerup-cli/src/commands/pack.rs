use std::env;
use std::path::Path;

use anyhow::{Context, Result};
use powerup_core::Store;
use powerup_core::pack::{self, default_file_name};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(
    store: &Store,
    name: &str,
    output: Option<&Path>,
    force: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let powerup = store.resolve(name)?;
    let output = match output {
        Some(path) => path.to_path_buf(),
        None => env::current_dir()
            .context("could not determine the current directory")?
            .join(default_file_name(powerup.name(), powerup.version())),
    };

    let outcome = pack::pack(powerup.root(), &output, force)?;
    if json_output {
        util::print_json(&json!({
            "name": outcome.name,
            "version": outcome.version,
            "path": outcome.path.display().to_string(),
            "files": outcome.files,
            "bytes": outcome.bytes,
            "checksum": outcome.checksum,
            "checksumPath": outcome.checksum_path.display().to_string(),
        }))?;
        return Ok(0);
    }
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
        "  {} sha256 {}",
        printer.bold("checksum:"),
        printer.dim(&outcome.checksum)
    );
    outln!(
        "  {} {}",
        printer.bold("sidecar:"),
        printer.dim(outcome.checksum_path.display().to_string())
    );
    outln!(
        "  {} {}",
        printer.bold("install:"),
        printer.accent(format!("powerup install {}", outcome.path.display()))
    );

    Ok(0)
}
