use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};

use tokio::process::Command;

use crate::error::{Error, Result};
use crate::model::Manifest;
use crate::template::render;
use crate::validate::LoadedTrick;

/// Values supplied by the user, keyed by input name.
pub type InputValues = BTreeMap<String, String>;

/// Applies defaults, checks types and rejects unknown inputs.
pub fn resolve_inputs(manifest: &Manifest, provided: &InputValues) -> Result<InputValues> {
    for name in provided.keys() {
        if manifest.input(name).is_none() {
            let accepted = if manifest.inputs.is_empty() {
                "none".to_owned()
            } else {
                manifest.input_names().join(", ")
            };
            return Err(Error::UnknownInput {
                trick: manifest.name.clone(),
                name: name.clone(),
                accepted,
            });
        }
    }

    let mut values = InputValues::new();
    for input in &manifest.inputs {
        let value = if let Some(raw) = provided.get(&input.name) {
            input
                .normalize_raw(raw)
                .map_err(|message| Error::InvalidInput {
                    name: input.name.clone(),
                    message,
                })?
        } else if let Some(default) =
            input
                .default_string()
                .map_err(|message| Error::InvalidInput {
                    name: input.name.clone(),
                    message,
                })?
        {
            default
        } else if input.required {
            return Err(Error::MissingInput {
                trick: manifest.name.clone(),
                name: input.name.clone(),
            });
        } else {
            String::new()
        };
        values.insert(input.name.clone(), value);
    }

    Ok(values)
}

/// Options for one command execution.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    pub inputs: InputValues,
    /// Capture stdout/stderr instead of inheriting the terminal.
    pub capture: bool,
    /// Directory the command runs in; inherited when `None`.
    pub cwd: Option<PathBuf>,
}

impl RunOptions {
    pub fn new(inputs: InputValues) -> Self {
        Self {
            inputs,
            ..Self::default()
        }
    }

    pub fn captured(inputs: InputValues) -> Self {
        Self {
            inputs,
            capture: true,
            ..Self::default()
        }
    }
}

/// What happened after a trick command finished.
#[derive(Debug, Clone)]
pub struct RunOutcome {
    pub command: Vec<String>,
    pub status: ExitStatus,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
}

impl RunOutcome {
    pub fn success(&self) -> bool {
        self.status.success()
    }

    pub fn exit_code(&self) -> Option<i32> {
        self.status.code()
    }

    /// Exit code, mapping a signal termination to 1.
    pub fn code_or_1(&self) -> i32 {
        self.status.code().unwrap_or(1)
    }

    #[cfg(unix)]
    pub fn signal(&self) -> Option<i32> {
        use std::os::unix::process::ExitStatusExt;
        self.status.signal()
    }

    #[cfg(not(unix))]
    pub fn signal(&self) -> Option<i32> {
        None
    }
}

/// Renders and executes a trick.
pub async fn run_trick(trick: &LoadedTrick, options: RunOptions) -> Result<RunOutcome> {
    let values = resolve_inputs(trick.manifest(), &options.inputs)?;
    let args = render(&trick.manifest().run.command, &values)?;
    let Some((program, rest)) = args.split_first() else {
        return Err(Error::EmptyCommand);
    };
    tracing::debug!(trick = trick.name(), command = ?args, "running trick");

    let direct = build_command(trick, program, rest, &values, &options);
    match execute(direct, options.capture).await {
        Ok(mut outcome) => {
            outcome.command = args;
            Ok(outcome)
        }
        Err(error) => {
            if let Some(fallback) = fallback_command(&error, &args, trick, &values, &options) {
                let mut outcome = execute(fallback, options.capture).await?;
                outcome.command = args;
                Ok(outcome)
            } else {
                Err(error)
            }
        }
    }
}

fn build_command(
    trick: &LoadedTrick,
    program: &str,
    args: &[String],
    values: &InputValues,
    options: &RunOptions,
) -> Command {
    let mut command = Command::new(program);
    command.args(args);

    command
        .env("TRICK_NAME", trick.name())
        .env("TRICK_VERSION", trick.version())
        .env("TRICK_DIR", trick.root())
        .env("TRICK_MANIFEST", trick.manifest_path());

    for (name, value) in values {
        command.env(input_env_name(name), value);
    }

    if let Some(cwd) = &options.cwd {
        command.current_dir(cwd);
    }

    if options.capture {
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
    } else {
        command
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit());
    }

    command
}

async fn execute(mut command: Command, capture: bool) -> Result<RunOutcome> {
    if capture {
        let program = format!("{:?}", command.as_std().get_program());
        let output = command
            .output()
            .await
            .map_err(|source| Error::Spawn { program, source })?;
        Ok(RunOutcome {
            command: Vec::new(),
            status: output.status,
            stdout: Some(String::from_utf8_lossy(&output.stdout).into_owned()),
            stderr: Some(String::from_utf8_lossy(&output.stderr).into_owned()),
        })
    } else {
        let program = format!("{:?}", command.as_std().get_program());
        let status = command
            .status()
            .await
            .map_err(|source| Error::Spawn { program, source })?;
        Ok(RunOutcome {
            command: Vec::new(),
            status,
            stdout: None,
            stderr: None,
        })
    }
}

/// Windows treats `echo` and friends as shell built-ins. If the executable is
/// missing there, retry through `cmd /C` so the same trick works everywhere.
#[cfg(windows)]
fn fallback_command(
    error: &Error,
    args: &[String],
    trick: &LoadedTrick,
    values: &InputValues,
    options: &RunOptions,
) -> Option<Command> {
    let Error::Spawn { source, .. } = error else {
        return None;
    };
    if source.kind() != std::io::ErrorKind::NotFound {
        return None;
    }
    let joined = args
        .iter()
        .map(|arg| {
            if arg.is_empty() || arg.chars().any(char::is_whitespace) || arg.contains('"') {
                format!("\"{}\"", arg.replace('"', "\\\""))
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    Some(build_command(
        trick,
        "cmd",
        &["/C".to_owned(), joined],
        values,
        options,
    ))
}

#[cfg(not(windows))]
fn fallback_command(
    _error: &Error,
    _args: &[String],
    _trick: &LoadedTrick,
    _values: &InputValues,
    _options: &RunOptions,
) -> Option<Command> {
    None
}

fn input_env_name(name: &str) -> String {
    let mut env = String::from("TRICK_INPUT_");
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            env.push(ch.to_ascii_uppercase());
        } else {
            env.push('_');
        }
    }
    env
}
