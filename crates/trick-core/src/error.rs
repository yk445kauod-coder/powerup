use std::path::PathBuf;

use thiserror::Error;

use crate::validate::ValidationReport;

/// Convenient result alias used throughout the core crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Every error produced by `trick-core` carries enough context to be shown to a user.
#[derive(Debug, Error)]
pub enum Error {
    #[error("could not find `{file}` in `{dir}`")]
    ManifestMissing { dir: PathBuf, file: &'static str },

    #[error("could not find `TRICK.md` in `{dir}`")]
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
        "cannot install `{path}`: symbolic links are not supported; copy the real file into the trick"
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

    #[error("invalid trick at `{path}`:\n{report}")]
    Invalid {
        path: PathBuf,
        report: ValidationReport,
    },

    #[error("could not determine the current working directory: {0}")]
    CurrentDir(#[source] std::io::Error),

    #[error("could not determine your home directory; set TRICKS_HOME to choose where tricks live")]
    HomeDir,

    #[error("TRICKS_HOME is set but empty")]
    EmptyHomeOverride,

    #[error("unknown input `{name}` for trick `{trick}`; accepted inputs: {accepted}")]
    UnknownInput {
        trick: String,
        name: String,
        accepted: String,
    },

    #[error("missing required input `{name}` for trick `{trick}`")]
    MissingInput { trick: String, name: String },

    #[error("invalid value for input `{name}`: {message}")]
    InvalidInput { name: String, message: String },

    #[error("invalid placeholder in command: {message}")]
    Template { message: String },

    #[error("invalid trick name `{name}`: {reason}")]
    InvalidName { name: String, reason: &'static str },

    #[error("trick `{name}` was not found; searched: {searched}")]
    TrickNotFound { name: String, searched: String },

    #[error("trick `{name}` is already installed at `{path}`; use `--force` to replace it")]
    InstallExists { name: String, path: PathBuf },

    #[error("the trick command is empty")]
    EmptyCommand,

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

    #[error("manifest `{path}` parsed but could not be loaded; this is a Tricks bug")]
    Internal { path: PathBuf },
}
