use anyhow::Result;
use powerup_core::{ListedPowerup, Store};
use serde_json::json;

use crate::cli::KindArg;
use crate::style::Printer;
use crate::util;

pub fn run(
    store: &Store,
    category: Option<&str>,
    tag: Option<&str>,
    kind: Option<KindArg>,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let mut discovery = store.discover()?;
    discovery
        .powerups
        .retain(|listed| matches_filters(listed, category, tag, kind));

    if json_output {
        let powerups = discovery
            .powerups
            .iter()
            .map(listed_json)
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
            "filters": {
                "category": category,
                "tag": tag,
                "kind": kind.map(KindArg::label),
            },
            "count": discovery.powerups.len(),
            "powerups": powerups,
            "problems": problems,
        }))?;
        return Ok(0);
    }

    if discovery.is_empty() {
        outln!(
            "No powerups found{}. Create one with {}",
            filter_suffix(category, tag, kind),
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

fn matches_filters(
    listed: &ListedPowerup,
    category: Option<&str>,
    tag: Option<&str>,
    kind: Option<KindArg>,
) -> bool {
    if let Some(category) = category
        && !listed
            .powerup
            .category()
            .eq_ignore_ascii_case(category.trim())
    {
        return false;
    }
    if let Some(tag) = tag
        && !listed
            .powerup
            .tags()
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(tag.trim()))
    {
        return false;
    }
    if let Some(kind) = kind
        && listed.powerup.manifest().kind.as_str() != kind.label()
    {
        return false;
    }
    true
}

fn filter_suffix(category: Option<&str>, tag: Option<&str>, kind: Option<KindArg>) -> String {
    let mut parts = Vec::new();
    if let Some(category) = category {
        parts.push(format!("category `{category}`"));
    }
    if let Some(tag) = tag {
        parts.push(format!("tag `{tag}`"));
    }
    if let Some(kind) = kind {
        parts.push(format!("kind `{}`", kind.label()));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" for {}", parts.join(", "))
    }
}

fn listed_json(listed: &ListedPowerup) -> serde_json::Value {
    json!({
        "name": listed.name(),
        "version": listed.version(),
        "description": listed.description(),
        "scope": listed.scope.label(),
        "kind": listed.powerup.manifest().kind.as_str(),
        "category": listed.powerup.category(),
        "path": listed.path().display().to_string(),
        "tags": listed.powerup.tags(),
    })
}

fn print_table(powerups: &[ListedPowerup], printer: Printer) {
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
    let category_width = powerups
        .iter()
        .map(|powerup| powerup.powerup.category().chars().count())
        .chain(std::iter::once("CATEGORY".len()))
        .max()
        .unwrap_or(8);

    outln!(
        "{}",
        printer.accent_bold(format!(
            "{:<name_width$}  {:<version_width$}  {:<category_width$}  {:<9}  {:<10}  {}",
            "NAME", "VERSION", "CATEGORY", "SOURCE", "KIND", "DESCRIPTION"
        ))
    );

    for powerup in powerups {
        outln!(
            "{:<name_width$}  {:<version_width$}  {:<category_width$}  {:<9}  {:<10}  {}",
            powerup.name(),
            powerup.version(),
            powerup.powerup.category(),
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
