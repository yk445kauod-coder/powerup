use anyhow::Result;
use powerup_core::Store;
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(store: &Store, printer: Printer, json_output: bool) -> Result<u8> {
    let discovery = store.discover()?;

    if json_output {
        let powerups = discovery
            .powerups
            .iter()
            .map(|listed| {
                json!({
                    "name": listed.name(),
                    "version": listed.version(),
                    "description": listed.description(),
                    "scope": listed.scope.label(),
                    "kind": listed.powerup.manifest().kind.as_str(),
                    "path": listed.path().display().to_string(),
                    "tags": listed.powerup.tags(),
                })
            })
            .collect::<Vec<_>>();
        let problems = discovery
            .problems
            .iter()
            .map(|problem| {
                json!({
                    "path": problem.path.display().to_string(),
                    "scope": problem.scope.label(),
                    "error": problem.error.to_string(),
                })
            })
            .collect::<Vec<_>>();
        util::print_json(&json!({
            "cwd": store.paths().project_dir().display().to_string(),
            "powerups": powerups,
            "problems": problems,
        }))?;
        return Ok(0);
    }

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
