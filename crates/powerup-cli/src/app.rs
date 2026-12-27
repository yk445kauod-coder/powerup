use std::path::Path;

use anyhow::Result;
use powerup_core::{Paths, Store};

use crate::cli::{Cli, Command, ExportCommand, ImportCommand, KeyCommand, ToolCommand};
use crate::commands;
use crate::style::Printer;
use crate::util;

pub async fn run(cli: Cli) -> Result<u8> {
    let printer = Printer::new(cli.no_color);
    let json = cli.json;

    if json
        && !matches!(
            &cli.command,
            Command::New { .. }
                | Command::List { .. }
                | Command::Catalog { .. }
                | Command::Show { .. }
                | Command::Tool { .. }
                | Command::Blueprint { .. }
                | Command::Capability { .. }
                | Command::Validate { .. }
                | Command::Build { .. }
                | Command::Test { .. }
                | Command::Run { .. }
                | Command::Graph { .. }
                | Command::Plan { .. }
                | Command::Pack { .. }
                | Command::Install { .. }
                | Command::Verify { .. }
                | Command::Search { .. }
                | Command::Key { .. }
                | Command::Sign { .. }
                | Command::Integrate { .. }
                | Command::Doctor
        )
    {
        anyhow::bail!(
            "--json is supported by new, list, catalog, show, tool, blueprint, capability, run, graph, plan, validate, build, test, pack, install, verify, search, key, sign, integrate and doctor"
        );
    }

    match cli.command {
        Command::New {
            name,
            skill,
            flow,
            wasm,
            category,
        } => commands::new::run(&name, skill, flow, wasm, category.as_deref(), printer, json),
        Command::List {
            category,
            tag,
            kind,
        } => {
            let store = open_store()?;
            commands::list::run(
                &store,
                category.as_deref(),
                tag.as_deref(),
                kind,
                printer,
                json,
            )
        }
        Command::Catalog {
            path,
            output,
            markdown,
        } => commands::catalog::run(path.as_deref(), output.as_deref(), markdown, printer, json),
        Command::Show { name } => {
            let store = open_store()?;
            commands::show::run(&store, &name, printer, json)
        }
        Command::Tool { command } => {
            let store = open_store()?;
            match command {
                ToolCommand::List { skill } => commands::tool::list(&store, &skill, printer, json),
                ToolCommand::Show { skill, tool } => {
                    commands::tool::show(&store, &skill, &tool, printer, json)
                }
                ToolCommand::Run {
                    skill,
                    tool,
                    input,
                    sandbox,
                } => {
                    let inputs = util::parse_inputs(&input)?;
                    commands::tool::run(&store, &skill, &tool, inputs, sandbox, printer, json).await
                }
                ToolCommand::New {
                    skill,
                    name,
                    description,
                    command,
                    input,
                    force,
                } => commands::tool::new(
                    &store,
                    &skill,
                    &name,
                    description.as_deref(),
                    command.as_deref(),
                    &input,
                    force,
                    printer,
                    json,
                ),
            }
        }
        Command::Blueprint { command } => commands::blueprint::run(command, printer, json),

        Command::Capability { command } => commands::capability::run(command, printer, json).await,

        Command::Validate { path } => {
            let path = path.unwrap_or_else(|| Path::new(".").to_path_buf());
            commands::validate::run(&path, printer, json)
        }
        Command::Build { path } => {
            let store = open_store()?;
            commands::build::run(&store, &path, printer, json)
        }
        Command::Test { target, all } => {
            let store = open_store()?;
            commands::test::run(&store, target.as_deref(), all, printer, json).await
        }
        Command::Run {
            name,
            input,
            sandbox,
        } => {
            let inputs = util::parse_inputs(&input)?;
            let store = open_store()?;
            commands::run::run(&store, &name, inputs, sandbox, printer, json).await
        }
        Command::Graph { path, dot, check } => {
            commands::graph::run(path.as_deref(), dot, check, printer, json)
        }
        Command::Plan { name, input } => {
            let inputs = util::parse_inputs(&input)?;
            let store = open_store()?;
            commands::plan::run(&store, &name, inputs, printer, json)
        }
        Command::Pack {
            name,
            output,
            force,
        } => {
            let store = open_store()?;
            commands::pack::run(&store, &name, output.as_deref(), force, printer, json)
        }
        Command::Verify {
            path,
            sha256,
            signature,
            public_key,
            require_signature,
        } => commands::verify::run(
            &path,
            sha256.as_deref(),
            signature.as_deref(),
            public_key.as_deref(),
            require_signature,
            printer,
            json,
        ),
        Command::Key { command } => {
            let store = open_store()?;
            match command {
                KeyCommand::Generate { output, force } => {
                    commands::key::generate(&store, output.as_deref(), force, printer, json)
                }
                KeyCommand::Show { key } => {
                    commands::key::show(&store, key.as_deref(), printer, json)
                }
            }
        }
        Command::Sign {
            path,
            key,
            output,
            force,
        } => {
            let store = open_store()?;
            commands::sign::run(
                &store,
                &path,
                key.as_deref(),
                output.as_deref(),
                force,
                printer,
                json,
            )
        }
        Command::Search {
            query,
            registry,
            limit,
            category,
            tag,
            kind,
        } => {
            let store = open_store()?;
            commands::search::run(
                &store,
                commands::search::SearchOptions {
                    query: query.as_deref().unwrap_or(""),
                    registry: registry.as_deref(),
                    limit,
                    category: category.as_deref(),
                    tag: tag.as_deref(),
                    kind,
                },
                printer,
                json,
            )
            .await
        }
        Command::Install {
            target,
            sha256,
            registry,
            version,
            force,
        } => {
            let store = open_store()?;
            commands::install::run(
                &store,
                &target,
                commands::install::InstallOptions {
                    sha256: sha256.as_deref(),
                    registry: registry.as_deref(),
                    version: version.as_deref(),
                    force,
                },
                printer,
                json,
            )
            .await
        }
        Command::Integrate { path, force } => {
            commands::integrate::run(path.as_deref(), force, printer, json)
        }
        Command::Import { command } => match command {
            ImportCommand::Skill {
                path,
                output,
                force,
            } => commands::import::run(&path, output, force, printer),
        },
        Command::Export { command } => {
            let store = open_store()?;
            match command {
                ExportCommand::Skill {
                    name,
                    output,
                    force,
                } => commands::export::run(&store, &name, output, force, printer),
            }
        }
        Command::Doctor => commands::doctor::run(printer, json),
        Command::Mcp => {
            powerup_mcp::serve_stdio().await?;
            Ok(0)
        }
    }
}

fn open_store() -> Result<Store> {
    Ok(Store::new(Paths::discover()?))
}
