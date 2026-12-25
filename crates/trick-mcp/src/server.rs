use anyhow::Context;
use serde_json::{Value, json};
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use trick_core::model::value_to_string;
use trick_core::{InputValues, LoadedTrick, Paths, RunOptions, Store, run_trick};

/// Latest MCP revision understood by this server.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

const SUPPORTED_VERSIONS: [&str; 3] = ["2024-11-05", "2025-03-26", "2025-06-18"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// A JSON-RPC server with access to one tricks environment.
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
                "batch requests are not supported by the trick MCP server",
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
            "tools/list" => Ok(json!({ "tools": [tool_descriptor()] })),
            "tools/call" => self.call_tool(params).await,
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
        if name != "trick" {
            return Err(RpcError::invalid_params(format!(
                "unknown tool `{name}`; this server exposes only `trick`"
            )));
        }

        let arguments = params
            .get("arguments")
            .cloned()
            .unwrap_or_else(|| json!({}));
        if !arguments.is_object() {
            return Ok(tool_error("`arguments` must be an object"));
        }

        Ok(self.run_tool(&arguments).await)
    }

    async fn run_tool(&self, arguments: &Value) -> Value {
        match self.tool_payload(arguments).await {
            Ok((payload, is_error)) => tool_result(&payload, is_error),
            Err(message) => tool_error(&message),
        }
    }

    async fn tool_payload(&self, arguments: &Value) -> std::result::Result<(Value, bool), String> {
        let Some(action) = arguments.get("action").and_then(Value::as_str) else {
            return Err("missing `action`; use list, show or run".to_owned());
        };

        match action {
            "list" => {
                let discovery = Store::new(self.paths.clone())
                    .discover()
                    .map_err(|error| error.to_string())?;
                let tricks = discovery
                    .tricks
                    .iter()
                    .map(|listed| {
                        json!({
                            "name": listed.name(),
                            "version": listed.version(),
                            "description": listed.description(),
                            "scope": listed.scope.label(),
                            "path": listed.path().display().to_string(),
                            "tags": listed.trick.tags(),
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
                        "tricks": tricks,
                        "problems": problems,
                    }),
                    false,
                ))
            }
            "show" => {
                let trick = self.resolve(required_name(arguments, "show")?)?;
                Ok((show_payload(&self.paths, &trick), false))
            }
            "run" => {
                let trick = self.resolve(required_name(arguments, "run")?)?;
                let inputs = parse_inputs(arguments.get("inputs"))?;
                let outcome = run_trick(&trick, RunOptions::captured(inputs))
                    .await
                    .map_err(|error| error.to_string())?;
                let success = outcome.success();
                let exit_code = outcome.exit_code();
                let signal = outcome.signal();
                let command = outcome.command;
                let stdout = outcome.stdout;
                let stderr = outcome.stderr;
                let payload = json!({
                    "name": trick.name(),
                    "version": trick.version(),
                    "command": command,
                    "success": success,
                    "exitCode": exit_code,
                    "signal": signal,
                    "stdout": stdout,
                    "stderr": stderr,
                });
                Ok((payload, !success))
            }
            other => Err(format!("unknown action `{other}`; use list, show or run")),
        }
    }

    fn resolve(&self, name: &str) -> std::result::Result<LoadedTrick, String> {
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

/// Runs the MCP server on stdin/stdout, as `trick mcp` expects.
pub async fn serve_stdio() -> anyhow::Result<()> {
    let paths = Paths::discover().context("could not determine where tricks live")?;
    tracing::debug!(
        base = %paths.base_dir().display(),
        project = %paths.project_dir().display(),
        "starting trick MCP server"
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
            "tools": { "listChanged": false }
        },
        "serverInfo": {
            "name": "trick",
            "title": "Tricks",
            "version": env!("CARGO_PKG_VERSION"),
        },
        "instructions": "Use the `trick` tool with action `list`, `show` or `run`. Tricks are validated manifests plus TRICK.md documentation; `run` executes the trick command and returns stdout, stderr and the exit code."
    })
}

fn tool_descriptor() -> Value {
    json!({
        "name": "trick",
        "title": "Tricks",
        "description": "List, inspect or run a reusable trick. Actions: `list` (discover tricks in ./tricks and ~/.trick/tricks), `show` (return manifest, inputs and TRICK.md for a name or path), `run` (execute a trick with inputs and return its output, stderr and exit code).",
        "inputSchema": {
            "type": "object",
            "properties": {
                "action": {
                    "type": "string",
                    "enum": ["list", "show", "run"],
                    "description": "What to do with the trick catalog."
                },
                "name": {
                    "type": "string",
                    "description": "Trick name or path. Required for show and run."
                },
                "inputs": {
                    "type": "object",
                    "description": "Input values for run, keyed by declared input name. String, number and boolean values are accepted.",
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

fn show_payload(paths: &Paths, trick: &LoadedTrick) -> Value {
    let inputs = trick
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
        "name": trick.name(),
        "version": trick.version(),
        "description": trick.description(),
        "author": &trick.manifest().author,
        "tags": trick.tags(),
        "inputs": inputs,
        "command": &trick.manifest().run.command,
        "doc": trick.doc(),
        "path": trick.root().display().to_string(),
        "manifestPath": trick.manifest_path().display().to_string(),
        "docPath": trick.doc_path().display().to_string(),
        "scope": scope_label(paths, trick),
    })
}

fn scope_label(paths: &Paths, trick: &LoadedTrick) -> &'static str {
    if trick.root() == paths.local_tricks_dir().join(trick.name()) {
        "local"
    } else if trick.root() == paths.user_tricks_dir().join(trick.name()) {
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
