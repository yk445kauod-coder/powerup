use std::path::PathBuf;

use clap::{ArgAction, Parser, Subcommand};

const ABOUT: &str = "Create, validate, share and run reusable tricks";
const LONG_ABOUT: &str = "Tricks are small, self-contained units that people and AI agents can inspect, validate and run. A trick is a TRICK.md explanation plus a trick.yaml manifest with one command.";
const AFTER_HELP: &str = "Examples:
  trick new hello-trick
  trick validate hello-trick
  trick run hello-trick --input who=Rust
  trick install ./hello-trick
  trick mcp";

#[derive(Debug, Parser)]
#[command(
    name = "trick",
    version,
    about = ABOUT,
    long_about = LONG_ABOUT,
    after_help = AFTER_HELP,
    subcommand_required = true,
    arg_required_else_help = true
)]
pub struct Cli {
    /// Show more logs (repeat for debug and trace)
    #[arg(short = 'v', long, global = true, action = ArgAction::Count)]
    pub verbose: u8,

    /// Disable colored output
    #[arg(long, global = true)]
    pub no_color: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a new trick in ./<name>
    New {
        /// Trick name (lowercase letters, digits and hyphens)
        name: String,
    },

    /// List tricks from ./tricks and ~/.trick/tricks
    List,

    /// Show a trick's manifest, inputs and TRICK.md
    Show {
        /// Trick name or path
        name: String,
    },

    /// Validate trick.yaml and TRICK.md
    Validate {
        /// Trick directory or trick.yaml path (defaults to .)
        path: Option<PathBuf>,
    },

    /// Run a trick, streaming its output and returning its exit code
    Run {
        /// Trick name or path
        name: String,

        /// Input as KEY=VALUE (repeatable)
        #[arg(short = 'i', long = "input", value_name = "KEY=VALUE", action = ArgAction::Append)]
        input: Vec<String>,
    },

    /// Install a trick into ~/.trick/tricks
    Install {
        /// Trick directory or trick.yaml path
        path: PathBuf,

        /// Replace an existing installed trick
        #[arg(long)]
        force: bool,
    },

    /// Check the environment, folders and settings
    Doctor,

    /// Run the Model Context Protocol server over stdio
    Mcp,
}
