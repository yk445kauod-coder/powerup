use anyhow::Result;
use powerup_core::Store;

use crate::style::Printer;

pub fn run(store: &Store, printer: Printer) -> Result<u8> {
    let discovery = store.discover()?;

    if discovery.is_empty() {
        outln!(
            "No powerups found. Create one with {}",
            printer.accent("powerup new hello-powerup")
        );
    } else {
        print_table(&discovery.powerups, printer);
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

fn print_table(powerups: &[powerup_core::ListedPowerup], printer: Printer) {
    let name_width = powerups
        .iter()
        .map(|powerup| powerup.name().chars().count())
        .chain(std::iter::once("NAME".len()))
        .max()
        .unwrap_or(4);
    let version_width = powerups
        .iter()
        .map(|powerup| powerup.version().chars().count())
        .chain(std::iter::once("VERSION".len()))
        .max()
        .unwrap_or(7);

    outln!(
        "{}",
        printer.accent_bold(format!(
            "{:<name_width$}  {:<version_width$}  {:<9}  {:<10}  {}",
            "NAME", "VERSION", "SOURCE", "KIND", "DESCRIPTION"
        ))
    );

    for powerup in powerups {
        outln!(
            "{:<name_width$}  {:<version_width$}  {:<9}  {:<10}  {}",
            powerup.name(),
            powerup.version(),
            powerup.scope.label(),
            powerup.powerup.manifest().kind.as_str(),
            powerup.description()
        );
    }

    outln!();
    outln!(
        "{}",
        printer.dim(format!(
            "{} powerup{}",
            powerups.len(),
            if powerups.len() == 1 { "" } else { "s" }
        ))
    );
}
