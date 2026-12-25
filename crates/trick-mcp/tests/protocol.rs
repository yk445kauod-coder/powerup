#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tempfile::TempDir;
use trick_core::{Paths, Store};
use trick_mcp::{PROTOCOL_VERSION, Server, serve};

struct Sandbox {
    _root: TempDir,
    paths: Paths,
}

impl Sandbox {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let paths = Paths::new(root.path().join("home"), root.path());
        Self { _root: root, paths }
    }

    fn server(&self) -> Server {
        Server::new(self.paths.clone())
    }

    fn project(&self) -> &Path {
        self.paths.project_dir()
    }
}

fn write_trick(sandbox: &Sandbox, name: &str, command: &str, inputs: &str) -> PathBuf {
    let root = sandbox.project().join("tricks").join(name);
    fs::create_dir_all(&root).unwrap();
    let yaml = format!(
        "name: {name}\nversion: 0.1.0\ndescription: Test trick\nauthor: ''\ntags: []\ninputs:\n{inputs}\nrun:\n  command: '{}'\n",
        command.replace('\'', "''")
    );
    fs::write(root.join("trick.yaml"), yaml).unwrap();
    fs::write(
        root.join("TRICK.md"),
        format!("# {name}\n\nDocs for {name}.\n"),
    )
    .unwrap();
    root
}

const WHO_INPUT: &str =
    "  - name: who\n    type: string\n    required: false\n    default: world\n";
const REQUIRED_WHO: &str = "  - name: who\n    type: string\n    required: true\n";
const NO_INPUTS: &str = "  []\n";

fn message(id: i64, method: &str, params: Value) -> String {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": method,
        "params": params,
    })
    .to_string()
}

fn call_message(id: i64, arguments: Value) -> String {
    message(
        id,
        "tools/call",
        json!({ "name": "trick", "arguments": arguments }),
    )
}

async fn respond(server: &Server, raw: &str) -> Value {
    server.handle_line(raw).await.expect("expected a response")
}

fn tool_payload(response: &Value) -> (Value, bool) {
    let result = &response["result"];
    let text = result["content"][0]["text"].as_str().unwrap();
    (
        serde_json::from_str(text).unwrap(),
        result["isError"].as_bool().unwrap(),
    )
}

fn error_code(response: &Value) -> i64 {
    response["error"]["code"].as_i64().unwrap()
}

#[tokio::test]
async fn initializes_and_negotiates_the_protocol() {
    let sandbox = Sandbox::new();
    let server = sandbox.server();

    let raw = message(
        1,
        "initialize",
        json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "1.0" }
        }),
    );
    let response = respond(&server, &raw).await;
    assert_eq!(response["id"], 1);
    assert_eq!(response["jsonrpc"], "2.0");
    assert_eq!(response["result"]["protocolVersion"], "2024-11-05");
    assert_eq!(response["result"]["serverInfo"]["name"], "trick");
    assert_eq!(
        response["result"]["capabilities"]["tools"]["listChanged"],
        false
    );
    assert!(
        response["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("trick")
    );
}

#[tokio::test]
async fn falls_back_to_the_latest_protocol_for_unknown_versions() {
    let sandbox = Sandbox::new();
    let server = sandbox.server();

    let response = respond(
        &server,
        &message(1, "initialize", json!({ "protocolVersion": "1999-01-01" })),
    )
    .await;
    assert_eq!(response["result"]["protocolVersion"], PROTOCOL_VERSION);
}

#[tokio::test]
async fn notifications_do_not_get_a_response() {
    let sandbox = Sandbox::new();
    let server = sandbox.server();
    let notification = json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    })
    .to_string();

    assert!(server.handle_line(&notification).await.is_none());
}

#[tokio::test]
async fn ping_and_tools_list_work() {
    let sandbox = Sandbox::new();
    let server = sandbox.server();

    let ping = respond(&server, &message(2, "ping", json!({}))).await;
    assert_eq!(ping["result"], json!({}));

    let listing = respond(&server, &message(3, "tools/list", json!({}))).await;
    let tools = listing["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["name"], "trick");
    assert_eq!(tools[0]["inputSchema"]["required"], json!(["action"]));
    assert_eq!(
        tools[0]["inputSchema"]["properties"]["action"]["enum"],
        json!(["list", "show", "run"])
    );
}

#[tokio::test]
async fn lists_tricks_and_problems() {
    let sandbox = Sandbox::new();
    write_trick(&sandbox, "hello-trick", "echo hi", NO_INPUTS);
    let broken = sandbox.project().join("tricks").join("broken");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("trick.yaml"), "name: [bad\n").unwrap();
    fs::write(broken.join("TRICK.md"), "# broken\n").unwrap();

    let response = respond(
        &sandbox.server(),
        &call_message(4, json!({ "action": "list" })),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);

    let tricks = payload["tricks"].as_array().unwrap();
    let hello = tricks
        .iter()
        .find(|trick| trick["name"] == "hello-trick")
        .unwrap();
    assert_eq!(hello["scope"], "local");
    assert_eq!(hello["version"], "0.1.0");
    assert_eq!(payload["problems"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn shows_a_trick_with_inputs_and_docs() {
    let sandbox = Sandbox::new();
    write_trick(&sandbox, "hello-trick", "echo Hello, {{who}}!", WHO_INPUT);

    let response = respond(
        &sandbox.server(),
        &call_message(5, json!({ "action": "show", "name": "hello-trick" })),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);

    assert_eq!(payload["name"], "hello-trick");
    assert_eq!(payload["scope"], "local");
    assert_eq!(payload["command"], "echo Hello, {{who}}!");
    assert!(payload["doc"].as_str().unwrap().contains("# hello-trick"));
    assert_eq!(payload["inputs"][0]["name"], "who");
    assert_eq!(payload["inputs"][0]["default"], "world");
    assert_eq!(payload["inputs"][0]["type"], "string");
}

#[tokio::test]
async fn runs_a_trick_with_inputs() {
    let sandbox = Sandbox::new();
    write_trick(&sandbox, "hello-trick", "echo Hello, {{who}}!", WHO_INPUT);

    let response = respond(
        &sandbox.server(),
        &call_message(
            6,
            json!({ "action": "run", "name": "hello-trick", "inputs": { "who": "Rust" } }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);
    assert_eq!(payload["success"], true);
    assert_eq!(payload["exitCode"], 0);
    assert_eq!(payload["stdout"], "Hello, Rust!\n");
    assert_eq!(payload["command"], json!(["echo", "Hello,", "Rust!"]));
}

#[tokio::test]
async fn runs_with_defaults_and_accepts_non_string_inputs() {
    let sandbox = Sandbox::new();
    write_trick(
        &sandbox,
        "typed-trick",
        "echo {{count}}",
        "  - name: count\n    type: integer\n    required: false\n    default: 1\n",
    );

    let response = respond(
        &sandbox.server(),
        &call_message(
            7,
            json!({ "action": "run", "name": "typed-trick", "inputs": { "count": 4 } }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);
    assert!(payload["stdout"].as_str().unwrap().contains('4'));
}

#[tokio::test]
async fn tool_errors_are_structured_and_marked() {
    let sandbox = Sandbox::new();
    write_trick(
        &sandbox,
        "hello-trick",
        "echo Hello, {{who}}!",
        REQUIRED_WHO,
    );
    let server = sandbox.server();

    let response = respond(
        &server,
        &call_message(8, json!({ "action": "run", "name": "hello-trick" })),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(is_error);
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("missing required input")
    );

    let response = respond(&server, &call_message(9, json!({ "action": "dance" }))).await;
    let (payload, is_error) = tool_payload(&response);
    assert!(is_error);
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("unknown action")
    );

    let response = respond(&server, &call_message(10, json!({ "action": "show" }))).await;
    let (payload, is_error) = tool_payload(&response);
    assert!(is_error);
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("requires a non-empty `name`")
    );

    let response = respond(
        &server,
        &call_message(
            11,
            json!({ "action": "run", "name": "hello-trick", "inputs": { "who": [1] } }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(is_error);
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("must be a string")
    );
}

#[tokio::test]
async fn reports_unknown_tricks_and_bad_tool_calls() {
    let sandbox = Sandbox::new();
    let server = sandbox.server();

    let response = respond(
        &server,
        &call_message(12, json!({ "action": "show", "name": "missing" })),
    )
    .await;
    assert_eq!(response["result"]["isError"], true);
    let (payload, _) = tool_payload(&response);
    assert!(payload["error"].as_str().unwrap().contains("was not found"));

    let response = respond(
        &server,
        &message(
            13,
            "tools/call",
            json!({ "name": "other", "arguments": {} }),
        ),
    )
    .await;
    assert_eq!(error_code(&response), -32602);
    assert!(
        response["error"]["message"]
            .as_str()
            .unwrap()
            .contains("unknown tool")
    );

    let response = respond(&server, &message(14, "tools/call", json!(null))).await;
    assert_eq!(error_code(&response), -32602);
}

#[cfg(unix)]
#[tokio::test]
async fn marks_nonzero_exits_as_tool_errors() {
    let sandbox = Sandbox::new();
    write_trick(
        &sandbox,
        "exit-trick",
        "sh -c \"printf oops >&2; exit 7\"",
        NO_INPUTS,
    );

    let response = respond(
        &sandbox.server(),
        &call_message(15, json!({ "action": "run", "name": "exit-trick" })),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(is_error);
    assert_eq!(payload["exitCode"], 7);
    assert_eq!(payload["success"], false);
    assert_eq!(payload["stderr"], "oops");
}

#[cfg(unix)]
#[tokio::test]
async fn reports_missing_executables_as_tool_errors() {
    let sandbox = Sandbox::new();
    write_trick(
        &sandbox,
        "missing-bin",
        "trick-mcp-no-such-binary",
        NO_INPUTS,
    );

    let response = respond(
        &sandbox.server(),
        &call_message(16, json!({ "action": "run", "name": "missing-bin" })),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(is_error);
    assert!(
        payload["error"]
            .as_str()
            .unwrap()
            .contains("could not start command")
    );
}

#[tokio::test]
async fn rejects_bad_json_and_bad_requests() {
    let sandbox = Sandbox::new();
    let server = sandbox.server();

    let response = respond(&server, "{not json").await;
    assert_eq!(response["id"], Value::Null);
    assert_eq!(error_code(&response), -32700);
    assert!(
        response["error"]["message"]
            .as_str()
            .unwrap()
            .contains("parse error")
    );

    let response = respond(&server, &json!({ "jsonrpc": "2.0", "id": 20 }).to_string()).await;
    assert_eq!(error_code(&response), -32600);

    let response = respond(
        &server,
        &json!({ "jsonrpc": "1.0", "id": 21, "method": "ping" }).to_string(),
    )
    .await;
    assert_eq!(error_code(&response), -32600);

    let response = respond(
        &server,
        &json!({ "jsonrpc": "2.0", "id": 22, "method": "nope" }).to_string(),
    )
    .await;
    assert_eq!(error_code(&response), -32601);

    let response = respond(&server, "[]").await;
    assert_eq!(error_code(&response), -32600);
    assert!(
        response["error"]["message"]
            .as_str()
            .unwrap()
            .contains("batch")
    );
}

#[tokio::test]
async fn serves_newline_delimited_messages_over_a_stream() {
    let sandbox = Sandbox::new();
    write_trick(&sandbox, "hello-trick", "echo hi", NO_INPUTS);

    let input = format!(
        "{}\n\n{}\n{}\n",
        message(
            1,
            "initialize",
            json!({ "protocolVersion": PROTOCOL_VERSION })
        ),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        message(2, "tools/list", json!({}))
    );

    let reader = tokio::io::BufReader::new(input.as_bytes());
    let mut output = Vec::new();
    serve(reader, &mut output, sandbox.server()).await.unwrap();

    let text = String::from_utf8(output).unwrap();
    let lines = text.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);
    let first: Value = serde_json::from_str(lines[0]).unwrap();
    let second: Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(first["id"], 1);
    assert_eq!(second["id"], 2);
}

#[tokio::test]
async fn discovered_tricks_resolve_through_the_same_store() {
    let sandbox = Sandbox::new();
    write_trick(&sandbox, "hello-trick", "echo hi", NO_INPUTS);
    let store = Store::new(sandbox.paths.clone());
    assert_eq!(store.discover().unwrap().len(), 1);
}
