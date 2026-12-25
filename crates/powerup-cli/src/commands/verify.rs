use std::path::Path;

use anyhow::Result;
use powerup_core::pack;
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(path: &Path, expected: Option<&str>, printer: Printer, json_output: bool) -> Result<u8> {
    let outcome = pack::verify(path, expected)?;

    if json_output {
        util::print_json(&json!({
            "path": outcome.path.display().to_string(),
            "checksum": outcome.checksum,
            "checksumPath": outcome.checksum_path.map(|path| path.display().to_string()),
            "verified": true,
        }))?;
        return Ok(0);
    }

    outln!(
        "{} verified {}",
        printer.sparkle(),
        printer.accent_bold(outcome.path.display().to_string())
    );
    outln!(
        "  {} sha256 {}",
        printer.bold("checksum:"),
        printer.dim(&outcome.checksum)
    );
    Ok(0)
}
