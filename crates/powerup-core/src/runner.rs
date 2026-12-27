use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use tokio::process::Command;

use crate::error::{Error, Result};
use crate::model::{Manifest, RunSpec, WorkingDirectory};
use crate::template::{render, render_value};
use crate::validate::LoadedPowerup;

/// Values supplied by the user, keyed by input name.
pub type InputValues = BTreeMap<String, String>;

/// Applies defaults, checks types and rejects unknown inputs.
pub fn resolve_inputs(manifest: &Manifest, provided: &InputValues) -> Result<InputValues> {
    resolve_inputs_at(manifest, provided, None)
}

/// Applies defaults and checks types, resolving relative path inputs against `base`.
pub fn resolve_inputs_at(
    manifest: &Manifest,
    provided: &InputValues,
    base: Option<&std::path::Path>,
) -> Result<InputValues> {
    for name in provided.keys() {
        if manifest.input(name).is_none() {
            let accepted = if manifest.inputs.is_empty() {
                "none".to_owned()
            } else {
                manifest.input_names().join(", ")
            };
            return Err(Error::UnknownInput {
                powerup: manifest.name.clone(),
                name: name.clone(),
                accepted,
            });
        }
    }

    let mut values = InputValues::new();
    for input in &manifest.inputs {
        let value = if let Some(raw) = provided.get(&input.name) {
            input
                .normalize_raw_at(raw, base)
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
                powerup: manifest.name.clone(),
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
    /// Request the sandbox even when the manifest did not opt in.
    pub sandbox: bool,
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

pub(crate) fn absolute_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    }
}

/// What happened after a powerup command finished.
#[derive(Debug, Clone)]
pub struct RunOutcome {
    pub command: Vec<String>,
    /// Present for a native child process.
    pub status: Option<ExitStatus>,
    /// Present for a WebAssembly guest, which has no OS process status.
    pub code: Option<i32>,
    pub stdout: Option<String>,
    pub stderr: Option<String>,
}

impl RunOutcome {
    pub fn native(
        command: Vec<String>,
        status: ExitStatus,
        stdout: Option<String>,
        stderr: Option<String>,
    ) -> Self {
        Self {
            command,
            code: status.code(),
            status: Some(status),
            stdout,
            stderr,
        }
    }

    pub fn wasm(
        command: Vec<String>,
        code: i32,
        stdout: Option<String>,
        stderr: Option<String>,
    ) -> Self {
        Self {
            command,
            status: None,
            code: Some(code),
            stdout,
            stderr,
        }
    }

    pub fn success(&self) -> bool {
        self.exit_code() == Some(0)
    }

    pub fn exit_code(&self) -> Option<i32> {
        self.code
            .or_else(|| self.status.and_then(|status| status.code()))
    }

    /// Exit code, mapping a signal termination to 1.
    pub fn code_or_1(&self) -> i32 {
        self.exit_code().unwrap_or(1)
    }

    #[cfg(unix)]
    pub fn signal(&self) -> Option<i32> {
        use std::os::unix::process::ExitStatusExt;
        self.status.and_then(|status| status.signal())
    }

    #[cfg(not(unix))]
    pub fn signal(&self) -> Option<i32> {
        None
    }
}

/// Renders and executes a powerup's declared `run` command.
pub async fn run_powerup(powerup: &LoadedPowerup, options: RunOptions) -> Result<RunOutcome> {
    let base = options
        .cwd
        .as_deref()
        .map(absolute_path)
        .or_else(|| std::env::current_dir().ok());
    let values = resolve_inputs_at(powerup.manifest(), &options.inputs, base.as_deref())?;
    if let Some(wasm) = &powerup.manifest().wasm {
        return crate::wasm::run(powerup, wasm, &values, &options).await;
    }
    let run = powerup
        .manifest()
        .run
        .as_ref()
        .ok_or_else(|| Error::NotExecutable {
            name: powerup.name().to_owned(),
        })?;
    run_spec(powerup, run, &values, &options).await
}

/// Renders and executes an explicit command specification with already-resolved values.
///
/// Flow steps use this to run command steps with the same environment, timeout,
/// working-directory and sandbox semantics as a normal powerup command.
pub async fn run_spec(
    powerup: &LoadedPowerup,
    spec: &RunSpec,
    values: &InputValues,
    options: &RunOptions,
) -> Result<RunOutcome> {
    let args = render(&spec.command, values)?;
    let Some((program, rest)) = args.split_first() else {
        return Err(Error::EmptyCommand);
    };
    tracing::debug!(powerup = powerup.name(), command = ?args, "running command");

    let direct = build_command(powerup, spec, program, rest, values, options)?;
    match execute_with_timeout(powerup, spec, direct, options.capture).await {
        Ok(mut outcome) => {
            outcome.command = args;
            Ok(outcome)
        }
        Err(error) => {
            if let Some(fallback) = fallback_command(&error, &args, powerup, spec, values, options)
            {
                let mut outcome =
                    execute_with_timeout(powerup, spec, fallback?, options.capture).await?;
                outcome.command = args;
                Ok(outcome)
            } else {
                Err(error)
            }
        }
    }
}

async fn execute_with_timeout(
    powerup: &LoadedPowerup,
    spec: &RunSpec,
    command: Command,
    capture: bool,
) -> Result<RunOutcome> {
    let timeout = spec.timeout_seconds;
    let future = execute(command, capture);
    match timeout {
        Some(seconds) => tokio::time::timeout(Duration::from_secs(seconds), future)
            .await
            .map_err(|_| Error::Timeout {
                name: powerup.name().to_owned(),
                seconds,
            })?,
        None => future.await,
    }
}

fn build_command(
    powerup: &LoadedPowerup,
    spec: &RunSpec,
    program: &str,
    args: &[String],
    values: &InputValues,
    options: &RunOptions,
) -> Result<Command> {
    let mut command = Command::new(program);
    command.args(args).kill_on_drop(true);

    command
        .env("POWERUP_NAME", powerup.name())
        .env("POWERUP_VERSION", powerup.version())
        .env("POWERUP_DIR", powerup.root())
        .env("POWERUP_MANIFEST", powerup.manifest_path());

    for (name, value) in values {
        command.env(input_env_name(name), value);
    }

    for (key, template) in &spec.env {
        command.env(key, render_value(template, values)?);
    }

    let cwd = options
        .cwd
        .clone()
        .or_else(|| (spec.cwd == WorkingDirectory::Powerup).then(|| powerup.root().to_path_buf()));
    if let Some(cwd) = &cwd {
        command.current_dir(cwd);
    }

    if powerup.manifest().sandbox || options.sandbox {
        let permissions = powerup.manifest().permissions.clone().unwrap_or_default();
        let policy =
            crate::sandbox::SandboxPolicy::new(powerup, &permissions, program, options.cwd.clone());
        crate::sandbox::apply(&mut command, &policy)?;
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

    Ok(command)
}

async fn execute(mut command: Command, capture: bool) -> Result<RunOutcome> {
    if capture {
        let program = format!("{:?}", command.as_std().get_program());
        let output = command
            .output()
            .await
            .map_err(|source| Error::Spawn { program, source })?;
        Ok(RunOutcome::native(
            Vec::new(),
            output.status,
            Some(String::from_utf8_lossy(&output.stdout).into_owned()),
            Some(String::from_utf8_lossy(&output.stderr).into_owned()),
        ))
    } else {
        let program = format!("{:?}", command.as_std().get_program());
        let status = command
            .status()
            .await
            .map_err(|source| Error::Spawn { program, source })?;
        Ok(RunOutcome::native(Vec::new(), status, None, None))
    }
}

/// Windows treats `echo` and friends as shell built-ins. If the executable is
/// missing there, retry through `cmd /C` so the same powerup works everywhere.
#[cfg(windows)]
fn fallback_command(
    error: &Error,
    args: &[String],
    powerup: &LoadedPowerup,
    spec: &RunSpec,
    values: &InputValues,
    options: &RunOptions,
) -> Option<Result<Command>> {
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
        powerup,
        spec,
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
    _powerup: &LoadedPowerup,
    _spec: &RunSpec,
    _values: &InputValues,
    _options: &RunOptions,
) -> Option<Result<Command>> {
    None
}

fn input_env_name(name: &str) -> String {
    let mut env = String::from("POWERUP_INPUT_");
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            env.push(ch.to_ascii_uppercase());
        } else {
            env.push('_');
        }
    }
    env
}
