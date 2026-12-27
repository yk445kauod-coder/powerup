use anyhow::Result;
use powerup_core::model::value_to_string;
use powerup_core::{InputSpec, LoadedPowerup, Store, discover_tools};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(store: &Store, name: &str, printer: Printer, json_output: bool) -> Result<u8> {
    let powerup = store.resolve(name)?;

    let tool_discovery = powerup
        .manifest()
        .is_skill()
        .then(|| discover_tools(&powerup));

    if json_output {
        util::print_json(&json!({
            "name": powerup.name(),
            "version": powerup.version(),
            "description": powerup.description(),
            "category": powerup.category(),
            "kind": powerup.manifest().kind.as_str(),
            "source": source_label(store, &powerup),
            "root": powerup.root().display().to_string(),
            "manifestPath": powerup.manifest_path().display().to_string(),
            "docPath": powerup.doc_path().display().to_string(),
            "manifest": powerup.manifest(),
            "documentation": powerup.doc(),
            "tools": tool_discovery.as_ref().map(|discovery| {
                discovery.tools.iter().map(|tool| json!({
                    "name": tool.name(),
                    "call": tool.call_name(),
                    "description": tool.powerup.description(),
                    "kind": tool.powerup.manifest().kind.as_str(),
                    "path": tool.powerup.root().display().to_string(),
                })).collect::<Vec<_>>()
            }).unwrap_or_default(),
            "toolProblems": tool_discovery.as_ref().map(|discovery| {
                discovery.problems.iter().map(|problem| json!({
                    "path": problem.path.display().to_string(),
                    "error": problem.error.to_string(),
                })).collect::<Vec<_>>()
            }).unwrap_or_default(),
        }))?;
        return Ok(0);
    }

    outln!(
        "{} {}",
        printer.sparkle(),
        printer.accent_bold(powerup.name())
    );
    outln!();

    field(printer, "Version", powerup.version());
    field(printer, "Kind", powerup.manifest().kind);
    field(printer, "Category", powerup.category());
    field(printer, "Description", powerup.description());
    field(printer, "Source", source_label(store, &powerup));
    field(printer, "Manifest", powerup.manifest_path().display());
    field(
        printer,
        "Author",
        if powerup.manifest().author.is_empty() {
            "-".to_owned()
        } else {
            powerup.manifest().author.clone()
        },
    );
    field(
        printer,
        "Tags",
        if powerup.tags().is_empty() {
            "-".to_owned()
        } else {
            powerup.tags().join(", ")
        },
    );

    print_inputs(powerup.inputs(), printer);
    if let Some(discovery) = &tool_discovery {
        field(printer, "Tools", discovery.tools.len());
        for tool in &discovery.tools {
            outln!(
                "    {}  {}{}",
                printer.accent(tool.call_name()),
                printer.dim(tool.powerup.manifest().kind.as_str()),
                if tool.powerup.description().is_empty() {
                    String::new()
                } else {
                    format!("  {}", tool.powerup.description())
                }
            );
        }
        for problem in &discovery.problems {
            errln!(
                "{} could not load tool {}: {}",
                printer.yellow("warning:"),
                problem.path.display(),
                problem.error
            );
        }
    }
    field(
        printer,
        "Command",
        if powerup.manifest().is_flow() {
            "(flow: see steps)".to_owned()
        } else if let Some(wasm) = &powerup.manifest().wasm {
            format!(
                "wasm: {}{}",
                wasm.artifact,
                if wasm.source.is_empty() {
                    String::new()
                } else {
                    format!(" (source: {})", wasm.source)
                }
            )
        } else {
            powerup
                .manifest()
                .run_command()
                .unwrap_or("(none: instruction-only skill)")
                .to_owned()
        },
    );
    if let Some(flow) = &powerup.manifest().flow {
        field(printer, "Steps", flow.steps.len());
        for step in &flow.steps {
            let target = step
                .powerup
                .as_deref()
                .map(|name| format!("powerup {name}"))
                .or_else(|| {
                    step.command
                        .as_deref()
                        .map(|command| format!("command {command}"))
                })
                .unwrap_or_else(|| "(missing)".to_owned());
            let retry = step.retry.as_ref().map_or_else(String::new, |retry| {
                format!(
                    "  {}",
                    printer.dim(format!(
                        "retry {}x, {}ms, x{}",
                        retry.attempts, retry.delay_ms, retry.backoff
                    ))
                )
            });
            let needs = step
                .needs
                .as_ref()
                .filter(|needs| !needs.is_empty())
                .map(|needs| format!("  {}", printer.dim(format!("needs {}", needs.join(", ")))))
                .unwrap_or_default();
            outln!(
                "    {}  {}{}{}{}",
                printer.accent(&step.id),
                target,
                if step.description.is_empty() {
                    String::new()
                } else {
                    format!("  {}", printer.dim(&step.description))
                },
                needs,
                retry
            );
        }
        if !flow.output.is_empty() {
            field(printer, "Output", &flow.output);
        }
    }
    if powerup.manifest().sandbox {
        let backend = powerup_core::sandbox_backend();
        field(
            printer,
            "Sandbox",
            if backend == "unsupported" {
                "requested (unsupported on this platform)".to_owned()
            } else {
                format!("enabled ({backend})")
            },
        );
        if let Some(permissions) = &powerup.manifest().permissions {
            let network = if permissions.network {
                "network"
            } else {
                "no network"
            };
            let read = permissions
                .files
                .read
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let write = permissions
                .files
                .write
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let commands = if permissions.commands.is_empty() {
                "declared command".to_owned()
            } else {
                permissions.commands.join(", ")
            };
            field(
                printer,
                "Permissions",
                format!(
                    "{network}; read: {}; write: {}; commands: {commands}",
                    if read.is_empty() { "none" } else { &read },
                    if write.is_empty() { "none" } else { &write }
                ),
            );
        }
    } else if powerup.manifest().permissions.is_some() {
        field(printer, "Sandbox", "disabled (permissions ignored)");
    }
    if let Some(wasm) = &powerup.manifest().wasm
        && let Some(seconds) = wasm.timeout_seconds
    {
        field(printer, "Timeout", format!("{seconds}s"));
    }
    if let Some(run) = &powerup.manifest().run {
        if let Some(seconds) = run.timeout_seconds {
            field(printer, "Timeout", format!("{seconds}s"));
        }
        if !run.env.is_empty() {
            let env = run
                .env
                .iter()
                .map(|(key, value)| format!("{key}={value}"))
                .collect::<Vec<_>>()
                .join(", ");
            field(printer, "Env", env);
        }
    }
    outln!();

    outln!(
        "{}  {}",
        printer.accent_bold("POWERUP.md"),
        printer.dim(powerup.doc_path().display())
    );
    if powerup.doc().trim().is_empty() {
        outln!("{}", printer.dim("(the documentation file is empty)"));
    } else {
        out!("{}", powerup.doc());
        if !powerup.doc().ends_with('\n') {
            outln!();
        }
    }

    Ok(0)
}

fn field(printer: Printer, label: &str, value: impl std::fmt::Display) {
    let padding = 12usize.saturating_sub(label.chars().count());
    outln!("  {}{} {}", printer.bold(label), " ".repeat(padding), value);
}

fn print_inputs(inputs: &[InputSpec], printer: Printer) {
    if inputs.is_empty() {
        field(printer, "Inputs", "none");
        return;
    }

    outln!("  {}", printer.bold("Inputs"));
    let width = inputs
        .iter()
        .map(|input| input.name.chars().count())
        .max()
        .unwrap_or(4);

    for input in inputs {
        let required = if input.required {
            "required"
        } else {
            "optional"
        };
        let mut line = format!(
            "    {:<width$}  {:<7}  {:<8}",
            input.name,
            input.kind.as_str(),
            required
        );

        if let Ok(Some(default)) = input.default_string() {
            line.push_str(&format!("  default: {default}"));
        }
        if !input.choices.is_empty() {
            let choices = input
                .choices
                .iter()
                .map(|value| value_to_string(input.kind, value).unwrap_or_else(|_| "?".to_owned()))
                .collect::<Vec<_>>()
                .join(", ");
            line.push_str(&format!("  choices: {choices}"));
        }
        if !input.description.is_empty() {
            line.push_str(&format!("  {}", input.description));
        }

        outln!("{line}");
    }
}

fn source_label(store: &Store, powerup: &LoadedPowerup) -> String {
    let local = store.paths().local_powerups_dir().join(powerup.name());
    let user = store.paths().user_powerups_dir().join(powerup.name());
    let scope = if powerup.root() == local {
        "local"
    } else if powerup.root() == user {
        "installed"
    } else {
        "path"
    };
    format!("{scope} ({})", powerup.root().display())
}
