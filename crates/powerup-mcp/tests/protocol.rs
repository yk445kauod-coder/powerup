#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

use powerup_core::{Paths, Store};
use powerup_mcp::{PROTOCOL_VERSION, Server, serve};
use serde_json::{Value, json};
use tempfile::TempDir;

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

fn write_powerup(sandbox: &Sandbox, name: &str, command: &str, inputs: &str) -> PathBuf {
    let root = sandbox.project().join("powerups").join(name);
    fs::create_dir_all(&root).unwrap();
    let yaml = format!(
        "name: {name}\nversion: 0.1.0\ndescription: Test powerup\nauthor: ''\ntags: []\ninputs:\n{inputs}\nrun:\n  command: '{}'\n",
        command.replace('\'', "''")
    );
    fs::write(root.join("powerup.yaml"), yaml).unwrap();
    fs::write(
        root.join("POWERUP.md"),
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
        json!({ "name": "powerup", "arguments": arguments }),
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
    assert_eq!(response["result"]["serverInfo"]["name"], "powerup");
    assert_eq!(
        response["result"]["capabilities"]["tools"]["listChanged"],
        false
    );
    assert!(
        response["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("powerup")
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
    assert_eq!(tools[0]["name"], "powerup");
    assert_eq!(tools[0]["inputSchema"]["required"], json!(["action"]));
    assert_eq!(
        tools[0]["inputSchema"]["properties"]["action"]["enum"],
        json!(["list", "show", "plan", "run", "test", "validate", "verify"])
    );
}

#[tokio::test]
async fn lists_powerups_and_problems() {
    let sandbox = Sandbox::new();
    write_powerup(&sandbox, "hello-powerup", "echo hi", NO_INPUTS);
    let broken = sandbox.project().join("powerups").join("broken");
    fs::create_dir_all(&broken).unwrap();
    fs::write(broken.join("powerup.yaml"), "name: [bad\n").unwrap();
    fs::write(broken.join("POWERUP.md"), "# broken\n").unwrap();

    let response = respond(
        &sandbox.server(),
        &call_message(4, json!({ "action": "list" })),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);

    let powerups = payload["powerups"].as_array().unwrap();
    let hello = powerups
        .iter()
        .find(|powerup| powerup["name"] == "hello-powerup")
        .unwrap();
    assert_eq!(hello["scope"], "local");
    assert_eq!(hello["version"], "0.1.0");
    assert_eq!(payload["problems"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn shows_a_powerup_with_inputs_and_docs() {
    let sandbox = Sandbox::new();
    write_powerup(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    let response = respond(
        &sandbox.server(),
        &call_message(5, json!({ "action": "show", "name": "hello-powerup" })),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);

    assert_eq!(payload["name"], "hello-powerup");
    assert_eq!(payload["scope"], "local");
    assert_eq!(payload["command"], "echo Hello, {{who}}!");
    assert!(payload["doc"].as_str().unwrap().contains("# hello-powerup"));
    assert_eq!(payload["inputs"][0]["name"], "who");
    assert_eq!(payload["inputs"][0]["default"], "world");
    assert_eq!(payload["inputs"][0]["type"], "string");
}

#[tokio::test]
async fn plans_a_powerup_without_running_it() {
    let sandbox = Sandbox::new();
    write_powerup(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    let response = respond(
        &sandbox.server(),
        &call_message(
            15,
            json!({
                "action": "plan",
                "name": "hello-powerup",
                "inputs": { "who": "Rust" }
            }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);

    assert_eq!(payload["kind"], "executable");
    assert_eq!(payload["inputs"]["who"], "Rust");
    assert_eq!(
        payload["steps"][0]["command"],
        json!(["echo", "Hello,", "Rust!"])
    );
    assert_eq!(payload["dynamic"], false);
}

#[tokio::test]
async fn runs_a_powerup_with_inputs() {
    let sandbox = Sandbox::new();
    write_powerup(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    let response = respond(
        &sandbox.server(),
        &call_message(
            6,
            json!({ "action": "run", "name": "hello-powerup", "inputs": { "who": "Rust" } }),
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
    write_powerup(
        &sandbox,
        "typed-powerup",
        "echo {{count}}",
        "  - name: count\n    type: integer\n    required: false\n    default: 1\n",
    );

    let response = respond(
        &sandbox.server(),
        &call_message(
            7,
            json!({ "action": "run", "name": "typed-powerup", "inputs": { "count": 4 } }),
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
    write_powerup(
        &sandbox,
        "hello-powerup",
        "echo Hello, {{who}}!",
        REQUIRED_WHO,
    );
    let server = sandbox.server();

    let response = respond(
        &server,
        &call_message(8, json!({ "action": "run", "name": "hello-powerup" })),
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
            json!({ "action": "run", "name": "hello-powerup", "inputs": { "who": [1] } }),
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
async fn reports_unknown_powerups_and_bad_tool_calls() {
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
    write_powerup(
        &sandbox,
        "exit-powerup",
        "sh -c \"printf oops >&2; exit 7\"",
        NO_INPUTS,
    );

    let response = respond(
        &sandbox.server(),
        &call_message(15, json!({ "action": "run", "name": "exit-powerup" })),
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
    write_powerup(
        &sandbox,
        "missing-bin",
        "powerup-mcp-no-such-binary",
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
    write_powerup(&sandbox, "hello-powerup", "echo hi", NO_INPUTS);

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
async fn discovered_powerups_resolve_through_the_same_store() {
    let sandbox = Sandbox::new();
    write_powerup(&sandbox, "hello-powerup", "echo hi", NO_INPUTS);
    let store = Store::new(sandbox.paths.clone());
    assert_eq!(store.discover().unwrap().len(), 1);
}

fn write_skill(sandbox: &Sandbox, name: &str, body: &str) -> PathBuf {
    let root = sandbox.project().join("powerups").join(name);
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        format!("name: {name}\nversion: 0.1.0\ndescription: A skill powerup\nkind: skill\n"),
    )
    .unwrap();
    fs::write(root.join("POWERUP.md"), body).unwrap();
    root
}

#[tokio::test]
async fn exposes_each_executable_powerup_as_a_tool() {
    let sandbox = Sandbox::new();
    write_powerup(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    let listing = respond(&sandbox.server(), &message(1, "tools/list", json!({}))).await;
    let tools = listing["result"]["tools"].as_array().unwrap();
    let tool = tools
        .iter()
        .find(|tool| tool["name"] == "hello-powerup")
        .expect("per-powerup tool");

    assert_eq!(tool["inputSchema"]["type"], "object");
    assert_eq!(tool["inputSchema"]["properties"]["who"]["type"], "string");
    assert_eq!(tool["inputSchema"]["properties"]["who"]["default"], "world");
    assert_eq!(tool["inputSchema"]["required"], json!([]));
    assert_eq!(tool["annotations"]["readOnlyHint"], false);
}

#[tokio::test]
async fn calls_a_powerup_tool_with_direct_arguments() {
    let sandbox = Sandbox::new();
    write_powerup(&sandbox, "hello-powerup", "echo Hello, {{who}}!", WHO_INPUT);

    let response = respond(
        &sandbox.server(),
        &message(
            2,
            "tools/call",
            json!({ "name": "hello-powerup", "arguments": { "who": "Rust" } }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);
    assert_eq!(payload["name"], "hello-powerup");
    assert_eq!(payload["stdout"], "Hello, Rust!\n");
}

#[tokio::test]
async fn reads_powerup_documentation_as_a_resource() {
    let sandbox = Sandbox::new();
    write_powerup(&sandbox, "hello-powerup", "echo hi", NO_INPUTS);

    let listing = respond(&sandbox.server(), &message(3, "resources/list", json!({}))).await;
    let resources = listing["result"]["resources"].as_array().unwrap();
    assert_eq!(resources.len(), 1);
    assert_eq!(resources[0]["uri"], "powerup://hello-powerup/POWERUP.md");
    assert_eq!(resources[0]["mimeType"], "text/markdown");

    let read = respond(
        &sandbox.server(),
        &message(
            4,
            "resources/read",
            json!({ "uri": "powerup://hello-powerup/POWERUP.md" }),
        ),
    )
    .await;
    assert!(
        read["result"]["contents"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Docs for hello-powerup")
    );
}

#[tokio::test]
async fn turns_an_instruction_only_skill_into_a_prompt() {
    let sandbox = Sandbox::new();
    write_skill(
        &sandbox,
        "code-review",
        "# code-review\n\nRead the diff and cite file and line.\n",
    );

    let listing = respond(&sandbox.server(), &message(5, "prompts/list", json!({}))).await;
    let prompts = listing["result"]["prompts"].as_array().unwrap();
    let prompt = prompts
        .iter()
        .find(|prompt| prompt["name"] == "code-review")
        .unwrap();
    assert_eq!(prompt["arguments"][0]["name"], "task");

    let response = respond(
        &sandbox.server(),
        &message(
            6,
            "prompts/get",
            json!({
                "name": "code-review",
                "arguments": { "task": "Review PR 42" }
            }),
        ),
    )
    .await;
    let text = response["result"]["messages"][0]["content"]["text"]
        .as_str()
        .unwrap();
    assert!(text.contains("Read the diff and cite file and line."));
    assert!(text.contains("Review PR 42"));
}

#[tokio::test]
async fn a_skill_tool_returns_instructions_instead_of_running() {
    let sandbox = Sandbox::new();
    write_skill(&sandbox, "code-review", "# code-review\n\nRead the diff.\n");

    let response = respond(
        &sandbox.server(),
        &message(
            7,
            "tools/call",
            json!({ "name": "code-review", "arguments": {} }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);
    assert_eq!(payload["kind"], "skill");
    assert_eq!(payload["command"], Value::Null);
    assert!(payload["doc"].as_str().unwrap().contains("Read the diff."));
}

#[tokio::test]
async fn validates_a_powerup_path() {
    let sandbox = Sandbox::new();
    let root = write_powerup(&sandbox, "check-me", "echo ok", "  []\n");
    let server = sandbox.server();

    let response = respond(
        &server,
        &call_message(
            40,
            json!({ "action": "validate", "name": root.display().to_string() }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);
    assert_eq!(payload["valid"], true);
    assert_eq!(payload["errors"], 0);

    fs::write(root.join("powerup.yaml"), "name: [broken\n").unwrap();
    let response = respond(
        &server,
        &call_message(
            41,
            json!({ "action": "validate", "name": root.display().to_string() }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(is_error);
    assert_eq!(payload["valid"], false);
    assert!(payload["errors"].as_u64().unwrap() > 0);
}

#[tokio::test]
async fn verifies_a_packed_archive() {
    let sandbox = Sandbox::new();
    let root = write_powerup(&sandbox, "pack-me", "echo ok", "  []\n");
    let archive = sandbox.project().join("pack-me.powerup.tar.gz");
    let packed = powerup_core::pack::pack(&root, &archive, false).unwrap();
    let server = sandbox.server();

    let response = respond(
        &server,
        &call_message(
            50,
            json!({ "action": "verify", "name": archive.display().to_string() }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);
    assert_eq!(payload["verified"], true);
    assert_eq!(payload["checksum"], packed.checksum);
}

#[tokio::test]
async fn runs_declarative_tests_through_the_powerup_tool() {
    let sandbox = Sandbox::new();
    let root = write_powerup(&sandbox, "tested-powerup", "echo Hello", NO_INPUTS);
    fs::create_dir(root.join("tests")).unwrap();
    fs::write(
        root.join("tests/hello.yaml"),
        "name: says hello\nexpect:\n  stdout_contains:\n    - Hello\n",
    )
    .unwrap();

    let response = respond(
        &sandbox.server(),
        &call_message(99, json!({ "action": "test", "name": "tested-powerup" })),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error);
    assert_eq!(payload["total"], 1);
    assert_eq!(payload["passed"], 1);
    assert_eq!(payload["failed"], 0);
    assert_eq!(payload["tests"][0]["passed"], true);
}

fn write_flow(sandbox: &Sandbox, name: &str) -> PathBuf {
    let root = sandbox.project().join("powerups").join(name);
    fs::create_dir_all(root.join("tests")).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        format!(
            "name: {name}\nversion: 0.1.0\ndescription: A greeting flow\nkind: flow\ninputs:\n  - name: who\n    default: world\nflow:\n  steps:\n    - id: greet\n      command: 'echo Hello, {{{{who}}}}!'\n    - id: banner\n      command: 'echo [{{{{steps.greet.stdout}}}}]'\n  output: '{{{{steps.banner.stdout}}}}'\n"
        ),
    )
    .unwrap();
    fs::write(
        root.join("POWERUP.md"),
        format!("# {name}\n\nA greeting flow.\n"),
    )
    .unwrap();
    fs::write(
        root.join("tests/greeting.yaml"),
        "name: greets\ninputs:\n  who: Rust\nexpect:\n  stdout_contains:\n    - Hello, Rust\n",
    )
    .unwrap();
    root
}

#[tokio::test]
async fn runs_flows_through_both_the_management_tool_and_the_powerup_tool() {
    let sandbox = Sandbox::new();
    write_flow(&sandbox, "greeting-flow");
    let server = sandbox.server();

    let response = respond(
        &server,
        &call_message(
            1,
            json!({ "action": "run", "name": "greeting-flow", "inputs": { "who": "Rust" } }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error, "{payload}");
    assert_eq!(payload["kind"], "flow");
    assert_eq!(payload["success"], true);
    assert!(payload["output"].as_str().unwrap().contains("Hello, Rust!"));
    assert_eq!(payload["steps"][0]["id"], "greet");
    assert_eq!(payload["steps"][0]["attempts"], 1);

    let response = respond(
        &server,
        &message(
            2,
            "tools/call",
            json!({ "name": "greeting-flow", "arguments": { "who": "Rust" } }),
        ),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error, "{payload}");
    assert!(payload["output"].as_str().unwrap().contains("Hello, Rust!"));

    let response = respond(
        &server,
        &call_message(3, json!({ "action": "test", "name": "greeting-flow" })),
    )
    .await;
    let (payload, is_error) = tool_payload(&response);
    assert!(!is_error, "{payload}");
    assert_eq!(payload["passed"], 1);
}
