//! Sequential, stateful flows made from commands and other powerups.
//!
//! A flow is deliberately small: every step either runs a child powerup or a
//! command, sees the declared inputs plus the captured output of earlier
//! steps, and can be skipped with a condition. There is no hidden scheduler;
//! the step list is the program.

use std::time::Duration;

use std::future::Future;
use std::pin::Pin;

use futures_util::stream::{FuturesUnordered, StreamExt};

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
                .find_map(|step| {
                    (!step.skipped)
                        .then_some(step.exit_code)
                        .flatten()
                        .filter(|code| *code != 0)
                })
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

    let (outcomes, last_output, failed) = if flow.steps.iter().any(|step| step.needs.is_some()) {
        let result = run_dependency_steps(
            powerup,
            &flow.steps,
            &mut values,
            &options,
            store,
            depth + 1,
        )
        .await?;
        (result.outcomes, result.last_output, result.failed)
    } else {
        run_sequential_steps(
            powerup,
            &flow.steps,
            &mut values,
            &options,
            store,
            depth + 1,
        )
        .await?
    };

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

struct DependencyRun {
    outcomes: Vec<FlowStepOutcome>,
    last_output: String,
    failed: bool,
}

type StepTask<'a> = Pin<Box<dyn Future<Output = (usize, StepRun, u32)> + 'a>>;

async fn run_sequential_steps(
    flow: &LoadedPowerup,
    steps: &[FlowStep],
    values: &mut InputValues,
    options: &RunOptions,
    store: Option<&Store>,
    depth: usize,
) -> Result<(Vec<FlowStepOutcome>, String, bool)> {
    let mut outcomes = Vec::with_capacity(steps.len());
    let mut last_output = String::new();
    let mut failed = false;

    for step in steps {
        if let Some(condition) = &step.when {
            match condition::evaluate(condition, values) {
                Ok(false) => {
                    outcomes.push(skipped_outcome(step));
                    insert_step_state(values, step, &skipped_run(), true, 0);
                    continue;
                }
                Ok(true) => {}
                Err(error) => {
                    let run = error_run(&error);
                    outcomes.push(step_outcome(step, &run, 1, Some(error.to_string())));
                    insert_step_state(values, step, &run, false, 1);
                    failed = true;
                    if !step.continue_on_error {
                        break;
                    }
                    continue;
                }
            }
        }

        let (run, attempts) =
            run_step_with_retries(flow, step, values, options, store, depth).await;
        last_output.clone_from(&run.stdout);
        insert_step_state(values, step, &run, run.success, attempts);
        outcomes.push(step_outcome(step, &run, attempts, None));
        if !run.success {
            failed = true;
            if !step.continue_on_error {
                break;
            }
        }
    }

    Ok((outcomes, last_output, failed))
}

fn dependency_indices(steps: &[FlowStep]) -> Vec<Vec<usize>> {
    steps
        .iter()
        .enumerate()
        .map(|(index, step)| match &step.needs {
            Some(needs) => needs
                .iter()
                .filter_map(|id| steps.iter().position(|candidate| &candidate.id == id))
                .collect(),
            None if index == 0 => Vec::new(),
            None => vec![index - 1],
        })
        .collect()
}

fn blocked_outcome(step: &FlowStep, reason: &str) -> FlowStepOutcome {
    FlowStepOutcome {
        id: step.id.clone(),
        kind: if step.powerup.is_some() {
            "powerup"
        } else {
            "command"
        },
        description: step.description.clone(),
        command: Vec::new(),
        success: false,
        skipped: true,
        attempts: 0,
        exit_code: Some(1),
        stdout: String::new(),
        stderr: reason.to_owned(),
        error: Some(reason.to_owned()),
    }
}

fn blocked_run(reason: &str) -> StepRun {
    StepRun {
        command: Vec::new(),
        success: false,
        exit_code: Some(1),
        stdout: String::new(),
        stderr: reason.to_owned(),
        error: Some(reason.to_owned()),
    }
}

async fn run_dependency_steps(
    flow: &LoadedPowerup,
    steps: &[FlowStep],
    values: &mut InputValues,
    options: &RunOptions,
    store: Option<&Store>,
    depth: usize,
) -> Result<DependencyRun> {
    let dependencies = dependency_indices(steps);
    let count = steps.len();
    let mut done = vec![false; count];
    let mut started = vec![false; count];
    let mut failed_steps = vec![false; count];
    let mut outcomes: Vec<Option<FlowStepOutcome>> = vec![None; count];
    let mut tasks: FuturesUnordered<StepTask<'_>> = FuturesUnordered::new();
    let mut failed = false;
    let mut stop = false;
    let mut last_output = String::new();
    let mut last_index: Option<usize> = None;

    loop {
        if !stop {
            for (index, step) in steps.iter().enumerate() {
                if done[index] || started[index] {
                    continue;
                }
                if !dependencies[index]
                    .iter()
                    .all(|dependency| done[*dependency])
                {
                    continue;
                }
                if let Some(dependency) = dependencies[index].iter().find(|dependency| {
                    failed_steps[**dependency] && !steps[**dependency].continue_on_error
                }) {
                    let reason = format!(
                        "step `{}` was not run because dependency `{}` failed",
                        step.id, steps[*dependency].id
                    );
                    outcomes[index] = Some(blocked_outcome(step, &reason));
                    insert_step_state(values, step, &blocked_run(&reason), false, 0);
                    done[index] = true;
                    failed_steps[index] = true;
                    failed = true;
                    continue;
                }

                if let Some(condition) = &step.when {
                    match condition::evaluate(condition, values) {
                        Ok(false) => {
                            outcomes[index] = Some(skipped_outcome(step));
                            insert_step_state(values, step, &skipped_run(), true, 0);
                            done[index] = true;
                            continue;
                        }
                        Ok(true) => {}
                        Err(error) => {
                            let run = error_run(&error);
                            outcomes[index] =
                                Some(step_outcome(step, &run, 1, Some(error.to_string())));
                            insert_step_state(values, step, &run, false, 1);
                            done[index] = true;
                            failed_steps[index] = true;
                            failed = true;
                            if !step.continue_on_error {
                                stop = true;
                            }
                            continue;
                        }
                    }
                }

                started[index] = true;
                let flow = flow.clone();
                let step = step.clone();
                let values = values.clone();
                let options = options.clone();
                let store = store.cloned();
                tasks.push(Box::pin(async move {
                    let (run, attempts) = run_step_with_retries(
                        &flow,
                        &step,
                        &values,
                        &options,
                        store.as_ref(),
                        depth,
                    )
                    .await;
                    (index, run, attempts)
                }));
            }
        }

        if tasks.is_empty() {
            break;
        }

        let Some((index, run, attempts)) = tasks.next().await else {
            break;
        };
        done[index] = true;
        failed_steps[index] = !run.success;
        if !run.success {
            failed = true;
            if !steps[index].continue_on_error {
                stop = true;
            }
        }
        if last_index.is_none_or(|current| index >= current) {
            last_index = Some(index);
            last_output.clone_from(&run.stdout);
        }
        insert_step_state(values, &steps[index], &run, run.success, attempts);
        outcomes[index] = Some(step_outcome(&steps[index], &run, attempts, None));
    }

    if !stop && done.iter().any(|finished| !finished) {
        return Err(flow_error(
            "flow dependency graph contains a cycle or an unreachable step".to_owned(),
        ));
    }

    for (index, step) in steps.iter().enumerate() {
        if !done[index] {
            let reason = "step was not run because another step failed".to_owned();
            outcomes[index] = Some(blocked_outcome(step, &reason));
            insert_step_state(values, step, &blocked_run(&reason), false, 0);
            failed = true;
        }
    }

    Ok(DependencyRun {
        outcomes: outcomes.into_iter().flatten().collect(),
        last_output,
        failed,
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
