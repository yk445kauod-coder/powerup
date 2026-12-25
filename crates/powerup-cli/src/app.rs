use std::path::Path;

use anyhow::Result;
use powerup_core::{Paths, Store};

use crate::cli::{Cli, Command, ExportCommand, ImportCommand};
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
                | Command::List
                | Command::Show { .. }
                | Command::Validate { .. }
                | Command::Run { .. }
                | Command::Pack { .. }
                | Command::Install { .. }
                | Command::Verify { .. }
                | Command::Integrate { .. }
                | Command::Doctor
        )
    {
        anyhow::bail!(
            "--json is supported by new, list, show, run, validate, pack, install, verify, integrate and doctor"
        );
    }

    match cli.command {
        Command::New { name, skill } => commands::new::run(&name, skill, printer, json),
        Command::List => {
            let store = open_store()?;
            commands::list::run(&store, printer, json)
        }
        Command::Show { name } => {
            let store = open_store()?;
            commands::show::run(&store, &name, printer, json)
        }
        Command::Validate { path } => {
            let path = path.unwrap_or_else(|| Path::new(".").to_path_buf());
            commands::validate::run(&path, printer, json)
        }
        Command::Run { name, input } => {
            let inputs = util::parse_inputs(&input)?;
            let store = open_store()?;
            commands::run::run(&store, &name, inputs, printer, json).await
        }
        Command::Pack {
            name,
            output,
            force,
        } => {
            let store = open_store()?;
            commands::pack::run(&store, &name, output.as_deref(), force, printer, json)
        }
        Command::Verify { path, sha256 } => {
            commands::verify::run(&path, sha256.as_deref(), printer, json)
        }
        Command::Install { path, force } => {
            let store = open_store()?;
            commands::install::run(&store, &path, force, printer, json)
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
