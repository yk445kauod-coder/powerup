use std::path::Path;

use anyhow::{Result, bail};
use powerup_core::{PowerupGraph, build_graph};

use crate::style::Printer;
use crate::util;

pub fn run(
    path: Option<&Path>,
    dot: bool,
    check: bool,
    printer: Printer,
    json: bool,
) -> Result<u8> {
    if dot && json {
        bail!("--dot cannot be combined with --json; choose one output format");
    }
    let root = path.unwrap_or_else(|| Path::new("powerups"));
    let graph = build_graph(root)?;

    if json {
        util::print_json(&serde_json::to_value(&graph)?)?;
    } else if dot {
        print!("{}", graph.to_dot());
    } else {
        print_graph(&graph, printer);
    }

    Ok(if check && graph.has_errors() { 1 } else { 0 })
}

fn print_graph(graph: &PowerupGraph, printer: Printer) {
    println!(
        "{} {}  {}",
        printer.sparkle(),
        printer.bold("dependency graph"),
        printer.dim(&graph.root)
    );
    println!(
        "  {} nodes · {} edges · {} cycles · {} missing · {} problems",
        graph.nodes.len(),
        graph.edges.len(),
        graph.cycles.len(),
        graph.missing.len(),
        graph.problems.len()
    );

    if !graph.nodes.is_empty() {
        println!();
        println!("  {}", printer.bold("Nodes"));
        for node in &graph.nodes {
            println!(
                "    {}  {}  {}",
                printer.accent(&node.name),
                printer.dim(node.kind),
                printer.dim(&node.category)
            );
        }
    }

    println!();
    println!("  {}", printer.bold("Edges"));
    if graph.edges.is_empty() {
        println!("    {}", printer.dim("(no flow child references)"));
    } else {
        for edge in &graph.edges {
            let target = edge.to.as_deref().unwrap_or(&edge.target);
            let mark = if edge.resolved {
                printer.green("→")
            } else {
                printer.red("⇢")
            };
            println!(
                "    {} {} {} {} {}",
                printer.accent(&edge.from),
                printer.dim(&edge.step),
                mark,
                target,
                if edge.resolved {
                    String::new()
                } else {
                    printer.red("(missing)").to_string()
                }
            );
        }
    }

    if !graph.cycles.is_empty() {
        println!();
        println!("  {}", printer.bold("Cycles"));
        for cycle in &graph.cycles {
            let mut path = cycle.clone();
            if let Some(first) = cycle.first() {
                path.push(first.clone());
            }
            println!("    {}", printer.red(path.join(" → ")));
        }
    }

    if !graph.missing.is_empty() {
        println!();
        println!("  {}", printer.bold("Missing"));
        for missing in &graph.missing {
            println!(
                "    {} {} → {}",
                printer.accent(&missing.from),
                printer.dim(&missing.step),
                printer.red(&missing.target)
            );
        }
    }

    if !graph.problems.is_empty() {
        println!();
        println!("  {}", printer.bold("Problems"));
        for problem in &graph.problems {
            println!("    {}: {}", printer.red(&problem.path), problem.message);
        }
    }
}
