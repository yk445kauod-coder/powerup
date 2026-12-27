use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Result, bail};
use powerup_core::{
    Blueprint, BlueprintReport, BuildOptions, blueprint_ids, blueprints, build_blueprint,
    find_blueprint,
};
use serde_json::json;

use crate::cli::{BlueprintCommand, BlueprintLevelArg};
use crate::style::Printer;
use crate::util;

pub fn run(command: BlueprintCommand, printer: Printer, json_output: bool) -> Result<u8> {
    match command {
        BlueprintCommand::List {
            category,
            tag,
            level,
        } => list(
            category.as_deref(),
            tag.as_deref(),
            level,
            printer,
            json_output,
        ),
        BlueprintCommand::Show { id } => show(&id, printer, json_output),
        BlueprintCommand::Create {
            id,
            name,
            output,
            description,
            author,
            category,
            set,
            force,
        } => create(
            &id,
            &name,
            CreateOptions {
                output,
                description,
                author,
                category,
                vars: parse_set(&set)?,
                force,
            },
            printer,
            json_output,
        ),
    }
}

struct CreateOptions {
    output: Option<PathBuf>,
    description: Option<String>,
    author: Option<String>,
    category: Option<String>,
    vars: BTreeMap<String, String>,
    force: bool,
}

fn list(
    category: Option<&str>,
    tag: Option<&str>,
    level: Option<BlueprintLevelArg>,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let selected = blueprints()
        .iter()
        .filter(|blueprint| {
            category.is_none_or(|category| blueprint.category.eq_ignore_ascii_case(category.trim()))
        })
        .filter(|blueprint| tag.is_none_or(|tag| blueprint.has_tag(tag.trim())))
        .filter(|blueprint| level.is_none_or(|level| blueprint.level.as_str() == level.label()))
        .collect::<Vec<_>>();

    if json_output {
        util::print_json(&json!({
            "filters": {
                "category": category,
                "tag": tag,
                "level": level.map(BlueprintLevelArg::label),
            },
            "count": selected.len(),
            "blueprints": selected.iter().map(|blueprint| blueprint_json(blueprint)).collect::<Vec<_>>(),
        }))?;
        return Ok(0);
    }

    if selected.is_empty() {
        outln!(
            "No blueprints match{}. Try {}",
            filter_suffix(category, tag, level),
            printer.accent("powerup blueprint list")
        );
        return Ok(0);
    }

    outln!(
        "{} {}",
        printer.sparkle(),
        printer.accent_bold(format!("{} blueprint(s)", selected.len()))
    );
    outln!();
    for blueprint in selected {
        outln!(
            "  {}  {}  {}{}",
            printer.accent_bold(blueprint.id),
            printer.dim(blueprint.level),
            printer.dim(blueprint.shape),
            if blueprint.tagline.is_empty() {
                String::new()
            } else {
                format!("  {}", blueprint.tagline)
            }
        );
        outln!(
            "      {} {}  {} {}",
            printer.dim("files:"),
            blueprint.files.len(),
            printer.dim("inputs:"),
            blueprint.inputs.len()
        );
    }
    outln!();
    outln!(
        "  {} {}",
        printer.bold("create:"),
        printer.accent("powerup blueprint create <id> <name>")
    );
    Ok(0)
}

fn show(id: &str, printer: Printer, json_output: bool) -> Result<u8> {
    let blueprint = find(id)?;
    if json_output {
        util::print_json(&blueprint_json(blueprint))?;
        return Ok(0);
    }

    outln!(
        "{} {}  {}",
        printer.sparkle(),
        printer.accent_bold(blueprint.title),
        printer.dim(format!("#{}", blueprint.id))
    );
    outln!("  {}", blueprint.tagline);
    outln!();
    outln!("  Category     {}", blueprint.category);
    outln!("  Level        {}", blueprint.level);
    outln!("  Shape        {}", blueprint.shape);
    outln!("  Tags         {}", blueprint.tags.join(", "));
    outln!();
    outln!("{}", printer.bold("Description"));
    outln!("  {}", blueprint.description);
    outln!();
    if !blueprint.inputs.is_empty() {
        outln!("{}", printer.bold("Inputs"));
        for input in blueprint.inputs {
            outln!(
                "  {}  {}{}{}",
                printer.accent(input.name),
                input.description,
                if input.default.is_some() {
                    format!("  default: {}", input.default.unwrap_or_default())
                } else {
                    String::new()
                },
                if input.choices.is_empty() {
                    String::new()
                } else {
                    format!("  choices: {}", input.choices.join(", "))
                }
            );
        }
        outln!();
    }
    outln!("{}", printer.bold("Files"));
    for file in blueprint.files {
        outln!("  {}", file.path);
    }
    outln!();
    outln!("{}", printer.bold("Build"));
    outln!(
        "  {}",
        printer.accent(format!("powerup blueprint create {} <name>", blueprint.id))
    );
    for step in blueprint.next {
        outln!("  {}", printer.dim(step.replace("<<name>>", "<name>")));
    }
    Ok(0)
}

fn create(
    id: &str,
    name: &str,
    options: CreateOptions,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let blueprint = find(id)?;
    let build_options = BuildOptions {
        output: options.output.unwrap_or_else(|| PathBuf::from(".")),
        force: options.force,
        description: options.description,
        author: options.author,
        category: options.category,
        vars: options.vars,
    };
    let report = build_blueprint(blueprint, name, &build_options)?;

    if json_output {
        util::print_json(&report_json(&report))?;
        return Ok(0);
    }

    outln!(
        "{} created {} as {}",
        printer.sparkle(),
        printer.accent_bold(blueprint.id),
        printer.dim(report.path.display())
    );
    outln!("  shape      {}", report.shape);
    outln!("  files      {}", report.files.len());
    outln!("  powerups   {}", report.powerups.len());
    if report.warnings > 0 {
        outln!("  warnings   {}", printer.yellow(report.warnings));
    }
    outln!();
    for step in &report.next {
        outln!("  {} {}", printer.bold("next:"), printer.accent(step));
    }
    Ok(0)
}

fn find(id: &str) -> Result<&'static Blueprint> {
    find_blueprint(id).ok_or_else(|| {
        anyhow::anyhow!(
            "unknown blueprint `{id}`; available: {}",
            blueprint_ids().join(", ")
        )
    })
}

fn parse_set(entries: &[String]) -> Result<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    for entry in entries {
        let Some((key, value)) = entry.split_once('=') else {
            bail!("--set expects KEY=VALUE, got `{entry}`");
        };
        let key = key.trim();
        if key.is_empty() {
            bail!("--set expects a non-empty key, got `{entry}`");
        }
        if values.insert(key.to_owned(), value.to_owned()).is_some() {
            bail!("--set was given more than once for `{key}`");
        }
    }
    Ok(values)
}

fn blueprint_json(blueprint: &Blueprint) -> serde_json::Value {
    json!({
        "id": blueprint.id,
        "title": blueprint.title,
        "tagline": blueprint.tagline,
        "description": blueprint.description,
        "category": blueprint.category,
        "tags": blueprint.tags,
        "level": blueprint.level.as_str(),
        "shape": blueprint.shape.as_str(),
        "defaultDescription": blueprint.default_description,
        "inputs": blueprint.inputs.iter().map(|input| json!({
            "name": input.name,
            "label": input.label,
            "description": input.description,
            "default": input.default,
            "choices": input.choices,
        })).collect::<Vec<_>>(),
        "files": blueprint.files.iter().map(|file| file.path).collect::<Vec<_>>(),
        "next": blueprint.next,
    })
}

fn report_json(report: &BlueprintReport) -> serde_json::Value {
    json!({
        "blueprint": report.blueprint,
        "name": report.name,
        "title": report.title,
        "path": report.path.display().to_string(),
        "shape": report.shape.as_str(),
        "files": report.files,
        "powerups": report.powerups,
        "warnings": report.warnings,
        "next": report.next,
    })
}

fn filter_suffix(
    category: Option<&str>,
    tag: Option<&str>,
    level: Option<BlueprintLevelArg>,
) -> String {
    let mut parts = Vec::new();
    if let Some(category) = category {
        parts.push(format!("category `{category}`"));
    }
    if let Some(tag) = tag {
        parts.push(format!("tag `{tag}`"));
    }
    if let Some(level) = level {
        parts.push(format!("level `{}`", level.label()));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" for {}", parts.join(", "))
    }
}
