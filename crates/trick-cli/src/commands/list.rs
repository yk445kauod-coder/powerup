use anyhow::Result;
use trick_core::Store;

use crate::style::Printer;

pub fn run(store: &Store, printer: Printer) -> Result<u8> {
    let discovery = store.discover()?;

    if discovery.is_empty() {
        outln!(
            "No tricks found. Create one with {}",
            printer.accent("trick new hello-trick")
        );
    } else {
        print_table(&discovery.tricks, printer);
    }

    for problem in &discovery.problems {
        errln!(
            "{} could not load {} ({}): {}",
            printer.yellow("warning:"),
            problem.path.display(),
            problem.scope,
            problem.error
        );
    }

    Ok(0)
}

fn print_table(tricks: &[trick_core::ListedTrick], printer: Printer) {
    let name_width = tricks
        .iter()
        .map(|trick| trick.name().chars().count())
        .chain(std::iter::once("NAME".len()))
        .max()
        .unwrap_or(4);
    let version_width = tricks
        .iter()
        .map(|trick| trick.version().chars().count())
        .chain(std::iter::once("VERSION".len()))
        .max()
        .unwrap_or(7);

    outln!(
        "{}",
        printer.accent_bold(format!(
            "{:<name_width$}  {:<version_width$}  {:<9}  {}",
            "NAME", "VERSION", "SOURCE", "DESCRIPTION"
        ))
    );

    for trick in tricks {
        outln!(
            "{:<name_width$}  {:<version_width$}  {:<9}  {}",
            trick.name(),
            trick.version(),
            trick.scope.label(),
            trick.description()
        );
    }

    outln!();
    outln!(
        "{}",
        printer.dim(format!(
            "{} trick{}",
            tricks.len(),
            if tricks.len() == 1 { "" } else { "s" }
        ))
    );
}
