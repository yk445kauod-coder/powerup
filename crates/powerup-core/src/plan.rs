//! Static execution plans.
//!
//! A plan answers "what would `powerup run` do?" without spawning a process.
//! Values that depend on output from an earlier flow step stay as templates and
//! are marked `dynamic`; everything else is resolved from the declared inputs.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::error::{Error, Result};
use crate::flow::MAX_FLOW_DEPTH;
use crate::model::{FlowStep, PowerupKind, RetrySpec, WorkingDirectory};
use crate::runner::{InputValues, resolve_inputs};
use crate::store::Store;
use crate::template::{extract_placeholders, render, render_value};
use crate::validate::LoadedPowerup;

/// Guards against a plan that eventually calls itself.
pub const MAX_PLAN_DEPTH: usize = MAX_FLOW_DEPTH;

/// A resolved, read-only description of what a powerup would execute.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionPlan {
    pub name: String,
    pub version: String,
    pub description: String,
    pub kind: &'static str,
    pub inputs: BTreeMap<String, String>,
    pub steps: Vec<PlanStep>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// True when at least one command, input or output depends on an earlier step.
    pub dynamic: bool,
}

/// One planned command or child powerup.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanStep {
    pub id: String,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<Vec<String>>,
    /// The original template when the command cannot be rendered statically.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_template: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wasm: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub powerup: Option<String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub inputs: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u64>,
    pub cwd: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry: Option<RetrySpec>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub continue_on_error: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub child: Option<Box<ExecutionPlan>>,
    pub dynamic: bool,
}

impl PlanStep {
    fn command(
        id: impl Into<String>,
        description: impl Into<String>,
        command: RenderedCommand,
        env: BTreeMap<String, String>,
        timeout_seconds: Option<u64>,
        cwd: WorkingDirectory,
        dynamic: bool,
    ) -> Self {
        Self {
            id: id.into(),
            kind: "command",
            description: description.into(),
            command: command.args,
            command_template: command.template,
            wasm: None,
            powerup: None,
            inputs: BTreeMap::new(),
            env,
            when: None,
            needs: None,
            timeout_seconds,
            cwd: cwd_label(cwd),
            retry: None,
            continue_on_error: false,
            child: None,
            dynamic,
        }
    }
}

impl PlanStep {
    fn wasm(
        artifact: impl Into<String>,
        source: &str,
        timeout_seconds: Option<u64>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            id: "run".to_owned(),
            kind: "wasm",
            description: description.into(),
            command: None,
            command_template: None,
            wasm: Some(if source.is_empty() {
                artifact.into()
            } else {
                format!("{} (source: {source})", artifact.into())
            }),
            powerup: None,
            inputs: BTreeMap::new(),
            env: BTreeMap::new(),
            when: None,
            needs: None,
            timeout_seconds,
            cwd: "powerup".to_owned(),
            retry: None,
            continue_on_error: false,
            child: None,
            dynamic: false,
        }
    }
}

/// Builds a static plan for an executable or flow powerup.
pub fn plan_powerup(
    powerup: &LoadedPowerup,
    inputs: InputValues,
    store: Option<&Store>,
) -> Result<ExecutionPlan> {
    plan_powerup_inner(powerup, inputs, store, 0)
}

fn plan_powerup_inner(
    powerup: &LoadedPowerup,
    inputs: InputValues,
    store: Option<&Store>,
    depth: usize,
) -> Result<ExecutionPlan> {
    if depth >= MAX_PLAN_DEPTH {
        return Err(plan_error(format!(
            "powerup `{}` exceeded the maximum plan nesting depth of {MAX_PLAN_DEPTH}",
            powerup.name()
        )));
    }

    let manifest = powerup.manifest();
    let values = resolve_inputs(manifest, &inputs)?;
    let kind = manifest.kind;

    match kind {
        PowerupKind::Skill => Err(plan_error(format!(
            "powerup `{}` is instruction-only; use `powerup show` or an MCP prompt instead of a plan",
            powerup.name()
        ))),
        PowerupKind::Executable => {
            if let Some(wasm) = &manifest.wasm {
                return Ok(ExecutionPlan {
                    name: powerup.name().to_owned(),
                    version: powerup.version().to_owned(),
                    description: powerup.description().to_owned(),
                    kind: kind.as_str(),
                    inputs: values,
                    steps: vec![PlanStep::wasm(
                        wasm.artifact.clone(),
                        &wasm.source,
                        wasm.timeout_seconds,
                        manifest.description.clone(),
                    )],
                    output: None,
                    dynamic: false,
                });
            }
            let run = manifest.run.as_ref().ok_or_else(|| {
                plan_error(format!(
                    "powerup `{}` is executable but has no run.command or wasm.artifact",
                    powerup.name()
                ))
            })?;
            let command = plan_command(&run.command, &values)?;
            let (env, env_dynamic) = plan_map(&run.env, &values)?;
            let dynamic = command.dynamic || env_dynamic;
            let step = PlanStep::command(
                "run",
                manifest.description.clone(),
                command,
                env,
                run.timeout_seconds,
                run.cwd,
                dynamic,
            );
            Ok(ExecutionPlan {
                name: powerup.name().to_owned(),
                version: powerup.version().to_owned(),
                description: powerup.description().to_owned(),
                kind: kind.as_str(),
                inputs: values,
                steps: vec![step],
                output: None,
                dynamic,
            })
        }
        PowerupKind::Flow => {
            let flow = manifest.flow.as_ref().ok_or_else(|| {
                plan_error(format!(
                    "powerup `{}` is a flow but has no flow.steps",
                    powerup.name()
                ))
            })?;
            let mut steps = Vec::with_capacity(flow.steps.len());
            for step in &flow.steps {
                steps.push(plan_step(powerup, step, &values, store, depth + 1)?);
            }
            let (output, output_dynamic) = if flow.output.trim().is_empty() {
                (None, false)
            } else {
                match render_template(&flow.output, &values)? {
                    Rendered::Static(value) => (Some(value), false),
                    Rendered::Dynamic(value) => (Some(value), true),
                }
            };
            let dynamic = steps.iter().any(|step| step.dynamic) || output_dynamic;
            Ok(ExecutionPlan {
                name: powerup.name().to_owned(),
                version: powerup.version().to_owned(),
                description: powerup.description().to_owned(),
                kind: kind.as_str(),
                inputs: values,
                steps,
                output,
                dynamic,
            })
        }
    }
}

fn plan_step(
    flow: &LoadedPowerup,
    step: &FlowStep,
    values: &InputValues,
    store: Option<&Store>,
    depth: usize,
) -> Result<PlanStep> {
    if let Some(target) = &step.powerup {
        let (inputs, inputs_dynamic) = plan_map(&step.inputs, values)?;
        let child = if inputs_dynamic {
            None
        } else {
            let child = resolve_child(flow, target, store)?;
            Some(Box::new(plan_powerup_inner(
                &child,
                inputs.clone(),
                store,
                depth,
            )?))
        };
        let child_dynamic = child.as_ref().is_some_and(|plan| plan.dynamic);
        return Ok(PlanStep {
            id: step.id.clone(),
            kind: "powerup",
            description: step.description.clone(),
            command: None,
            command_template: None,
            wasm: None,
            powerup: Some(target.clone()),
            inputs,
            env: BTreeMap::new(),
            when: step.when.clone(),
            needs: step.needs.clone(),
            timeout_seconds: None,
            cwd: cwd_label(step.cwd),
            retry: step.retry.clone(),
            continue_on_error: step.continue_on_error,
            child,
            dynamic: inputs_dynamic || child_dynamic,
        });
    }

    let template = step.command.as_ref().ok_or_else(|| {
        plan_error(format!(
            "step `{}` must declare either `powerup` or `command`",
            step.id
        ))
    })?;
    let command = plan_command(template, values)?;
    let (env, env_dynamic) = plan_map(&step.env, values)?;
    let dynamic = command.dynamic || env_dynamic;
    Ok(PlanStep {
        id: step.id.clone(),
        kind: "command",
        description: step.description.clone(),
        command: command.args,
        command_template: command.template,
        wasm: None,
        powerup: None,
        inputs: BTreeMap::new(),
        env,
        when: step.when.clone(),
        needs: step.needs.clone(),
        timeout_seconds: step.timeout_seconds,
        cwd: cwd_label(step.cwd),
        retry: step.retry.clone(),
        continue_on_error: step.continue_on_error,
        child: None,
        dynamic,
    })
}

struct RenderedCommand {
    args: Option<Vec<String>>,
    template: Option<String>,
    dynamic: bool,
}

fn plan_command(template: &str, values: &InputValues) -> Result<RenderedCommand> {
    match render_template(template, values)? {
        Rendered::Static(_) => {
            let args = render(template, values).map_err(|error| Error::Template {
                message: error.to_string(),
            })?;
            Ok(RenderedCommand {
                args: Some(args),
                template: None,
                dynamic: false,
            })
        }
        Rendered::Dynamic(_) => Ok(RenderedCommand {
            args: None,
            template: Some(template.to_owned()),
            dynamic: true,
        }),
    }
}

fn plan_map(
    templates: &BTreeMap<String, String>,
    values: &InputValues,
) -> Result<(BTreeMap<String, String>, bool)> {
    let mut rendered = BTreeMap::new();
    let mut dynamic = false;
    for (key, template) in templates {
        match render_template(template, values)? {
            Rendered::Static(value) => {
                rendered.insert(key.clone(), value);
            }
            Rendered::Dynamic(value) => {
                rendered.insert(key.clone(), value);
                dynamic = true;
            }
        }
    }
    Ok((rendered, dynamic))
}

enum Rendered {
    Static(String),
    Dynamic(String),
}

fn render_template(template: &str, values: &InputValues) -> Result<Rendered> {
    let placeholders = extract_placeholders(template).map_err(|error| Error::Template {
        message: error.to_string(),
    })?;
    let dynamic = placeholders
        .iter()
        .any(|name| !values.contains_key(name) && is_step_reference(name));
    if dynamic {
        return Ok(Rendered::Dynamic(template.to_owned()));
    }
    let value = render_value(template, values).map_err(|error| Error::Template {
        message: error.to_string(),
    })?;
    Ok(Rendered::Static(value))
}

fn is_step_reference(name: &str) -> bool {
    name.strip_prefix("steps.")
        .is_some_and(|rest| rest.contains('.'))
}

fn resolve_child(
    flow: &LoadedPowerup,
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
    Err(plan_error(format!(
        "could not find child powerup `{target}` next to `{}`; use a path relative to the flow or run it through the CLI/MCP store",
        flow.root().display()
    )))
}

fn cwd_label(cwd: WorkingDirectory) -> String {
    match cwd {
        WorkingDirectory::Inherit => "inherit".to_owned(),
        WorkingDirectory::Powerup => "powerup".to_owned(),
    }
}

fn plan_error(message: impl Into<String>) -> Error {
    Error::Plan {
        message: message.into(),
    }
}
