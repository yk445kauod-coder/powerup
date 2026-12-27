use std::path::Path;

use anyhow::Context;
use powerup_core::model::value_to_string;
use powerup_core::{
    InputKind, InputValues, LoadedPowerup, Paths, PowerupDoc, RunOptions, RunOutcome, Store,
    plan_powerup, run_flow, run_powerup, run_tests_with_store,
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
            }
        }
        Ok(json!({ "tools": tools }))
    }

    async fn run_powerup_tool(
        &self,
        name: &str,
        arguments: &Value,
    ) -> std::result::Result<Value, RpcError> {
        let powerup = self.resolve(name).map_err(|message| {
            RpcError::invalid_params(format!("unknown tool `{name}`: {message}"))
        })?;

        if !powerup.manifest().is_executable() {
            return Ok(tool_result(&show_payload(&self.paths, &powerup), false));
        }

        let inputs = match parse_inputs(Some(arguments)) {
            Ok(inputs) => inputs,
            Err(message) => return Ok(tool_error(&message)),
        };
        if powerup.manifest().is_flow() {
            let store = Store::new(self.paths.clone());
            return match run_flow(&powerup, RunOptions::captured(inputs), Some(&store)).await {
                Ok(outcome) => {
                    let success = outcome.success;
                    Ok(tool_result(&flow_payload(&powerup, &outcome), !success))
                }
                Err(error) => Ok(tool_error(&error.to_string())),
            };
        }
        match run_powerup(&powerup, RunOptions::captured(inputs)).await {
            Ok(outcome) => Ok(tool_result(&run_payload(&powerup, outcome), false)),
            Err(error) => Ok(tool_error(&error.to_string())),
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
                "missing `action`; use list, show, plan, run, test, validate or verify".to_owned(),
            );
        };

        match action {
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
            other => Err(format!(
                "unknown action `{other}`; use list, show, plan, run, test, validate or verify"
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
        "instructions": "Every powerup is exposed as its own tool; executable powerups run, flows return ordered step results and a final output, and skill powerups return their instructions. Use `powerup` with action `list`, `show`, `plan`, `run`, `test`, `validate` or `verify` to manage the catalog, read POWERUP.md through resources, and load skills through prompts."
    })
}

fn tool_descriptor() -> Value {
    json!({
        "name": "powerup",
        "title": "Powerup",
        "description": "List, inspect, plan, validate, test, verify or run a reusable powerup. Actions: `list` (discover powerups in ./powerups and ~/.powerup/powerups), `show` (return manifest, inputs, flow steps and POWERUP.md for a name or path), `plan` (render what a command or flow would run without executing it), `run` (execute a command or flow with inputs and return output, stderr and exit code), `test` (run declarative tests/*.yaml scenarios), `validate` (check a directory or powerup.yaml and return structured issues), `verify` (check a pack against its .sha256 sidecar or a supplied checksum).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list", "show", "plan", "run", "test", "validate", "verify"],
                    "description": "What to do with the powerup catalog."
                },
                "name": {
                    "type": "string",
                    "description": "Powerup name or path. Required for show, plan, run, test, validate and verify."
                },
                "checksum": {
                    "type": "string",
                    "description": "Optional expected SHA-256 for the verify action."
                },
                "inputs": {
                    "type": "object",
                    "description": "Input values for plan and run, keyed by declared input name. String, number and boolean values are accepted.",
                    "additionalProperties": {
                        "type": ["string", "number", "boolean", "null"]
                    }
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

fn powerup_tool_descriptor(powerup: &LoadedPowerup) -> Value {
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
        "name": powerup.name(),
        "title": powerup.name(),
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

    json!({
        "name": powerup.name(),
        "version": powerup.version(),
        "description": powerup.description(),
        "category": powerup.category(),
        "author": &powerup.manifest().author,
        "tags": powerup.tags(),
        "inputs": inputs,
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
