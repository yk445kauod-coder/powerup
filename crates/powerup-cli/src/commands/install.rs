use std::path::Path;

use anyhow::Result;
use powerup_core::{Store, pack};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(
    store: &Store,
    path: &Path,
    force: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let outcome = if pack::looks_like_pack(path) {
        store.install_archive(path, force)?
    } else {
        store.install(path, force)?
    };

    let installed = store.resolve(&outcome.name)?;
    if json_output {
        util::print_json(&json!({
            "name": outcome.name,
            "target": outcome.target.display().to_string(),
            "replaced": outcome.replaced,
            "kind": installed.manifest().kind.as_str(),
            "version": installed.version(),
            "skill": installed.manifest().is_skill(),
        }))?;
        return Ok(0);
    }

    let verb = if outcome.replaced {
        "replaced"
    } else {
        "installed"
    };
    outln!(
        "{} {} {} {}",
        printer.sparkle(),
        printer.accent_bold(verb),
        printer.accent_bold(&outcome.name),
        printer.dim(format!("at {}", outcome.target.display()))
    );
    if installed.manifest().is_skill() {
        outln!(
            "  {} {}",
            printer.bold("show:"),
            printer.accent(format!("powerup show {}", outcome.name))
        );
        outln!(
            "  {} {}",
            printer.bold("export:"),
            printer.accent(format!("powerup export skill {}", outcome.name))
        );
    } else {
        outln!(
            "  {} {}",
            printer.bold("run:"),
            printer.accent(format!("powerup run {}", outcome.name))
        );
    }

    Ok(0)
}
