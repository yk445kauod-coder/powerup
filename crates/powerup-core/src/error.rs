use std::path::PathBuf;

use thiserror::Error;

use crate::validate::ValidationReport;

/// Convenient result alias used throughout the core crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Every error produced by `powerup-core` carries enough context to be shown to a user.
#[derive(Debug, Error)]
pub enum Error {
    #[error("could not find `{file}` in `{dir}`")]
    ManifestMissing { dir: PathBuf, file: &'static str },

    #[error("could not find `POWERUP.md` in `{dir}`")]
    DocumentationMissing { dir: PathBuf },

    #[error("path does not exist: `{path}`")]
    PathNotFound { path: PathBuf },

    #[error("could not read `{path}`: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("could not write `{path}`: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("could not create directory `{path}`: {source}")]
    CreateDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("could not remove `{path}`: {source}")]
    Remove {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("could not copy `{from}` to `{to}`: {source}")]
    Copy {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("could not inspect `{path}`: {source}")]
    Inspect {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error(
        "cannot install `{path}`: symbolic links are not supported; copy the real file into the powerup"
    )]
    UnsupportedSymlink { path: PathBuf },

    #[error("cannot install `{path}`: only regular files and directories are supported")]
    UnsupportedFileType { path: PathBuf },

    #[error("invalid YAML in `{path}`: {source}")]
    Yaml {
        path: PathBuf,
        #[source]
        source: serde_yaml::Error,
    },

    #[error("invalid frontmatter in `{path}`: {source}")]
    Doc {
        path: PathBuf,
        #[source]
        source: crate::doc::DocError,
    },

    #[error("invalid powerup at `{path}`:\n{report}")]
    Invalid {
        path: PathBuf,
        report: ValidationReport,
    },

    #[error("powerup `{name}` is defined more than once: `{first}` and `{second}`")]
    DuplicatePowerup {
        name: String,
        first: PathBuf,
        second: PathBuf,
    },

    #[error("could not determine the current working directory: {0}")]
    CurrentDir(#[source] std::io::Error),

    #[error(
        "could not determine your home directory; set POWERUP_HOME to choose where powerups live"
    )]
    HomeDir,

    #[error("POWERUP_HOME is set but empty")]
    EmptyHomeOverride,

    #[error("unknown input `{name}` for powerup `{powerup}`; accepted inputs: {accepted}")]
    UnknownInput {
        powerup: String,
        name: String,
        accepted: String,
    },

    #[error("missing required input `{name}` for powerup `{powerup}`")]
    MissingInput { powerup: String, name: String },

    #[error("invalid value for input `{name}`: {message}")]
    InvalidInput { name: String, message: String },

    #[error("invalid placeholder in command: {message}")]
    Template { message: String },

    #[error("invalid powerup name `{name}`: {reason}")]
    InvalidName { name: String, reason: &'static str },

    #[error(
        "powerup `{name}` was not found; searched: {searched}\nhelp: install it first with `powerup install <path>` (or `powerup install {name} --registry <url>`), or run the command from the catalog root that contains `./powerups`"
    )]
    PowerupNotFound { name: String, searched: String },

    #[error("capability `{name}` was not found; searched: {searched}")]
    CapabilityNotFound { name: String, searched: String },

    #[error("capability run failed: {message}")]
    CapabilityRun { message: String },

    #[error("powerup `{name}` is already installed at `{path}`; use `--force` to replace it")]
    InstallExists { name: String, path: PathBuf },

    #[error("the powerup command is empty")]
    EmptyCommand,

    #[error("powerup `{name}` is instruction-only; add run.command, a flow, or wasm")]
    NotExecutable { name: String },

    #[error("cannot load WebAssembly `{path}`: {message}")]
    Wasm { path: PathBuf, message: String },

    #[error("WebAssembly powerup `{name}` failed: {message}")]
    WasmRun { name: String, message: String },

    #[error("invalid flow: {message}")]
    Flow { message: String },

    #[error("cannot plan powerup: {message}")]
    Plan { message: String },

    #[error("no test files found in `{dir}`; add tests/*.yaml")]
    TestsMissing { dir: PathBuf },

    #[error("`{path}` is missing the YAML frontmatter required by Agent Skills")]
    SkillFrontmatterMissing { path: PathBuf },

    #[error("cannot write skill to `{path}`: it already exists")]
    SkillTargetExists { path: PathBuf },

    #[error("skill `{skill}` has no internal tool `{name}`; tools live in `{dir}`")]
    ToolNotFound {
        skill: String,
        name: String,
        dir: PathBuf,
    },

    #[error("internal tool `{skill}/{name}` already exists at `{path}`; use --force to replace it")]
    ToolExists {
        skill: String,
        name: String,
        path: PathBuf,
    },

    #[error("skill source `{path}` has no SKILL.md")]
    SkillFileMissing { path: PathBuf },

    #[error("invalid skill `{path}`: {reason}")]
    SkillInvalid { path: PathBuf, reason: String },
    #[error("unknown blueprint `{id}`; available: {available}")]
    BlueprintNotFound { id: String, available: String },

    #[error("cannot create blueprint in `{path}`: it already exists; use --force to replace it")]
    BlueprintTargetExists { path: PathBuf },

    #[error("unknown blueprint variable `{key}`; accepted: {accepted}")]
    BlueprintVariable { key: String, accepted: String },

    #[error("invalid blueprint template `{file}`: {reason}")]
    BlueprintTemplate { file: String, reason: String },

    #[error("generated blueprint has no powerup manifests in `{path}`")]
    BlueprintEmpty { path: PathBuf },

    #[error("generated blueprint is invalid at `{path}`:\n{report}")]
    BlueprintInvalid {
        path: PathBuf,
        report: ValidationReport,
    },

    #[error("cannot export a skill into its own source directory `{path}`")]
    SkillTargetInsideSource { path: PathBuf },

    #[error("pack file `{path}` already exists; use `--force` to replace it")]
    PackExists { path: PathBuf },

    #[error("invalid powerup pack `{path}`: {reason}")]
    PackInvalid { path: PathBuf, reason: String },

    #[error("checksum file `{path}` was not found; pass --sha256 or create the file")]
    ChecksumMissing { path: PathBuf },

    #[error("invalid checksum file `{path}`: {reason}")]
    ChecksumInvalid { path: PathBuf, reason: String },

    #[error("checksum mismatch for `{path}`: expected {expected}, got {actual}")]
    ChecksumMismatch {
        path: PathBuf,
        expected: String,
        actual: String,
    },

    #[error("powerup `{name}` exceeded its {seconds}s timeout")]
    Timeout { name: String, seconds: u64 },

    #[error("signing key `{path}` already exists; use --force to replace it")]
    KeyExists { path: PathBuf },

    #[error("invalid signing key `{path}`: {reason}")]
    KeyInvalid { path: PathBuf, reason: String },

    #[error("signature file `{path}` already exists; use --force to replace it")]
    SignatureExists { path: PathBuf },

    #[error("signature file `{path}` was not found; sign the pack first or pass --signature")]
    SignatureMissing { path: PathBuf },

    #[error("invalid signature: {reason}")]
    SignatureInvalid { reason: String },

    #[error("signature was made by `{actual}`, not the trusted key `{expected}`")]
    SignatureKeyMismatch { expected: String, actual: String },

    #[error("registry error: {reason}")]
    Registry { reason: String },

    #[error("remote request failed for `{url}`: {reason}")]
    Http { url: String, reason: String },

    #[error("could not create a temporary download directory: {source}")]
    TempDir {
        #[source]
        source: std::io::Error,
    },

    #[error("sandbox error: {reason}")]
    Sandbox { reason: String },

    #[error("sandboxing is not supported here: {reason}")]
    SandboxUnsupported { reason: String },

    #[error("refusing to extract unsafe path from `{path}`: {reason}")]
    UnsafeArchive { path: PathBuf, reason: String },

    #[error("could not start command `{program}`: {source}")]
    Spawn {
        program: String,
        #[source]
        source: std::io::Error,
    },

    #[error("could not run command `{program}`: {source}")]
    Run {
        program: String,
        #[source]
        source: std::io::Error,
    },

    #[error("manifest `{path}` parsed but could not be loaded; this is a Powerup bug")]
    Internal { path: PathBuf },
}
