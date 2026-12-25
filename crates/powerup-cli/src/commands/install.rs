use std::path::Path;

use anyhow::Result;
use powerup_core::{Store, pack};

use crate::style::Printer;

pub fn run(store: &Store, path: &Path, force: bool, printer: Printer) -> Result<u8> {
    let outcome = if pack::looks_like_pack(path) {
        store.install_archive(path, force)?
    } else {
        store.install(path, force)?
    };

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
    let installed = store.resolve(&outcome.name)?;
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
