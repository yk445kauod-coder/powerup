use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use powerup_core::Catalog;
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(
    path: Option<&Path>,
    output: Option<&Path>,
    markdown: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let root = path.unwrap_or_else(|| Path::new("powerups"));
    let catalog = Catalog::scan(root)?;

    if let Some(output) = output {
        write_output(&catalog, output)?;
        if !json_output {
            outln!(
                "{} wrote {} ({} powerups)",
                printer.sparkle(),
                printer.accent_bold(output.display().to_string()),
                catalog.len()
            );
        }
    }

    if markdown {
        out!("{}", catalog.to_markdown());
    } else if json_output {
        util::print_json(&json!({
            "root": catalog.root.display().to_string(),
            "count": catalog.len(),
            "categories": catalog.categories().into_iter().map(|(name, count)| json!({
                "name": name,
                "count": count,
            })).collect::<Vec<_>>(),
            "powerups": catalog.entries.iter().map(|entry| json!({
                "name": entry.name(),
                "version": entry.version(),
                "description": entry.description(),
                "category": entry.category,
                "tags": entry.tags(),
                "kind": entry.kind(),
                "path": entry.path().display().to_string(),
                "docPath": entry.doc_path().display().to_string(),
            })).collect::<Vec<_>>(),
            "problems": catalog.problems.iter().map(|problem| json!({
                "path": problem.path.display().to_string(),
                "error": problem.error.to_string(),
            })).collect::<Vec<_>>(),
        }))?;
    } else if !markdown && output.is_none() {
        print_catalog(&catalog, printer);
    }

    for problem in &catalog.problems {
        errln!(
            "{} {}: {}",
            printer.yellow("warning:"),
            problem.path.display(),
            problem.error
        );
    }

    Ok(if catalog.problems.is_empty() { 0 } else { 1 })
}

fn write_output(catalog: &Catalog, output: &Path) -> Result<()> {
    if let Some(parent) = output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .with_context(|| format!("could not create `{}`", parent.display()))?;
    }
    let text = if output
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
    {
        catalog.to_markdown()
    } else {
        let mut text = serde_json::to_string_pretty(&catalog_json(catalog))
            .context("could not serialize the catalog")?;
        text.push('\n');
        text
    };
    fs::write(output, text).with_context(|| format!("could not write `{}`", output.display()))?;
    Ok(())
}

fn catalog_json(catalog: &Catalog) -> serde_json::Value {
    json!({
        "root": catalog.root.display().to_string(),
        "count": catalog.len(),
        "categories": catalog.categories().into_iter().map(|(name, count)| json!({
            "name": name,
            "count": count,
        })).collect::<Vec<_>>(),
        "powerups": catalog.entries.iter().map(|entry| json!({
            "name": entry.name(),
            "version": entry.version(),
            "description": entry.description(),
            "category": entry.category,
            "tags": entry.tags(),
            "kind": entry.kind(),
            "path": entry.path().display().to_string(),
            "docPath": entry.doc_path().display().to_string(),
        })).collect::<Vec<_>>(),
        "problems": catalog.problems.iter().map(|problem| json!({
            "path": problem.path.display().to_string(),
            "error": problem.error.to_string(),
        })).collect::<Vec<_>>(),
    })
}

fn print_catalog(catalog: &Catalog, printer: Printer) {
    outln!(
        "{} {} powerups across {} categories in {}",
        printer.sparkle(),
        catalog.len(),
        catalog.categories().len(),
        printer.dim(catalog.root.display().to_string())
    );
    let mut current = "";
    for entry in &catalog.entries {
        if entry.category != current {
            current = &entry.category;
            outln!();
            outln!("{}", printer.accent_bold(&entry.category));
        }
        outln!(
            "  {} {}  {:<10}  {}",
            printer.accent_bold(entry.name()),
            printer.dim(entry.version()),
            entry.kind(),
            entry.description()
        );
    }
    if catalog.is_empty() {
        outln!(
            "{}",
            printer
                .dim("No powerups found. Add one with `powerup new name --category <category>`.")
        );
    }
}
