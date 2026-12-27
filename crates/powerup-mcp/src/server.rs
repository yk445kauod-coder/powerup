use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Context;
use powerup_core::model::value_to_string;
use powerup_core::{
    Blueprint, BuildOptions, CapabilityRunOptions, CapabilityStore, InputKind, InputSpec,
    InputValues, LoadedPowerup, NewTool, Paths, PowerupDoc, ResumeInput, RunOptions, RunOutcome,
    SkillTool, Store, blueprint_ids, blueprints, build_blueprint, create_tool, discover_tools,
    find_blueprint, plan_powerup, resolve_tool, resume_capability, run_capability, run_flow,
    run_powerup, run_tests_with_store, validate_capability,
};
use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader};

/// Latest MCP revision understood by this server.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

const SUPPORTED_VERSIONS: [&str; 3] = ["2024-11-05", "2025-03-26", "2025-06-18"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;
const INTERNAL_ERROR: i64 = -32603;

/// A JSON-RPC server with access to one powerups environment.
#[derive(Debug, Clone)]
pub struct Server {
    paths: Paths,
}

impl Server {
    pub fn new(paths: Paths) -> Self {
        Self { paths }
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    /// Handles one newline-delimited message and returns an optional response.
    pub async fn handle_line(&self, line: &str) -> Option<Value> {
        let value: Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(error) => {
                return Some(error_response(
                    Value::Null,
                    PARSE_ERROR,
                    format!("parse error: {error}"),
                ));
            }
        };

        if value.is_array() {
            return Some(error_response(
                Value::Null,
                INVALID_REQUEST,
                "batch requests are not supported by the powerup MCP server",
            ));
        }

        let Value::Object(object) = value else {
            return Some(error_response(
                Value::Null,
                INVALID_REQUEST,
                "invalid request: expected a JSON object",
            ));
        };

        let id = object.get("id").cloned();

        if object.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
            return Some(error_response(
                id.unwrap_or(Value::Null),
                INVALID_REQUEST,
                "invalid request: jsonrpc must be \"2.0\"",
            ));
        }

        let Some(method) = object.get("method").and_then(Value::as_str) else {
            return Some(error_response(
                id.unwrap_or(Value::Null),
                INVALID_REQUEST,
                "invalid request: method must be a string",
            ));
        };

        // Notifications have no id and never receive a response.
        let id = id?;

        let params = object.get("params");
        match self.dispatch(method, params).await {
            Ok(result) => Some(success_response(id, result)),
            Err(error) => Some(error_response(id, error.code, error.message)),
        }
    }

    async fn dispatch(
        &self,
        method: &str,
        params: Option<&Value>,
    ) -> std::result::Result<Value, RpcError> {
        match method {
            "initialize" => Ok(initialize_result(params)),
            "ping" => Ok(json!({})),
            "tools/list" => self.tools_list(),
            "tools/call" => self.call_tool(params).await,
            "resources/list" => self.resources_list(),
            "resources/read" => self.resources_read(params),
            "prompts/list" => self.prompts_list(),
            "prompts/get" => self.prompts_get(params),
            "shutdown" => Ok(Value::Null),
            method if method.starts_with("notifications/") => Ok(Value::Null),
            other => Err(RpcError::method_not_found(other)),
        }
    }

    async fn call_tool(&self, params: Option<&Value>) -> std::result::Result<Value, RpcError> {
        let Some(params) = params else {
            return Err(RpcError::invalid_params(
                "tools/call requires a params object",
            ));
        };
        let Some(name) = params.get("name").and_then(Value::as_str) else {
            return Err(RpcError::invalid_params(
                "tools/call requires a string `name`",
            ));
        };
        let arguments = params
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));
        if !arguments.is_object() {
            return Ok(tool_error("`arguments` must be an object"));
        }

        if name == "powerup" {
            return Ok(self.run_tool(&arguments).await);
        }

        self.run_powerup_tool(name, &arguments).await
    }

    fn tools_list(&self) -> std::result::Result<Value, RpcError> {
        let discovery = self.discover()?;
        let mut tools = vec![tool_descriptor()];
        for listed in &discovery.powerups {
            if listed.name() != "powerup" {
                tools.push(powerup_tool_descriptor(&listed.powerup));
                if listed.powerup.manifest().is_skill() {
                    for tool in discover_tools(&listed.powerup).tools {
                        tools.push(skill_tool_descriptor(&listed.powerup, &tool));
                    }
                }
            }
        }
        Ok(json!({ "tools": tools }))
    }

    async fn run_powerup_tool(
        &self,
        name: &str,
        arguments: &Value,
    ) -> std::result::Result<Value, RpcError> {
        if let Some((skill_name, tool_name)) = name.split_once("__") {
            let skill = self.resolve(skill_name).map_err(|message| {
                RpcError::invalid_params(format!("unknown skill `{skill_name}`: {message}"))
            })?;
            let tool = resolve_tool(&skill, tool_name).map_err(|message| {
                RpcError::invalid_params(format!(
                    "unknown tool `{}` in skill `{}`: {message}",
                    tool_name, skill_name
                ))
            })?;
            let origin = Some((skill.name().to_owned(), tool.name().to_owned()));
            let inputs = parse_inputs(Some(arguments)).map_err(RpcError::invalid_params)?;
            let (payload, is_error) = self
                .run_loaded_payload(&tool.powerup, inputs, origin)
                .await
                .map_err(RpcError::invalid_params)?;
            return Ok(tool_result(&payload, is_error));
        }

        let powerup = self.resolve(name).map_err(|message| {
            RpcError::invalid_params(format!("unknown tool `{name}`: {message}"))
        })?;

        if !powerup.manifest().is_executable() {
            return Ok(tool_result(&show_payload(&self.paths, &powerup), false));
        }

        let inputs = parse_inputs(Some(arguments)).map_err(RpcError::invalid_params)?;
        let (payload, is_error) = self
            .run_loaded_payload(&powerup, inputs, None)
            .await
            .map_err(RpcError::invalid_params)?;
        Ok(tool_result(&payload, is_error))
    }

    async fn run_loaded_payload(
        &self,
        powerup: &LoadedPowerup,
        inputs: InputValues,
        origin: Option<(String, String)>,
    ) -> std::result::Result<(Value, bool), String> {
        if powerup.manifest().is_flow() {
            let store = Store::new(self.paths.clone());
            return match run_flow(powerup, RunOptions::captured(inputs), Some(&store)).await {
                Ok(outcome) => {
                    let success = outcome.success;
                    let mut payload = flow_payload(powerup, &outcome);
                    add_tool_origin(&mut payload, origin);
                    Ok((payload, !success))
                }
                Err(error) => Err(error.to_string()),
            };
        }
        match run_powerup(powerup, RunOptions::captured(inputs)).await {
            Ok(outcome) => {
                let mut payload = run_payload(powerup, outcome);
                add_tool_origin(&mut payload, origin);
                Ok((payload, false))
            }
            Err(error) => Err(error.to_string()),
        }
    }

    fn resources_list(&self) -> std::result::Result<Value, RpcError> {
        let discovery = self.discover()?;
        let resources = discovery
            .powerups
            .iter()
            .map(|listed| {
                json!({
                    "uri": format!("powerup://{}/POWERUP.md", listed.name()),
                    "name": listed.name(),
                    "title": listed.name(),
                    "description": listed.description(),
                    "mimeType": "text/markdown",
                })
            })
            .collect::<Vec<_>>();
        Ok(json!({ "resources": resources }))
    }

    fn resources_read(&self, params: Option<&Value>) -> std::result::Result<Value, RpcError> {
        let Some(params) = params else {
            return Err(RpcError::invalid_params(
                "resources/read requires a params object",
            ));
        };
        let Some(uri) = params.get("uri").and_then(Value::as_str) else {
            return Err(RpcError::invalid_params(
                "resources/read requires a string `uri`",
            ));
        };
        let Some(name) = uri
            .strip_prefix("powerup://")
            .and_then(|rest| rest.strip_suffix("/POWERUP.md"))
            .filter(|name| !name.is_empty() && !name.contains('/'))
        else {
            return Err(RpcError::invalid_params(format!(
                "unsupported resource uri `{uri}`; use powerup://<name>/POWERUP.md"
            )));
        };
        let powerup = self.resolve(name).map_err(RpcError::invalid_params)?;
        Ok(json!({
            "contents": [{
                "uri": uri,
                "mimeType": "text/markdown",
                "text": powerup.doc(),
            }]
        }))
    }

    fn prompts_list(&self) -> std::result::Result<Value, RpcError> {
        let discovery = self.discover()?;
        let prompts = discovery
            .powerups
            .iter()
            .map(|listed| {
                json!({
                    "name": listed.name(),
                    "title": listed.name(),
                    "description": listed.description(),
                    "arguments": [{
                        "name": "task",
                        "description": "The concrete task the agent should complete with this powerup.",
                        "required": false
                    }]
                })
            })
            .collect::<Vec<_>>();
        Ok(json!({ "prompts": prompts }))
    }

    fn prompts_get(&self, params: Option<&Value>) -> std::result::Result<Value, RpcError> {
        let Some(params) = params else {
            return Err(RpcError::invalid_params(
                "prompts/get requires a params object",
            ));
        };
        let Some(name) = params.get("name").and_then(Value::as_str) else {
            return Err(RpcError::invalid_params(
                "prompts/get requires a string `name`",
            ));
        };
        let powerup = self.resolve(name).map_err(RpcError::invalid_params)?;
        let task = params
            .get("arguments")
            .and_then(|arguments| arguments.get("task"))
            .and_then(Value::as_str)
            .unwrap_or("");

        let parsed = PowerupDoc::parse(powerup.doc()).map_err(|error| RpcError {
            code: INTERNAL_ERROR,
            message: format!("could not parse POWERUP.md: {error}"),
        })?;
        let mut text = format!(
            "# {}\n\n{}\n\n{}",
            powerup.name(),
            powerup.description(),
            parsed.body()
        );
        if powerup.manifest().is_skill() {
            text.push_str(&skill_tools_prompt(&powerup));
        }
        if !task.trim().is_empty() {
            text.push_str(&format!("\n\n## Task\n\n{}", task.trim()));
        }

        Ok(json!({
            "description": powerup.description(),
            "messages": [{
                "role": "user",
                "content": { "type": "text", "text": text }
            }]
        }))
    }

    fn discover(&self) -> std::result::Result<powerup_core::Discovery, RpcError> {
        Store::new(self.paths.clone())
            .discover()
            .map_err(|error| RpcError {
                code: INTERNAL_ERROR,
                message: error.to_string(),
            })
    }

    async fn run_tool(&self, arguments: &Value) -> Value {
        match self.tool_payload(arguments).await {
            Ok((payload, is_error)) => tool_result(&payload, is_error),
            Err(message) => tool_error(&message),
        }
    }

    async fn tool_payload(&self, arguments: &Value) -> std::result::Result<(Value, bool), String> {
        let Some(action) = arguments.get("action").and_then(Value::as_str) else {
            return Err(
                "missing `action`; use list, show, plan, run, test, validate, verify, list-tools, show-tool, run-tool, create-tool, list-blueprints, show-blueprint, create-blueprint, list-capabilities, show-capability, validate-capability, run-capability or resume-capability".to_owned(),
            );
        };

        match action {
            "list-blueprints" => {
                let category = arguments.get("category").and_then(Value::as_str);
                let tag = arguments.get("tag").and_then(Value::as_str);
                let level = arguments.get("level").and_then(Value::as_str);
                let selected = blueprints()
                    .iter()
                    .filter(|blueprint| {
                        category.is_none_or(|category| {
                            blueprint.category.eq_ignore_ascii_case(category.trim())
                        })
                    })
                    .filter(|blueprint| tag.is_none_or(|tag| blueprint.has_tag(tag.trim())))
                    .filter(|blueprint| level.is_none_or(|level| blueprint.level.as_str() == level))
                    .collect::<Vec<_>>();
                Ok((
                    json!({
                        "count": selected.len(),
                        "blueprints": selected.iter().map(|blueprint| blueprint_summary(blueprint)).collect::<Vec<_>>(),
                    }),
                    false,
                ))
            }
            "show-blueprint" => {
                let id = required_argument(arguments, "blueprint", "show-blueprint")?;
                let blueprint = find_blueprint(id).ok_or_else(|| {
                    format!(
                        "unknown blueprint `{id}`; available: {}",
                        blueprint_ids().join(", ")
                    )
                })?;
                Ok((blueprint_payload(blueprint), false))
            }
            "create-blueprint" => {
                let id = required_argument(arguments, "blueprint", "create-blueprint")?;
                let name = required_argument(arguments, "name", "create-blueprint")?;
                let blueprint = find_blueprint(id).ok_or_else(|| {
                    format!(
                        "unknown blueprint `{id}`; available: {}",
                        blueprint_ids().join(", ")
                    )
                })?;
                let output = arguments
                    .get("output")
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                    .map(PathBuf::from)
                    .unwrap_or_else(|| self.paths.project_dir().to_path_buf());
                let vars = parse_blueprint_vars(arguments.get("set"))?;
                let options = BuildOptions {
                    output,
                    force: arguments
                        .get("force")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    description: arguments
                        .get("description")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned),
                    author: arguments
                        .get("author")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned),
                    category: arguments
                        .get("category")
                        .and_then(Value::as_str)
                        .map(ToOwned::to_owned),
                    vars,
                };
                let report = build_blueprint(blueprint, name, &options)
                    .map_err(|error| error.to_string())?;
                Ok((blueprint_report_payload(&report), false))
            }
            "list-tools" => {
                let skill = self.resolve(required_argument(arguments, "skill", "list-tools")?)?;
                if !skill.manifest().is_skill() {
                    return Err(format!(
                        "`{}` is a {} powerup, not a skill; internal tools need `kind: skill`",
                        skill.name(),
                        skill.manifest().kind
                    ));
                }
                let discovery = discover_tools(&skill);
                Ok((
                    json!({
                        "skill": skill.name(),
                        "count": discovery.tools.len(),
                        "tools": discovery.tools.iter().map(tool_summary).collect::<Vec<_>>(),
                        "problems": discovery.problems.iter().map(|problem| json!({
                            "path": problem.path.display().to_string(),
                            "error": problem.error.to_string(),
                        })).collect::<Vec<_>>(),
                    }),
                    false,
                ))
            }
            "show-tool" => {
                let skill = self.resolve(required_argument(arguments, "skill", "show-tool")?)?;
                let tool_name = required_argument(arguments, "tool", "show-tool")?;
                let tool = resolve_tool(&skill, tool_name).map_err(|error| error.to_string())?;
                let mut payload = tool_summary(&tool);
                if let Value::Object(object) = &mut payload {
                    object.insert(
                        "doc".to_owned(),
                        Value::String(tool.powerup.doc().to_owned()),
                    );
                }
                Ok((payload, false))
            }
            "run-tool" => {
                let skill = self.resolve(required_argument(arguments, "skill", "run-tool")?)?;
                let tool_name = required_argument(arguments, "tool", "run-tool")?;
                let tool = resolve_tool(&skill, tool_name).map_err(|error| error.to_string())?;
                let inputs = parse_inputs(arguments.get("inputs"))?;
                let origin = Some((skill.name().to_owned(), tool.name().to_owned()));
                self.run_loaded_payload(&tool.powerup, inputs, origin).await
            }
            "create-tool" => {
                let skill = self.resolve(required_argument(arguments, "skill", "create-tool")?)?;
                let name = required_argument(arguments, "tool", "create-tool")?;
                let command = required_argument(arguments, "command", "create-tool")?;
                let description = arguments
                    .get("description")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let inputs = parse_tool_inputs(arguments.get("toolInputs"))?;
                let force = arguments
                    .get("force")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let tool = create_tool(
                    &skill,
                    &NewTool {
                        name: name.to_owned(),
                        description: description.to_owned(),
                        command: command.to_owned(),
                        inputs,
                    },
                    force,
                )
                .map_err(|error| error.to_string())?;
                Ok((tool_summary(&tool), false))
            }
            "list" => {
                let discovery = Store::new(self.paths.clone())
                    .discover()
                    .map_err(|error| error.to_string())?;
                let powerups = discovery
                    .powerups
                    .iter()
                    .map(|listed| {
                        json!({
                            "name": listed.name(),
                            "version": listed.version(),
                            "description": listed.description(),
                            "category": listed.powerup.category(),
                            "scope": listed.scope.label(),
                            "path": listed.path().display().to_string(),
                            "tags": listed.powerup.tags(),
                        })
                    })
                    .collect::<Vec<_>>();
                let problems = discovery
                    .problems
                    .iter()
                    .map(|problem| {
                        json!({
                            "path": problem.path.display().to_string(),
                            "scope": problem.scope.label(),
                            "error": problem.error.to_string(),
                        })
                    })
                    .collect::<Vec<_>>();

                Ok((
                    json!({
                        "cwd": self.paths.project_dir().display().to_string(),
                        "powerups": powerups,
                        "problems": problems,
                    }),
                    false,
                ))
            }
            "show" => {
                let powerup = self.resolve(required_name(arguments, "show")?)?;
                Ok((show_payload(&self.paths, &powerup), false))
            }
            "plan" => {
                let powerup = self.resolve(required_name(arguments, "plan")?)?;
                let inputs = parse_inputs(arguments.get("inputs"))?;
                let store = Store::new(self.paths.clone());
                let plan = plan_powerup(&powerup, inputs, Some(&store))
                    .map_err(|error| error.to_string())?;
                Ok((
                    serde_json::to_value(plan).map_err(|error| error.to_string())?,
                    false,
                ))
            }
            "run" => {
                let powerup = self.resolve(required_name(arguments, "run")?)?;
                let inputs = parse_inputs(arguments.get("inputs"))?;
                if powerup.manifest().is_flow() {
                    let store = Store::new(self.paths.clone());
                    let outcome = run_flow(&powerup, RunOptions::captured(inputs), Some(&store))
                        .await
                        .map_err(|error| error.to_string())?;
                    let success = outcome.success;
                    return Ok((flow_payload(&powerup, &outcome), !success));
                }
                let outcome = run_powerup(&powerup, RunOptions::captured(inputs))
                    .await
                    .map_err(|error| error.to_string())?;
                let success = outcome.success();
                Ok((run_payload(&powerup, outcome), !success))
            }
            "test" => {
                let powerup = self.resolve(required_name(arguments, "test")?)?;
                let store = Store::new(self.paths.clone());
                let results = run_tests_with_store(&powerup, Some(&store))
                    .await
                    .map_err(|error| error.to_string())?;
                let passed = results.iter().filter(|result| result.passed).count();
                let failed = results.len() - passed;
                Ok((
                    json!({
                        "name": powerup.name(),
                        "version": powerup.version(),
                        "total": results.len(),
                        "passed": passed,
                        "failed": failed,
                        "tests": results.iter().map(|result| json!({
                            "name": result.name,
                            "path": result.path.display().to_string(),
                            "passed": result.passed,
                            "exitCode": result.exit_code,
                            "failures": result.failures,
                            "stdout": result.stdout,
                            "stderr": result.stderr,
                        })).collect::<Vec<_>>(),
                    }),
                    failed > 0,
                ))
            }
            "validate" => {
                let target = required_name(arguments, "validate")?;
                let report = powerup_core::validate_path(Path::new(target))
                    .map_err(|error| error.to_string())?;
                let valid = report.is_valid();
                Ok((validation_payload(&report), !valid))
            }
            "verify" => {
                let target = required_name(arguments, "verify")?;
                let expected = arguments.get("checksum").and_then(Value::as_str);
                let outcome = powerup_core::pack::verify(Path::new(target), expected)
                    .map_err(|error| error.to_string())?;
                Ok((verify_payload(&outcome), false))
            }
            "list-capabilities" => {
                let store = CapabilityStore::new(self.paths.clone());
                let domain = arguments.get("domain").and_then(Value::as_str);
                let discovery = store.discover().map_err(|error| error.to_string())?;
                let capabilities = discovery
                    .capabilities
                    .iter()
                    .filter(|capability| {
                        domain.is_none_or(|domain| capability.manifest().domain.as_str() == domain)
                    })
                    .map(|capability| {
                        json!({
                            "id": capability.id(),
                            "version": capability.manifest().version,
                            "domain": capability.manifest().domain.as_str(),
                            "title": capability.manifest().title,
                            "maturity": capability.manifest().maturity.as_str(),
                            "root": capability.root(),
                        })
                    })
                    .collect::<Vec<_>>();
                let problems = discovery
                    .problems
                    .iter()
                    .map(
                        |problem| json!({"path": problem.path, "error": problem.error.to_string()}),
                    )
                    .collect::<Vec<_>>();
                Ok((
                    json!({
                        "count": capabilities.len(),
                        "capabilities": capabilities,
                        "problems": problems,
                    }),
                    false,
                ))
            }
            "show-capability" => {
                let name = required_argument(arguments, "capability", "show-capability")?;
                let capability = CapabilityStore::new(self.paths.clone())
                    .resolve(name)
                    .map_err(|error| error.to_string())?;
                Ok((
                    json!({
                        "manifest": capability.manifest(),
                        "doc": capability.doc(),
                        "root": capability.root(),
                    }),
                    false,
                ))
            }
            "validate-capability" => {
                let name = required_argument(arguments, "capability", "validate-capability")?;
                let capability = CapabilityStore::new(self.paths.clone())
                    .resolve(name)
                    .map_err(|error| error.to_string())?;
                let report =
                    validate_capability(capability.root()).map_err(|error| error.to_string())?;
                let valid = report.is_valid();
                Ok((validation_payload(&report), !valid))
            }
            "run-capability" => {
                let name = required_argument(arguments, "name", "run-capability")?;
                let capability = CapabilityStore::new(self.paths.clone())
                    .resolve(name)
                    .map_err(|error| error.to_string())?;
                let inputs =
                    parse_inputs(arguments.get("inputs")).map_err(|error| error.to_string())?;
                let workspace = arguments
                    .get("workspace")
                    .and_then(Value::as_str)
                    .map(PathBuf::from)
                    .unwrap_or_else(|| self.paths.project_dir().to_path_buf());
                let isolate = !arguments
                    .get("inPlace")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let outcome = run_capability(
                    &capability,
                    CapabilityRunOptions {
                        inputs,
                        workspace,
                        isolate,
                    },
                )
                .await
                .map_err(|error| error.to_string())?;
                let failed = outcome.state.status == powerup_core::RunStatus::Failed;
                Ok((capability_outcome_payload(&outcome), failed))
            }
            "resume-capability" => {
                let run = required_argument(arguments, "run", "resume-capability")?;
                let artifacts = arguments
                    .get("artifacts")
                    .and_then(Value::as_str)
                    .map(PathBuf::from);
                let answer = arguments
                    .get("answer")
                    .and_then(Value::as_str)
                    .map(PathBuf::from);
                let retry = arguments
                    .get("retry")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let outcome = resume_capability(
                    Path::new(run),
                    ResumeInput {
                        artifacts,
                        answers: answer,
                        retry,
                    },
                )
                .await
                .map_err(|error| error.to_string())?;
                let failed = outcome.state.status == powerup_core::RunStatus::Failed;
                Ok((capability_outcome_payload(&outcome), failed))
            }
            other => Err(format!(
                "unknown action `{other}`; use list, show, plan, run, test, validate, verify, list-tools, show-tool, run-tool, create-tool, list-blueprints, show-blueprint, create-blueprint, list-capabilities, show-capability, validate-capability, run-capability or resume-capability"
            )),
        }
    }

    fn resolve(&self, name: &str) -> std::result::Result<LoadedPowerup, String> {
        Store::new(self.paths.clone())
            .resolve(name)
            .map_err(|error| error.to_string())
    }
}

/// Serves MCP messages until EOF.
pub async fn serve<R, W>(reader: R, mut writer: W, server: Server) -> anyhow::Result<()>
where
    R: AsyncBufRead + Unpin,
    W: AsyncWrite + Unpin,
{
    let mut lines = reader.lines();
    while let Some(line) = lines
        .next_line()
        .await
        .context("could not read an MCP message from stdin")?
    {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        tracing::debug!(message = line, "mcp request");
        if let Some(response) = server.handle_line(line).await {
            let encoded =
                serde_json::to_string(&response).context("could not encode an MCP response")?;
            tracing::debug!(message = encoded, "mcp response");
            writer
                .write_all(encoded.as_bytes())
                .await
                .context("could not write to stdout")?;
            writer
                .write_all(b"\n")
                .await
                .context("could not write to stdout")?;
            writer.flush().await.context("could not flush stdout")?;
        }
    }
    Ok(())
}

/// Runs the MCP server on stdin/stdout, as `powerup mcp` expects.
pub async fn serve_stdio() -> anyhow::Result<()> {
    let paths = Paths::discover().context("could not determine where powerups live")?;
    tracing::debug!(
        base = %paths.base_dir().display(),
        project = %paths.project_dir().display(),
        "starting powerup MCP server"
    );
    let server = Server::new(paths);
    serve(
        BufReader::new(tokio::io::stdin()),
        tokio::io::stdout(),
        server,
    )
    .await
}

#[derive(Debug)]
struct RpcError {
    code: i64,
    message: String,
}

impl RpcError {
    fn invalid_params(message: impl Into<String>) -> Self {
        Self {
            code: INVALID_PARAMS,
            message: message.into(),
        }
    }

    fn method_not_found(method: &str) -> Self {
        Self {
            code: METHOD_NOT_FOUND,
            message: format!("method not found: {method}"),
        }
    }
}

fn success_response(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn error_response(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message.into() },
    })
}

fn initialize_result(params: Option<&Value>) -> Value {
    let requested = params
        .and_then(|params| params.get("protocolVersion"))
        .and_then(Value::as_str)
        .unwrap_or(PROTOCOL_VERSION);
    let protocol_version = if SUPPORTED_VERSIONS.contains(&requested) {
        requested
    } else {
        PROTOCOL_VERSION
    };

    json!({
        "protocolVersion": protocol_version,
        "capabilities": {
            "tools": { "listChanged": false },
            "resources": { "subscribe": false, "listChanged": false },
            "prompts": { "listChanged": false }
        },
        "serverInfo": {
            "name": "powerup",
            "title": "Powerup",
            "version": env!("CARGO_PKG_VERSION"),
        },
        "instructions": "Every powerup is exposed as its own tool; executable powerups run, flows return ordered step results and a final output, and skill powerups return their instructions plus any internal tools under tools/. Skill tools are exposed as `<skill>__<tool>` and can also be listed with `list-tools`, run with `run-tool`, and authored with `create-tool`. Use `powerup` with action `list`, `show`, `plan`, `run`, `test`, `validate` or `verify` to manage the catalog, and `list-capabilities`, `show-capability`, `validate-capability`, `run-capability` or `resume-capability` for the capability runtime. Read POWERUP.md through resources and load interactive skills through prompts."
    })
}

fn tool_descriptor() -> Value {
    json!({
        "name": "powerup",
        "title": "Powerup",
        "description": "List, inspect, plan, validate, test, verify or run a reusable powerup, scaffold a deep project from a blueprint, or run the capability runtime. Actions: `list` (discover powerups), `show` (return manifest, inputs, flow steps, POWERUP.md and skill tools), `plan` (render what would run), `run` (execute a powerup), `test` (run declarative tests), `validate` (check a directory or manifest), `verify` (check a pack), `list-tools` (list internal tools for a skill), `show-tool` (return one tool's manifest, inputs and full documentation), `run-tool` (run an internal tool immediately), `create-tool` (author a new command tool inside a skill), `list-blueprints` (browse deep templates), `show-blueprint` (inspect a template's inputs and files), `create-blueprint` (render a skill or suite, validate it, and write it to disk), `list-capabilities` (discover capabilities), `show-capability` (return a capability manifest and CAPABILITY.md), `validate-capability` (validate a capability directory), `run-capability` (run a capability in an isolated worktree), and `resume-capability` (attach artifacts or answers to a paused run).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list", "show", "plan", "run", "test", "validate", "verify", "list-tools", "show-tool", "run-tool", "create-tool", "list-blueprints", "show-blueprint", "create-blueprint", "list-capabilities", "show-capability", "validate-capability", "run-capability", "resume-capability"],
                    "description": "What to do with the powerup catalog."
                },
                "name": {
                    "type": "string",
                    "description": "Powerup name or path for show, plan, run, test, validate and verify; generated name for create-blueprint."
                },
                "skill": {
                    "type": "string",
                    "description": "Skill name or path for list-tools, show-tool, run-tool and create-tool."
                },
                "tool": {
                    "type": "string",
                    "description": "Internal tool name for show-tool, run-tool and create-tool."
                },
                "command": {
                    "type": "string",
                    "description": "Command template for create-tool. It can use {{input_name}} placeholders declared in toolInputs."
                },
                "blueprint": {
                    "type": "string",
                    "description": "Blueprint id for show-blueprint and create-blueprint, for example research-desk or release-conductor."
                },
                "output": {
                    "type": "string",
                    "description": "Parent directory for create-blueprint; defaults to the current project."
                },
                "set": {
                    "type": "object",
                    "description": "Blueprint input values for create-blueprint, for example {\"depth\":\"exhaustive\"}.",
                    "additionalProperties": {
                        "type": ["string", "number", "boolean", "null"]
                    }
                },
                "level": {
                    "type": "string",
                    "enum": ["starter", "advanced", "expert"],
                    "description": "Optional level filter for list-blueprints."
                },
                "tag": {
                    "type": "string",
                    "description": "Optional tag filter for list-blueprints."
                },
                "description": {
                    "type": "string",
                    "description": "Description for a tool created by create-tool, or a generated description for create-blueprint."
                },
                "author": {
                    "type": "string",
                    "description": "Author for a project created by create-blueprint."
                },
                "category": {
                    "type": "string",
                    "description": "Category filter for list-blueprints, or generated category for create-blueprint."
                },
                "toolInputs": {
                    "type": "array",
                    "description": "Input declarations for create-tool.",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": { "type": "string" },
                            "type": { "type": "string", "enum": ["string", "integer", "number", "boolean", "path"] },
                            "required": { "type": "boolean" },
                            "description": { "type": "string" },
                            "default": {},
                            "choices": { "type": "array" }
                        },
                        "required": ["name"],
                        "additionalProperties": false
                    }
                },
                "force": {
                    "type": "boolean",
                    "description": "Replace an existing tool or generated directory when using create-tool or create-blueprint."
                },
                "checksum": {
                    "type": "string",
                    "description": "Optional expected SHA-256 for the verify action."
                },
                "inputs": {
                    "type": "object",
                    "description": "Input values for plan, run and run-capability, keyed by declared input name. String, number and boolean values are accepted.",
                    "additionalProperties": {
                        "type": ["string", "number", "boolean", "null"]
                    }
                },
                "capability": {
                    "type": "string",
                    "description": "Capability id or path for show-capability and validate-capability."
                },
                "domain": {
                    "type": "string",
                    "description": "Optional domain filter for list-capabilities."
                },
                "run": {
                    "type": "string",
                    "description": "Run directory returned by run-capability, for resume-capability."
                },
                "artifacts": {
                    "type": "string",
                    "description": "Directory of agent artifacts for an awaiting-agent resume."
                },
                "answer": {
                    "type": "string",
                    "description": "JSON file of human answers for an awaiting-human resume."
                },
                "retry": {
                    "type": "boolean",
                    "description": "Re-run a failed capability step before resuming."
                },
                "workspace": {
                    "type": "string",
                    "description": "Git workspace for run-capability; defaults to the current project."
                },
                "inPlace": {
                    "type": "boolean",
                    "description": "Run in the workspace instead of an isolated worktree."
                }
            },
            "required": ["action"],
            "additionalProperties": false
        },
        "annotations": {
            "readOnlyHint": false,
            "destructiveHint": true,
            "openWorldHint": true
        }
    })
}

fn skill_tool_descriptor(skill: &LoadedPowerup, tool: &SkillTool) -> Value {
    powerup_tool_descriptor_named(
        &tool.powerup,
        tool.call_name(),
        format!("{} / {}", skill.name(), tool.name()),
    )
}

fn powerup_tool_descriptor(powerup: &LoadedPowerup) -> Value {
    powerup_tool_descriptor_named(
        powerup,
        powerup.name().to_owned(),
        powerup.name().to_owned(),
    )
}

fn powerup_tool_descriptor_named(powerup: &LoadedPowerup, name: String, title: String) -> Value {
    let mut properties = serde_json::Map::new();
    let mut required = Vec::new();

    for input in powerup.inputs() {
        let mut property = serde_json::Map::new();
        property.insert("type".to_owned(), json!(input_kind_schema(input.kind)));
        if !input.description.is_empty() {
            property.insert("description".to_owned(), json!(&input.description));
        }
        if let Some(default) = input.default_string().ok().flatten() {
            property.insert("default".to_owned(), default_json(input.kind, &default));
        }
        if !input.choices.is_empty() {
            let choices = input
                .choices
                .iter()
                .filter_map(|choice| value_to_string(input.kind, choice).ok())
                .map(|choice| default_json(input.kind, &choice))
                .collect::<Vec<_>>();
            property.insert("enum".to_owned(), Value::Array(choices));
        }
        properties.insert(input.name.clone(), Value::Object(property));
        if input.required {
            required.push(Value::String(input.name.clone()));
        }
    }

    let executable = powerup.manifest().is_executable();
    let mut annotations = serde_json::Map::new();
    annotations.insert("readOnlyHint".to_owned(), json!(!executable));
    annotations.insert("destructiveHint".to_owned(), json!(executable));
    annotations.insert("openWorldHint".to_owned(), json!(executable));

    json!({
        "name": name,
        "title": title,
        "description": powerup.description(),
        "inputSchema": {
            "type": "object",
            "properties": Value::Object(properties),
            "required": required,
            "additionalProperties": false
        },
        "annotations": Value::Object(annotations)
    })
}

fn input_kind_schema(kind: InputKind) -> &'static str {
    match kind {
        InputKind::String => "string",
        InputKind::Integer => "integer",
        InputKind::Number => "number",
        InputKind::Boolean => "boolean",
        InputKind::Path => "string",
    }
}

fn default_json(kind: InputKind, text: &str) -> Value {
    match kind {
        InputKind::Integer => text
            .parse::<i64>()
            .map_or_else(|_| json!(text), |value| json!(value)),
        InputKind::Number => text
            .parse::<f64>()
            .map_or_else(|_| json!(text), |value| json!(value)),
        InputKind::Boolean => json!(text == "true"),
        InputKind::String | InputKind::Path => json!(text),
    }
}

fn capability_outcome_payload(outcome: &powerup_core::CapabilityOutcome) -> Value {
    json!({
        "runId": outcome.state.run_id,
        "status": outcome.state.status,
        "runDir": outcome.paths.run_dir,
        "worktree": outcome.paths.worktree,
        "evidencePath": outcome.evidence_path,
        "patchPath": outcome.paths.patch_path,
        "steps": outcome.state.steps.iter().map(|step| json!({
            "id": step.id,
            "status": step.status,
            "exitCode": step.exit_code,
            "stdout": step.stdout,
            "stderr": step.stderr,
            "error": step.error,
        })).collect::<Vec<_>>(),
    })
}

fn flow_payload(powerup: &LoadedPowerup, outcome: &powerup_core::FlowOutcome) -> Value {
    json!({
        "name": powerup.name(),
        "version": powerup.version(),
        "kind": "flow",
        "success": outcome.success,
        "exitCode": outcome.exit_code(),
        "output": outcome.output,
        "steps": outcome.steps.iter().map(|step| json!({
            "id": step.id,
            "kind": step.kind,
            "description": step.description,
            "command": step.command,
            "success": step.success,
            "skipped": step.skipped,
            "attempts": step.attempts,
            "exitCode": step.exit_code,
            "stdout": step.stdout,
            "stderr": step.stderr,
            "error": step.error,
        })).collect::<Vec<_>>(),
    })
}

fn run_payload(powerup: &LoadedPowerup, outcome: RunOutcome) -> Value {
    let success = outcome.success();
    json!({
        "name": powerup.name(),
        "version": powerup.version(),
        "command": outcome.command,
        "success": success,
        "exitCode": outcome.exit_code(),
        "signal": outcome.signal(),
        "stdout": outcome.stdout,
        "stderr": outcome.stderr,
    })
}

fn validation_payload(report: &powerup_core::ValidationReport) -> Value {
    let issues = report
        .issues
        .iter()
        .map(|issue| {
            json!({
                "severity": match issue.severity {
                    powerup_core::Severity::Error => "error",
                    powerup_core::Severity::Warning => "warning",
                },
                "message": issue.message,
                "file": issue.file.as_ref().map(|file| file.display().to_string()),
                "line": issue.line,
                "column": issue.column,
            })
        })
        .collect::<Vec<_>>();
    json!({
        "valid": report.is_valid(),
        "root": report.root.display().to_string(),
        "manifestPath": report.manifest_path.display().to_string(),
        "docPath": report.doc_path.display().to_string(),
        "errors": report.error_count(),
        "warnings": report.warning_count(),
        "issues": issues,
    })
}

fn verify_payload(outcome: &powerup_core::pack::VerifyOutcome) -> Value {
    json!({
        "path": outcome.path.display().to_string(),
        "checksum": outcome.checksum,
        "checksumPath": outcome.checksum_path.as_ref().map(|path| path.display().to_string()),
        "verified": true,
    })
}

fn required_name<'a>(arguments: &'a Value, action: &str) -> std::result::Result<&'a str, String> {
    arguments
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())
        .ok_or_else(|| format!("action `{action}` requires a non-empty `name`"))
}

fn required_argument<'a>(
    arguments: &'a Value,
    key: &str,
    action: &str,
) -> std::result::Result<&'a str, String> {
    arguments
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("action `{action}` requires a non-empty `{key}`"))
}

fn parse_tool_inputs(value: Option<&Value>) -> std::result::Result<Vec<InputSpec>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    if value.is_null() {
        return Ok(Vec::new());
    }
    if !value.is_array() {
        return Err("`toolInputs` must be an array of input declarations".to_owned());
    }
    serde_json::from_value(value.clone())
        .map_err(|error| format!("invalid `toolInputs` declaration: {error}"))
}

fn parse_blueprint_vars(
    value: Option<&Value>,
) -> std::result::Result<BTreeMap<String, String>, String> {
    let Some(value) = value else {
        return Ok(BTreeMap::new());
    };
    if value.is_null() {
        return Ok(BTreeMap::new());
    }
    let Some(object) = value.as_object() else {
        return Err("`set` must be an object of blueprint values".to_owned());
    };
    let mut vars = BTreeMap::new();
    for (key, value) in object {
        let text = match value {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            Value::Bool(value) => value.to_string(),
            Value::Null => String::new(),
            _ => {
                return Err(format!(
                    "blueprint value `{key}` must be a string, number, boolean or null"
                ));
            }
        };
        vars.insert(key.clone(), text);
    }
    Ok(vars)
}

fn blueprint_summary(blueprint: &Blueprint) -> Value {
    json!({
        "id": blueprint.id,
        "title": blueprint.title,
        "tagline": blueprint.tagline,
        "category": blueprint.category,
        "tags": blueprint.tags,
        "level": blueprint.level.as_str(),
        "shape": blueprint.shape.as_str(),
        "files": blueprint.files.len(),
        "inputs": blueprint.inputs.len(),
    })
}

fn blueprint_payload(blueprint: &Blueprint) -> Value {
    let mut payload = blueprint_summary(blueprint);
    if let Value::Object(object) = &mut payload {
        object.insert(
            "description".to_owned(),
            Value::String(blueprint.description.to_owned()),
        );
        object.insert(
            "defaultDescription".to_owned(),
            Value::String(blueprint.default_description.to_owned()),
        );
        object.insert(
            "inputs".to_owned(),
            Value::Array(
                blueprint
                    .inputs
                    .iter()
                    .map(|input| {
                        json!({
                            "name": input.name,
                            "label": input.label,
                            "description": input.description,
                            "default": input.default,
                            "choices": input.choices,
                        })
                    })
                    .collect(),
            ),
        );
        object.insert(
            "fileList".to_owned(),
            Value::Array(
                blueprint
                    .files
                    .iter()
                    .map(|file| Value::String(file.path.to_owned()))
                    .collect(),
            ),
        );
        object.insert(
            "next".to_owned(),
            Value::Array(
                blueprint
                    .next
                    .iter()
                    .map(|step| Value::String((*step).to_owned()))
                    .collect(),
            ),
        );
    }
    payload
}

fn blueprint_report_payload(report: &powerup_core::BlueprintReport) -> Value {
    json!({
        "blueprint": report.blueprint,
        "name": report.name,
        "title": report.title,
        "path": report.path.display().to_string(),
        "shape": report.shape.as_str(),
        "files": report.files,
        "powerups": report.powerups,
        "warnings": report.warnings,
        "next": report.next,
    })
}

fn input_summary(input: &InputSpec) -> Value {
    json!({
        "name": &input.name,
        "type": input.kind.as_str(),
        "required": input.required,
        "default": input.default_string().ok().flatten(),
        "choices": input.choices.iter().filter_map(|choice| {
            powerup_core::model::value_to_string(input.kind, choice).ok()
        }).collect::<Vec<_>>(),
        "description": &input.description,
    })
}

fn tool_summary(tool: &SkillTool) -> Value {
    json!({
        "skill": &tool.skill,
        "name": tool.name(),
        "call": tool.call_name(),
        "description": tool.powerup.description(),
        "kind": tool.powerup.manifest().kind.as_str(),
        "command": tool.powerup.manifest().run_command(),
        "inputs": tool.powerup.inputs().iter().map(input_summary).collect::<Vec<_>>(),
        "path": tool.powerup.root().display().to_string(),
        "manifestPath": tool.powerup.manifest_path().display().to_string(),
        "docPath": tool.powerup.doc_path().display().to_string(),
    })
}

fn skill_tools_prompt(skill: &LoadedPowerup) -> String {
    let discovery = discover_tools(skill);
    let mut text = String::from("\n\n## Internal tools\n\n");
    if discovery.tools.is_empty() {
        text.push_str(
            "This skill has no internal tools yet. Author one with the `powerup` tool action \
             `create-tool`, passing `skill`, `tool`, `description`, `command`, and optional \
             `toolInputs`. Then call it with `powerup` action `run-tool` or by its namespaced MCP name.",
        );
    } else {
        text.push_str(
            "This skill ships executable tools. Call them by their namespaced MCP name, or use the \
             `powerup` tool action `run-tool`. Read each JSON result before continuing.\n\n",
        );
        for tool in &discovery.tools {
            text.push_str(&format!(
                "- `{}` — {}\n",
                tool.call_name(),
                tool.powerup.description()
            ));
            if !tool.powerup.inputs().is_empty() {
                let inputs = tool
                    .powerup
                    .inputs()
                    .iter()
                    .map(|input| {
                        format!(
                            "`{}` ({}{})",
                            input.name,
                            input.kind,
                            if input.required { ", required" } else { "" }
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                text.push_str(&format!("  inputs: {inputs}\n"));
            }
        }
    }
    if !discovery.problems.is_empty() {
        text.push_str("\nSome tools could not be loaded:\n");
        for problem in &discovery.problems {
            text.push_str(&format!(
                "- `{}`: {}\n",
                problem.path.display(),
                problem.error
            ));
        }
    }
    text.push_str(
        "\nTo extend this skill, call `powerup` action `create-tool`; the new tool is available \
         immediately through `powerup` action `run-tool`.",
    );
    text
}

fn parse_inputs(value: Option<&Value>) -> std::result::Result<InputValues, String> {
    let value = match value {
        None | Some(Value::Null) => return Ok(InputValues::new()),
        Some(value) => value,
    };
    let Value::Object(object) = value else {
        return Err("`inputs` must be an object".to_owned());
    };

    let mut inputs = InputValues::new();
    for (name, value) in object {
        let text = match value {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            Value::Bool(boolean) => boolean.to_string(),
            Value::Null => String::new(),
            Value::Array(_) | Value::Object(_) => {
                return Err(format!(
                    "input `{name}` must be a string, number, boolean or null"
                ));
            }
        };
        inputs.insert(name.clone(), text);
    }
    Ok(inputs)
}

fn add_tool_origin(payload: &mut Value, origin: Option<(String, String)>) {
    let Some((skill, tool)) = origin else {
        return;
    };
    if let Value::Object(object) = payload {
        object.insert("skill".to_owned(), Value::String(skill));
        object.insert("tool".to_owned(), Value::String(tool));
    }
}

fn show_payload(paths: &Paths, powerup: &LoadedPowerup) -> Value {
    let inputs = powerup
        .inputs()
        .iter()
        .map(|input| {
            let default = input.default_string().ok().flatten();
            let choices = input
                .choices
                .iter()
                .filter_map(|choice| value_to_string(input.kind, choice).ok())
                .collect::<Vec<_>>();
            json!({
                "name": &input.name,
                "type": input.kind.as_str(),
                "required": input.required,
                "default": default,
                "choices": choices,
                "description": &input.description,
            })
        })
        .collect::<Vec<_>>();

    let (tools, tool_problems) = if powerup.manifest().is_skill() {
        let discovery = discover_tools(powerup);
        (
            discovery.tools.iter().map(tool_summary).collect::<Vec<_>>(),
            discovery
                .problems
                .iter()
                .map(|problem| {
                    json!({
                        "path": problem.path.display().to_string(),
                        "error": problem.error.to_string(),
                    })
                })
                .collect::<Vec<_>>(),
        )
    } else {
        (Vec::new(), Vec::new())
    };

    json!({
        "name": powerup.name(),
        "version": powerup.version(),
        "description": powerup.description(),
        "category": powerup.category(),
        "author": &powerup.manifest().author,
        "tags": powerup.tags(),
        "inputs": inputs,
        "tools": tools,
        "toolProblems": tool_problems,
        "kind": powerup.manifest().kind.as_str(),
        "command": powerup.manifest().run_command(),
        "flow": powerup.manifest().flow,
        "env": powerup.manifest().run.as_ref().map(|run| &run.env),
        "timeoutSeconds": powerup.manifest().run.as_ref().and_then(|run| run.timeout_seconds),
        "sandbox": powerup.manifest().sandbox,
        "sandboxBackend": powerup_core::sandbox_backend(),
        "permissions": powerup.manifest().permissions,
        "doc": powerup.doc(),
        "path": powerup.root().display().to_string(),
        "manifestPath": powerup.manifest_path().display().to_string(),
        "docPath": powerup.doc_path().display().to_string(),
        "scope": scope_label(paths, powerup),
    })
}

fn scope_label(paths: &Paths, powerup: &LoadedPowerup) -> &'static str {
    if powerup.root() == paths.local_powerups_dir().join(powerup.name()) {
        "local"
    } else if powerup.root() == paths.user_powerups_dir().join(powerup.name()) {
        "installed"
    } else {
        "path"
    }
}

fn tool_result(value: &Value, is_error: bool) -> Value {
    let text = match serde_json::to_string_pretty(value) {
        Ok(text) => text,
        Err(error) => serde_json::to_string(&json!({
            "error": format!("could not serialize the tool result: {error}")
        }))
        .unwrap_or_else(|_| "{\"error\":\"could not serialize the tool result\"}".to_owned()),
    };
    json!({
        "content": [{ "type": "text", "text": text }],
        "isError": is_error,
    })
}

fn tool_error(message: &str) -> Value {
    tool_result(&json!({ "error": message }), true)
}
