use anyhow::{Result, bail};
use powerup_core::{
    InputKind, InputSpec, InputValues, NewTool, Store, create_tool, discover_tools, resolve_tool,
    validate_input_name,
};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn list(store: &Store, skill_name: &str, printer: Printer, json_output: bool) -> Result<u8> {
    let skill = store.resolve(skill_name)?;
    if !skill.manifest().is_skill() {
        bail!(
            "`{}` is a {} powerup, not a skill; internal tools need `kind: skill`",
            skill.name(),
            skill.manifest().kind
        );
    }
    let discovery = discover_tools(&skill);

    if json_output {
        util::print_json(&json!({
            "skill": skill.name(),
            "count": discovery.tools.len(),
            "tools": discovery.tools.iter().map(tool_json).collect::<Vec<_>>(),
            "problems": discovery.problems.iter().map(problem_json).collect::<Vec<_>>(),
        }))?;
        return Ok(0);
    }

    if discovery.tools.is_empty() {
        outln!(
            "{} {} has no internal tools; create one with {}",
            printer.sparkle(),
            printer.accent_bold(skill.name()),
            printer.accent(format!("powerup tool new {} lookup", skill.name()))
        );
    } else {
        outln!(
            "{} {}",
            printer.sparkle(),
            printer.accent_bold(format!("{} tools", skill.name()))
        );
        outln!();
        for tool in &discovery.tools {
            outln!(
                "  {}  {}{}",
                printer.accent(tool.name()),
                printer.dim(tool.powerup.manifest().kind.as_str()),
                if tool.powerup.description().is_empty() {
                    String::new()
                } else {
                    format!("  {}", tool.powerup.description())
                }
            );
        }
    }
    for problem in &discovery.problems {
        errln!(
            "{} could not load tool {}: {}",
            printer.yellow("warning:"),
            problem.path.display(),
            problem.error
        );
    }
    Ok(0)
}

pub fn show(
    store: &Store,
    skill_name: &str,
    tool_name: &str,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let skill = store.resolve(skill_name)?;
    let tool = resolve_tool(&skill, tool_name)?;
    let powerup = &tool.powerup;

    if json_output {
        util::print_json(&json!({
            "skill": skill.name(),
            "tool": tool.name(),
            "call": tool.call_name(),
            "version": powerup.version(),
            "description": powerup.description(),
            "kind": powerup.manifest().kind.as_str(),
            "inputs": inputs_json(powerup),
            "command": powerup.manifest().run_command(),
            "manifestPath": powerup.manifest_path().display().to_string(),
            "docPath": powerup.doc_path().display().to_string(),
            "path": powerup.root().display().to_string(),
            "doc": powerup.doc(),
        }))?;
        return Ok(0);
    }

    outln!(
        "{} {}",
        printer.sparkle(),
        printer.accent_bold(tool.call_name())
    );
    outln!();
    outln!("  Kind         {}", powerup.manifest().kind);
    outln!("  Version      {}", powerup.version());
    outln!("  Description  {}", powerup.description());
    outln!(
        "  Command      {}",
        powerup.manifest().run_command().unwrap_or("-")
    );
    outln!("  Path         {}", powerup.root().display());
    if powerup.inputs().is_empty() {
        outln!("  Inputs       none");
    } else {
        outln!("  Inputs");
        for input in powerup.inputs() {
            outln!(
                "    {}  {}{}",
                input.name,
                input.kind,
                if input.required { "  required" } else { "" }
            );
        }
    }
    outln!();
    out!("{}", powerup.doc());
    if !powerup.doc().ends_with('\n') {
        outln!();
    }
    Ok(0)
}

pub async fn run(
    store: &Store,
    skill_name: &str,
    tool_name: &str,
    inputs: InputValues,
    sandbox: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let skill = store.resolve(skill_name)?;
    let tool = resolve_tool(&skill, tool_name)?;
    crate::commands::run::run(
        store,
        &tool.powerup.root().display().to_string(),
        inputs,
        sandbox,
        printer,
        json_output,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub fn new(
    store: &Store,
    skill_name: &str,
    name: &str,
    description: Option<&str>,
    command: Option<&str>,
    raw_inputs: &[String],
    force: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let skill = store.resolve(skill_name)?;
    let inputs = parse_tool_inputs(raw_inputs)?;
    let command = command.map_or_else(
        || {
            if let Some(first) = inputs.first() {
                format!("echo {{{{{}}}}}", first.name)
            } else {
                format!("echo Hello from {name}!")
            }
        },
        ToOwned::to_owned,
    );
    let spec = NewTool {
        name: name.to_owned(),
        description: description.unwrap_or("").to_owned(),
        command,
        inputs,
    };
    let tool = create_tool(&skill, &spec, force)?;

    if json_output {
        util::print_json(&json!({
            "skill": skill.name(),
            "tool": tool.name(),
            "call": tool.call_name(),
            "path": tool.powerup.root().display().to_string(),
            "manifestPath": tool.powerup.manifest_path().display().to_string(),
            "docPath": tool.powerup.doc_path().display().to_string(),
        }))?;
        return Ok(0);
    }

    outln!(
        "{} created internal tool {} in {}",
        printer.sparkle(),
        printer.accent_bold(tool.call_name()),
        printer.dim(tool.powerup.root().display())
    );
    outln!(
        "  {} {}",
        printer.bold("next:"),
        printer.accent(format!("powerup tool run {} {}", skill.name(), tool.name()))
    );
    Ok(0)
}

fn parse_tool_inputs(raw: &[String]) -> Result<Vec<InputSpec>> {
    let mut inputs = Vec::new();
    for entry in raw {
        let mut parts = entry.split(':');
        let name = parts.next().unwrap_or_default().trim();
        let kind = parts.next().map(str::trim).unwrap_or("string");
        let required = match parts.next().map(|value| value.trim().to_ascii_lowercase()) {
            None => false,
            Some(value) if value == "required" || value == "true" => true,
            Some(value) if value == "optional" || value == "false" => false,
            Some(value) => bail!("unknown required marker `{value}`; use required or optional"),
        };
        if parts.next().is_some() {
            bail!(
                "--input expects NAME:TYPE[:required], got `{entry}`; for example query:string:required"
            );
        }
        if let Err(reason) = validate_input_name(name) {
            bail!("invalid tool input name `{name}`: {reason}");
        }
        let kind = match kind {
            "string" => InputKind::String,
            "integer" => InputKind::Integer,
            "number" => InputKind::Number,
            "boolean" => InputKind::Boolean,
            "path" => InputKind::Path,
            other => {
                bail!("unknown input type `{other}`; use string, integer, number, boolean or path")
            }
        };
        inputs.push(InputSpec {
            name: name.to_owned(),
            kind,
            required,
            default: None,
            description: String::new(),
            choices: Vec::new(),
        });
    }
    Ok(inputs)
}

fn tool_json(tool: &powerup_core::SkillTool) -> serde_json::Value {
    json!({
        "name": tool.name(),
        "call": tool.call_name(),
        "description": tool.powerup.description(),
        "kind": tool.powerup.manifest().kind.as_str(),
        "inputs": inputs_json(&tool.powerup),
        "path": tool.powerup.root().display().to_string(),
    })
}

fn inputs_json(powerup: &powerup_core::LoadedPowerup) -> Vec<serde_json::Value> {
    powerup
        .inputs()
        .iter()
        .map(|input| {
            json!({
                "name": input.name,
                "type": input.kind.as_str(),
                "required": input.required,
                "description": input.description,
            })
        })
        .collect()
}

fn problem_json(problem: &powerup_core::ToolProblem) -> serde_json::Value {
    json!({
        "path": problem.path.display().to_string(),
        "error": problem.error.to_string(),
    })
}
