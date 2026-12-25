use std::path::PathBuf;

use clap::{ArgAction, Parser, Subcommand};

const ABOUT: &str = "Create, validate, share and run reusable powerups";
const LONG_ABOUT: &str = "Powerup is a small, self-contained unit that people and AI agents can inspect, validate and run. Executable powerups run a command; skill powerups carry Agent Skills compatible instructions, scripts and references.";
const AFTER_HELP: &str = "Examples:
  powerup new hello-powerup
  powerup validate hello-powerup
  powerup run hello-powerup --input who=Rust
  powerup install ./hello-powerup
  powerup pack hello-powerup
  powerup verify ./hello-powerup-0.1.0.powerup.tar.gz
  powerup install ./hello-powerup-0.1.0.powerup.tar.gz
  powerup integrate .
  powerup import skill ./SKILL.md
  powerup export skill hello-powerup
  powerup mcp";

#[derive(Debug, Parser)]
#[command(
    name = "powerup",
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

    /// Emit machine-readable JSON for automation-friendly commands
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a new powerup in ./<name>
    New {
        /// Powerup name (lowercase letters, digits and hyphens)
        name: String,

        /// Create an instruction-only skill powerup instead of an executable
        #[arg(long)]
        skill: bool,
    },

    /// List powerups from ./powerups and ~/.powerup/powerups
    List,

    /// Show a powerup's manifest, inputs and POWERUP.md
    Show {
        /// Powerup name or path
        name: String,
    },

    /// Validate powerup.yaml and POWERUP.md
    Validate {
        /// Powerup directory or powerup.yaml path (defaults to .)
        path: Option<PathBuf>,
    },

    /// Run a powerup, streaming its output and returning its exit code
    Run {
        /// Powerup name or path
        name: String,

        /// Input as KEY=VALUE (repeatable)
        #[arg(short = 'i', long = "input", value_name = "KEY=VALUE", action = ArgAction::Append)]
        input: Vec<String>,
    },

    /// Pack a powerup into a portable .powerup.tar.gz archive
    Pack {
        /// Powerup name or path
        name: String,

        /// Archive to create (defaults to ./<name>-<version>.powerup.tar.gz)
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,

        /// Replace an existing archive
        #[arg(long)]
        force: bool,
    },

    /// Verify a pack against its .sha256 sidecar or a supplied checksum
    Verify {
        /// Archive to verify
        path: PathBuf,

        /// Expected SHA-256 hex digest (defaults to the .sha256 sidecar)
        #[arg(long)]
        sha256: Option<String>,
    },

    /// Install a powerup directory or .powerup.tar.gz pack into ~/.powerup/powerups
    Install {
        /// Powerup directory or powerup.yaml path
        path: PathBuf,

        /// Replace an existing installed powerup
        #[arg(long)]
        force: bool,
    },

    /// Import an existing Agent Skills SKILL.md as a powerup
    Import {
        #[command(subcommand)]
        command: ImportCommand,
    },

    /// Export a powerup as an Agent Skills SKILL.md directory
    Export {
        #[command(subcommand)]
        command: ExportCommand,
    },

    /// Integrate Powerup into a project with a ./powerups catalog and .mcp.json
    Integrate {
        /// Project directory (defaults to .)
        path: Option<PathBuf>,

        /// Replace an existing powerup entry in .mcp.json
        #[arg(long)]
        force: bool,
    },

    /// Check the environment, folders and settings
    Doctor,

    /// Run the Model Context Protocol server over stdio
    Mcp,
}

#[derive(Debug, Subcommand)]
pub enum ImportCommand {
    /// Import SKILL.md from a file or a directory
    Skill {
        /// SKILL.md file or a directory containing SKILL.md
        path: PathBuf,

        /// Directory to create (defaults to ./<skill-name>)
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,

        /// Replace the output directory if it exists
        #[arg(long)]
        force: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum ExportCommand {
    /// Export a powerup as a SKILL.md directory
    Skill {
        /// Powerup name or path
        name: String,

        /// Directory to create (defaults to ./<name>-skill)
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,

        /// Replace the output directory if it exists
        #[arg(long)]
        force: bool,
    },
}
