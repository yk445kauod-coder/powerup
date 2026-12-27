use std::path::PathBuf;

use clap::{ArgAction, Parser, Subcommand, ValueEnum};

const ABOUT: &str = "Create, validate, share and run reusable powerups";
const LONG_ABOUT: &str = "Powerup is a small, self-contained unit that people and AI agents can inspect, validate and run. Executable powerups run a command; flow powerups compose commands and other powerups with captured state; skill powerups carry Agent Skills compatible instructions, scripts and references.";
const AFTER_HELP: &str = "Examples:
  powerup new hello-powerup
  powerup blueprint list
  powerup blueprint show research-desk
  powerup blueprint create research-desk team-research --set depth=deep
  powerup new hello-flow --flow
  powerup validate hello-powerup
  powerup build hello-powerup
  powerup test hello-powerup
  powerup test --all
  powerup plan hello-powerup --input who=Rust
  powerup graph
  powerup graph --dot
  powerup run hello-powerup --input who=Rust
  powerup run hello-flow
  powerup install ./hello-powerup
  powerup pack hello-powerup
  powerup verify ./hello-powerup-0.1.0.powerup.tar.gz
  powerup install ./hello-powerup-0.1.0.powerup.tar.gz
  powerup search pricing --registry https://example.com/powerups.json
  powerup key generate
  powerup sign ./hello-powerup-0.1.0.powerup.tar.gz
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
        #[arg(long, conflicts_with = "flow")]
        skill: bool,

        /// Create a multi-step flow powerup instead of a single command
        #[arg(long, conflicts_with = "skill")]
        flow: bool,

        /// Create a Rust guest compiled to WebAssembly
        #[arg(long, conflicts_with_all = ["skill", "flow"])]
        wasm: bool,

        /// Catalog category such as engineering, security or writing
        #[arg(long)]
        category: Option<String>,
    },

    /// List powerups from ./powerups and ~/.powerup/powerups
    List {
        /// Only show this category
        #[arg(long)]
        category: Option<String>,

        /// Only show powerups with this tag
        #[arg(long)]
        tag: Option<String>,

        /// Only show executable or skill powerups
        #[arg(long, value_enum)]
        kind: Option<KindArg>,
    },

    /// Inspect and index a powerup repository catalog
    Catalog {
        /// Catalog root (defaults to ./powerups)
        path: Option<PathBuf>,

        /// Write the catalog to a file; .md is Markdown, otherwise JSON
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Print a Markdown catalog instead of the grouped terminal view
        #[arg(long)]
        markdown: bool,
    },

    /// Show a powerup's manifest, inputs and POWERUP.md
    Show {
        /// Powerup name or path
        name: String,
    },

    /// Inspect and run the internal tools owned by a skill
    Tool {
        #[command(subcommand)]
        command: ToolCommand,
    },

    /// Browse built-in deep templates and render one into a new project
    Blueprint {
        #[command(subcommand)]
        command: BlueprintCommand,
    },

    /// Create, inspect and run executable capabilities
    Capability {
        #[command(subcommand)]
        command: CapabilityCommand,
    },

    /// Run the declarative tests in a powerup's tests/ directory
    Test {
        /// Powerup directory, name, or powerup.yaml (defaults to .)
        target: Option<String>,

        /// Test every executable powerup in a catalog (default root: ./powerups)
        #[arg(long)]
        all: bool,
    },

    /// Validate powerup.yaml and POWERUP.md
    Validate {
        /// Powerup directory or powerup.yaml path (defaults to .)
        path: Option<PathBuf>,
    },

    /// Compile a powerup's Rust source to its wasm.artifact
    Build {
        /// Powerup directory or name
        path: String,
    },

    /// Run a powerup, streaming its output and returning its exit code
    Run {
        /// Powerup name or path
        name: String,

        /// Input as KEY=VALUE (repeatable)
        #[arg(short = 'i', long = "input", value_name = "KEY=VALUE", action = ArgAction::Append)]
        input: Vec<String>,

        /// Enforce the manifest's permissions with the platform sandbox
        #[arg(long)]
        sandbox: bool,
    },

    /// Show the dependency graph of a catalog
    Graph {
        /// Catalog root (defaults to ./powerups)
        path: Option<PathBuf>,

        /// Emit Graphviz DOT instead of the terminal view
        #[arg(long)]
        dot: bool,

        /// Exit with status 1 when the graph has cycles, missing children or invalid entries
        #[arg(long)]
        check: bool,
    },

    /// Show what a powerup would run without executing it
    Plan {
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

        /// Signature sidecar (defaults to <pack>.sig when present)
        #[arg(long)]
        signature: Option<PathBuf>,

        /// Require a valid signature by this Ed25519 public key
        #[arg(long)]
        public_key: Option<String>,

        /// Fail if the pack has no signature sidecar
        #[arg(long)]
        require_signature: bool,
    },

    /// Generate, inspect and manage Ed25519 signing keys
    Key {
        #[command(subcommand)]
        command: KeyCommand,
    },

    /// Sign a portable powerup pack with an Ed25519 key
    Sign {
        /// Archive to sign
        path: PathBuf,

        /// Private key file (defaults to ~/.powerup/keys/default.key)
        #[arg(short, long)]
        key: Option<PathBuf>,

        /// Signature output (defaults to <pack>.sig)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Replace an existing signature file
        #[arg(long)]
        force: bool,
    },

    /// Search local powerups or a remote registry index
    Search {
        /// Search term (empty lists the local or remote catalog)
        query: Option<String>,

        /// Registry index URL (or set POWERUP_REGISTRY); omit to search locally
        #[arg(long, env = "POWERUP_REGISTRY")]
        registry: Option<String>,

        /// Maximum number of results to show
        #[arg(long, default_value_t = 20)]
        limit: usize,

        /// Only search this category (local search)
        #[arg(long)]
        category: Option<String>,

        /// Only search powerups with this tag (local search)
        #[arg(long)]
        tag: Option<String>,

        /// Only search executable or skill powerups (local search)
        #[arg(long, value_enum)]
        kind: Option<KindArg>,
    },

    /// Install a directory, pack, URL, or registry name into ~/.powerup/powerups
    Install {
        /// Powerup directory, pack path, http(s)/file URL, or registry name
        target: String,

        /// Expected SHA-256 hex digest (remote installs require one)
        #[arg(long)]
        sha256: Option<String>,

        /// Registry index used when target is a name (or set POWERUP_REGISTRY)
        #[arg(long, env = "POWERUP_REGISTRY")]
        registry: Option<String>,

        /// Exact registry version (latest when omitted)
        #[arg(long)]
        version: Option<String>,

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

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum KindArg {
    Executable,
    Flow,
    Skill,
}

impl KindArg {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Executable => "executable",
            Self::Flow => "flow",
            Self::Skill => "skill",
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum ToolCommand {
    /// List the internal tools carried by a skill
    List {
        /// Skill name or path
        skill: String,
    },

    /// Show one internal tool's manifest and documentation
    Show {
        /// Skill name or path
        skill: String,

        /// Tool name
        tool: String,
    },

    /// Run one internal tool from a skill
    Run {
        /// Skill name or path
        skill: String,

        /// Tool name
        tool: String,

        /// Input as KEY=VALUE (repeatable)
        #[arg(short = 'i', long = "input", value_name = "KEY=VALUE", action = ArgAction::Append)]
        input: Vec<String>,

        /// Enforce the tool manifest's permissions with the platform sandbox
        #[arg(long)]
        sandbox: bool,
    },

    /// Create a command tool inside a skill
    New {
        /// Skill name or path
        skill: String,

        /// Tool name (lowercase letters, digits and hyphens)
        name: String,

        /// Tool description
        #[arg(long)]
        description: Option<String>,

        /// Command template. Defaults to a simple echo.
        #[arg(long)]
        command: Option<String>,

        /// Input declaration NAME:TYPE[:required], repeatable
        #[arg(long = "input", value_name = "NAME:TYPE[:required]", action = ArgAction::Append)]
        input: Vec<String>,

        /// Replace an existing tool
        #[arg(long)]
        force: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum BlueprintCommand {
    /// List built-in blueprints
    List {
        /// Only show blueprints in this category
        #[arg(long)]
        category: Option<String>,

        /// Only show blueprints with this tag
        #[arg(long)]
        tag: Option<String>,

        /// Only show blueprints at this level
        #[arg(long, value_enum)]
        level: Option<BlueprintLevelArg>,
    },

    /// Show a blueprint's inputs, files and build plan
    Show {
        /// Blueprint id, for example research-desk
        id: String,
    },

    /// Render a blueprint into a new directory
    Create {
        /// Blueprint id, for example research-desk
        id: String,

        /// Name for the generated powerup or suite
        name: String,

        /// Parent directory for the generated root (defaults to .)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Override the generated description
        #[arg(long)]
        description: Option<String>,

        /// Set the generated author
        #[arg(long)]
        author: Option<String>,

        /// Override the generated catalog category
        #[arg(long)]
        category: Option<String>,

        /// Set a blueprint value as KEY=VALUE (repeatable)
        #[arg(long = "set", value_name = "KEY=VALUE", action = ArgAction::Append)]
        set: Vec<String>,

        /// Replace an existing directory
        #[arg(long)]
        force: bool,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum BlueprintLevelArg {
    Starter,
    Advanced,
    Expert,
}

impl BlueprintLevelArg {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Starter => "starter",
            Self::Advanced => "advanced",
            Self::Expert => "expert",
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum KeyCommand {
    /// Generate a new Ed25519 key pair
    Generate {
        /// Private key path (defaults to ~/.powerup/keys/default.key)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Replace an existing key
        #[arg(long)]
        force: bool,
    },

    /// Print the public key for a private key
    Show {
        /// Private key path (defaults to ~/.powerup/keys/default.key)
        #[arg(short, long)]
        key: Option<PathBuf>,
    },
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

#[derive(Debug, Subcommand)]
pub enum CapabilityCommand {
    /// List capabilities in ./capabilities and ~/.powerup/capabilities
    List,
    /// Show a capability manifest and CAPABILITY.md
    Show { name: String },
    /// Validate a capability directory
    Validate { path: Option<PathBuf> },
    /// Run a capability in an isolated git worktree
    Run {
        name: String,
        #[arg(short = 'i', long = "input", action = ArgAction::Append)]
        input: Vec<String>,
        #[arg(long)]
        workspace: Option<PathBuf>,
        #[arg(long)]
        in_place: bool,
    },
    /// Resume a run waiting for an agent artifact or human answer
    Resume {
        run: PathBuf,
        #[arg(long)]
        artifacts: Option<PathBuf>,
        #[arg(long)]
        answer: Option<PathBuf>,
        #[arg(long)]
        retry: bool,
    },
}
