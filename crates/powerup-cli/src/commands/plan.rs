use anyhow::Result;
use powerup_core::{ExecutionPlan, InputValues, PlanStep, Store, plan_powerup};

use crate::style::Printer;
use crate::util;

pub fn run(
    store: &Store,
    name: &str,
    inputs: InputValues,
    printer: Printer,
    json: bool,
) -> Result<u8> {
    let powerup = store.resolve(name)?;
    let plan = plan_powerup(&powerup, inputs, Some(store))?;
    if json {
        util::print_json(&serde_json::to_value(&plan)?)?;
    } else {
        print_plan(&plan, printer);
    }
    Ok(0)
}

fn print_plan(plan: &ExecutionPlan, printer: Printer) {
    println!(
        "{} {} {}  {}",
        printer.sparkle(),
        printer.bold(&plan.name),
        plan.version,
        printer.dim(plan.kind)
    );
    if !plan.description.is_empty() {
        println!("  {}", plan.description);
    }
    if !plan.inputs.is_empty() {
        println!();
        println!("  {}", printer.bold("Inputs"));
        for (name, value) in &plan.inputs {
            println!("    {name} = {value}");
        }
    }

    println!();
    if plan.kind == "executable" {
        println!("  {}", printer.bold("Command"));
        if let Some(step) = plan.steps.first() {
            print_step(step, 2, printer, false);
        }
    } else {
        println!("  {}", printer.bold("Steps"));
        for (index, step) in plan.steps.iter().enumerate() {
            println!(
                "    {}. {}  {}",
                index + 1,
                printer.bold(&step.id),
                printer.dim(step.kind)
            );
            if !step.description.is_empty() {
                println!("      {}", printer.dim(&step.description));
            }
            print_step(step, 3, printer, true);
        }
    }

    if let Some(output) = &plan.output {
        println!();
        println!("  {}", printer.bold("Output"));
        println!("    {output}");
        if plan.dynamic {
            println!(
                "    {}",
                printer.dim("dynamic; rendered after the last step")
            );
        }
    }
}

fn print_step(step: &PlanStep, indent: usize, printer: Printer, command_label: bool) {
    let pad = " ".repeat(indent * 2);
    if let Some(target) = &step.powerup {
        println!("{pad}powerup: {target}");
    }
    if !step.inputs.is_empty() {
        let values = step
            .inputs
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!("{pad}inputs: {values}");
    }
    if let Some(condition) = &step.when {
        println!(
            "{pad}when: {condition}  {}",
            printer.dim("(evaluated at runtime)")
        );
    }
    if let Some(needs) = &step.needs {
        let label = if needs.is_empty() {
            "[]".to_owned()
        } else {
            needs.join(", ")
        };
        println!("{pad}needs: {label}");
    }
    if let Some(command) = &step.command {
        let label = if command_label { "command: " } else { "" };
        println!("{pad}{label}{}", display_command(command));
    }
    if let Some(template) = &step.command_template {
        let label = if command_label { "command: " } else { "" };
        println!("{pad}{label}{template}  {}", printer.dim("(dynamic)"));
    }
    if let Some(wasm) = &step.wasm {
        println!("{pad}wasm: {wasm}");
    }
    if !step.env.is_empty() {
        let values = step
            .env
            .iter()
            .map(|(key, value)| format!("{key}={value}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!("{pad}env: {values}");
    }
    if step.cwd != "inherit" {
        println!("{pad}cwd: {}", step.cwd);
    }
    if let Some(timeout) = step.timeout_seconds {
        println!("{pad}timeout: {timeout}s");
    }
    if let Some(retry) = &step.retry {
        println!(
            "{pad}retry: {} attempts, {}ms, x{}",
            retry.attempts, retry.delay_ms, retry.backoff
        );
    }
    if step.continue_on_error {
        println!("{pad}continue_on_error: true");
    }
    if let Some(child) = &step.child {
        println!(
            "{pad}child: {} {}  {}",
            child.name,
            child.version,
            printer.dim(child.kind)
        );
        if let Some(child_step) = child.steps.first() {
            print_step(child_step, indent + 1, printer, true);
        }
    }
}

fn display_command(args: &[String]) -> String {
    args.iter()
        .map(|arg| {
            if arg.is_empty() || arg.chars().any(char::is_whitespace) {
                format!("\"{}\"", arg.replace('\\', "\\\\").replace('"', "\\\""))
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
