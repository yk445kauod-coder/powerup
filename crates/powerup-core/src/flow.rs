//! Sequential, stateful flows made from commands and other powerups.
//!
//! A flow is deliberately small: every step either runs a child powerup or a
//! command, sees the declared inputs plus the captured output of earlier
//! steps, and can be skipped with a condition. There is no hidden scheduler;
//! the step list is the program.

use std::time::Duration;

use crate::condition;
use crate::error::{Error, Result};
use crate::model::{FlowStep, RunSpec};
use crate::runner::{
    InputValues, RunOptions, absolute_path, resolve_inputs_at, run_powerup, run_spec,
};
use crate::store::Store;
use crate::template::render_value;
use crate::validate::LoadedPowerup;

/// Guards against a flow that eventually calls itself.
pub const MAX_FLOW_DEPTH: usize = 32;

/// What happened to one flow step.
#[derive(Debug, Clone)]
pub struct FlowStepOutcome {
    pub id: String,
    pub kind: &'static str,
    pub description: String,
    pub command: Vec<String>,
    pub success: bool,
    pub skipped: bool,
    /// Number of attempts made; 0 for a skipped step.
    pub attempts: u32,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub error: Option<String>,
}

/// The complete result of a flow.
#[derive(Debug, Clone)]
pub struct FlowOutcome {
    pub name: String,
    pub steps: Vec<FlowStepOutcome>,
    pub output: String,
    pub success: bool,
}

impl FlowOutcome {
    pub fn exit_code(&self) -> i32 {
        if self.success {
            0
        } else {
            self.steps
                .iter()
                .rev()
                .find_map(|step| step.exit_code.filter(|code| *code != 0))
                .unwrap_or(1)
        }
    }
}

struct StepRun {
    command: Vec<String>,
    success: bool,
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
    error: Option<String>,
}

/// Runs every step in a flow, passing captured output to later steps.
pub async fn run_flow(
    powerup: &LoadedPowerup,
    options: RunOptions,
    store: Option<&Store>,
) -> Result<FlowOutcome> {
    run_flow_inner(powerup, options, store, 0).await
}

async fn run_flow_inner(
    powerup: &LoadedPowerup,
    options: RunOptions,
    store: Option<&Store>,
    depth: usize,
) -> Result<FlowOutcome> {
    if depth >= MAX_FLOW_DEPTH {
        return Err(flow_error(format!(
            "flow `{}` exceeded the maximum nesting depth of {MAX_FLOW_DEPTH}",
            powerup.name()
        )));
    }
    let flow = powerup.manifest().flow.as_ref().ok_or_else(|| {
        flow_error(format!(
            "powerup `{}` is not a flow; set `kind: flow` and add `flow.steps`",
            powerup.name()
        ))
    })?;
    if flow.steps.is_empty() {
        return Err(flow_error(format!(
            "flow `{}` has no steps",
            powerup.name()
        )));
    }

    let base = options
        .cwd
        .as_deref()
        .map(absolute_path)
        .or_else(|| std::env::current_dir().ok());
    let mut values = resolve_inputs_at(powerup.manifest(), &options.inputs, base.as_deref())?;
    let mut outcomes = Vec::with_capacity(flow.steps.len());
    let mut last_output = String::new();
    let mut failed = false;

    for step in &flow.steps {
        if let Some(condition) = &step.when {
            match condition::evaluate(condition, &values) {
                Ok(false) => {
                    outcomes.push(skipped_outcome(step));
                    insert_step_state(&mut values, step, &skipped_run(), true, 0);
                    continue;
                }
                Ok(true) => {}
                Err(error) => {
                    let run = error_run(&error);
                    outcomes.push(step_outcome(step, &run, 1, Some(error.to_string())));
                    insert_step_state(&mut values, step, &run, false, 1);
                    failed = true;
                    if !step.continue_on_error {
                        break;
                    }
                    continue;
                }
            }
        }

        let (run, attempts) =
            run_step_with_retries(powerup, step, &values, &options, store, depth + 1).await;
        last_output.clone_from(&run.stdout);
        insert_step_state(&mut values, step, &run, run.success, attempts);
        outcomes.push(step_outcome(step, &run, attempts, None));
        if !run.success {
            failed = true;
            if !step.continue_on_error {
                break;
            }
        }
    }

    let output = if flow.output.trim().is_empty() {
        last_output
    } else {
        render_value(&flow.output, &values)?
    };

    Ok(FlowOutcome {
        name: powerup.name().to_owned(),
        steps: outcomes,
        output,
        success: !failed,
    })
}

async fn run_step_with_retries(
    flow: &LoadedPowerup,
    step: &FlowStep,
    values: &InputValues,
    options: &RunOptions,
    store: Option<&Store>,
    depth: usize,
) -> (StepRun, u32) {
    let attempts = step.retry.as_ref().map_or(1, |retry| retry.attempts.max(1));
    let mut attempt = 0;
    loop {
        attempt += 1;
        let run = match run_step(flow, step, values, options, store, depth).await {
            Ok(run) => run,
            Err(error) => error_run(&error),
        };
        if run.success || attempt >= attempts {
            return (run, attempt);
        }
        if let Some(retry) = &step.retry {
            let delay = retry.delay_after(attempt);
            tracing::debug!(
                step = step.id,
                attempt,
                attempts,
                delay_ms = delay,
                "retrying failed flow step"
            );
            if delay > 0 {
                tokio::time::sleep(Duration::from_millis(delay)).await;
            }
        }
    }
}

async fn run_step(
    flow: &LoadedPowerup,
    step: &FlowStep,
    values: &InputValues,
    options: &RunOptions,
    store: Option<&Store>,
    depth: usize,
) -> Result<StepRun> {
    if let Some(target) = &step.powerup {
        let child = resolve_child(flow, step, target, store)?;
        let mut inputs = InputValues::new();
        for (key, template) in &step.inputs {
            inputs.insert(key.clone(), render_value(template, values)?);
        }
        let child_options = RunOptions {
            inputs,
            capture: true,
            cwd: None,
            sandbox: options.sandbox || flow.manifest().sandbox,
        };

        if child.manifest().is_flow() {
            let outcome = Box::pin(run_flow_inner(&child, child_options, store, depth)).await?;
            let error = (!outcome.success).then(|| {
                outcome
                    .steps
                    .iter()
                    .find_map(|step| step.error.clone())
                    .unwrap_or_else(|| format!("child flow `{}` failed", child.name()))
            });
            return Ok(StepRun {
                command: Vec::new(),
                success: outcome.success,
                exit_code: Some(outcome.exit_code()),
                stdout: outcome.output,
                stderr: String::new(),
                error,
            });
        }

        let outcome = run_powerup(&child, child_options).await?;
        let success = outcome.success();
        let exit_code = outcome.exit_code();
        return Ok(StepRun {
            command: outcome.command,
            success,
            exit_code,
            stdout: outcome.stdout.unwrap_or_default(),
            stderr: outcome.stderr.unwrap_or_default(),
            error: None,
        });
    }

    let command = step.command.as_ref().ok_or_else(|| {
        flow_error(format!(
            "step `{}` must declare either `powerup` or `command`",
            step.id
        ))
    })?;
    let spec = RunSpec {
        command: command.clone(),
        env: step.env.clone(),
        timeout_seconds: step.timeout_seconds,
        cwd: step.cwd,
    };
    let command_options = RunOptions {
        inputs: values.clone(),
        capture: true,
        cwd: None,
        sandbox: options.sandbox,
    };
    let outcome = run_spec(flow, &spec, values, &command_options).await?;
    let success = outcome.success();
    let exit_code = outcome.exit_code();
    Ok(StepRun {
        command: outcome.command,
        success,
        exit_code,
        stdout: outcome.stdout.unwrap_or_default(),
        stderr: outcome.stderr.unwrap_or_default(),
        error: None,
    })
}

fn resolve_child(
    flow: &LoadedPowerup,
    step: &FlowStep,
    target: &str,
    store: Option<&Store>,
) -> Result<LoadedPowerup> {
    let candidate = flow.root().join(target);
    if candidate.exists() {
        return LoadedPowerup::load(&candidate);
    }
    if let Some(store) = store {
        return store.resolve(target);
    }
    Err(flow_error(format!(
        "step `{}` could not find child powerup `{target}` next to `{}`; use a path relative to the flow or run it through the CLI/MCP store",
        step.id,
        flow.root().display()
    )))
}

fn insert_step_state(
    values: &mut InputValues,
    step: &FlowStep,
    run: &StepRun,
    success: bool,
    attempts: u32,
) {
    let prefix = format!("steps.{}", step.id);
    values.insert(format!("{prefix}.stdout"), run.stdout.clone());
    values.insert(format!("{prefix}.stderr"), run.stderr.clone());
    values.insert(format!("{prefix}.output"), run.stdout.clone());
    values.insert(
        format!("{prefix}.exit_code"),
        run.exit_code.unwrap_or(1).to_string(),
    );
    values.insert(format!("{prefix}.success"), success.to_string());
    values.insert(format!("{prefix}.attempts"), attempts.to_string());
}

fn step_outcome(
    step: &FlowStep,
    run: &StepRun,
    attempts: u32,
    error: Option<String>,
) -> FlowStepOutcome {
    FlowStepOutcome {
        id: step.id.clone(),
        kind: if step.powerup.is_some() {
            "powerup"
        } else {
            "command"
        },
        description: step.description.clone(),
        command: run.command.clone(),
        success: run.success,
        skipped: false,
        attempts,
        exit_code: run.exit_code,
        stdout: run.stdout.clone(),
        stderr: run.stderr.clone(),
        error: error.or_else(|| run.error.clone()),
    }
}

fn skipped_outcome(step: &FlowStep) -> FlowStepOutcome {
    FlowStepOutcome {
        id: step.id.clone(),
        kind: if step.powerup.is_some() {
            "powerup"
        } else {
            "command"
        },
        description: step.description.clone(),
        command: Vec::new(),
        success: true,
        skipped: true,
        attempts: 0,
        exit_code: None,
        stdout: String::new(),
        stderr: String::new(),
        error: None,
    }
}

fn skipped_run() -> StepRun {
    StepRun {
        command: Vec::new(),
        success: true,
        exit_code: Some(0),
        stdout: String::new(),
        stderr: String::new(),
        error: None,
    }
}

fn error_run(error: &Error) -> StepRun {
    StepRun {
        command: Vec::new(),
        success: false,
        exit_code: Some(1),
        stdout: String::new(),
        stderr: error.to_string(),
        error: Some(error.to_string()),
    }
}

fn flow_error(message: impl Into<String>) -> Error {
    Error::Flow {
        message: message.into(),
    }
}
