use std::path::Path;

use anyhow::Result;
use trick_core::{Paths, Store};

use crate::cli::{Cli, Command};
use crate::commands;
use crate::style::Printer;
use crate::util;

pub async fn run(cli: Cli) -> Result<u8> {
    let printer = Printer::new(cli.no_color);

    match cli.command {
        Command::New { name } => commands::new::run(&name, printer),
        Command::List => {
            let store = open_store()?;
            commands::list::run(&store, printer)
        }
        Command::Show { name } => {
            let store = open_store()?;
            commands::show::run(&store, &name, printer)
        }
        Command::Validate { path } => {
            let path = path.unwrap_or_else(|| Path::new(".").to_path_buf());
            commands::validate::run(&path, printer)
        }
        Command::Run { name, input } => {
            let inputs = util::parse_inputs(&input)?;
            let store = open_store()?;
            commands::run::run(&store, &name, inputs, printer).await
        }
        Command::Install { path, force } => {
            let store = open_store()?;
            commands::install::run(&store, &path, force, printer)
        }
        Command::Doctor => commands::doctor::run(printer),
        Command::Mcp => {
            trick_mcp::serve_stdio().await?;
            Ok(0)
        }
    }
}

fn open_store() -> Result<Store> {
    Ok(Store::new(Paths::discover()?))
}
