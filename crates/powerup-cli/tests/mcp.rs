#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::{Path, PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

struct Sandbox {
    root: TempDir,
}

impl Sandbox {
    fn new() -> Self {
        Self {
            root: tempfile::tempdir().unwrap(),
        }
    }

    fn project(&self) -> &Path {
        self.root.path()
    }

    fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    fn cmd(&self) -> Command {
        let mut command = Command::cargo_bin("powerup").unwrap();
        command
            .current_dir(self.project())
            .env("POWERUP_HOME", self.home())
            .env("NO_COLOR", "1");
        command
    }
}

fn write_powerup(sandbox: &Sandbox) -> PathBuf {
    let root = sandbox.project().join("powerups").join("hello-powerup");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("powerup.yaml"),
        r#"name: hello-powerup
version: 0.1.0
description: Says hello
author: ""
tags: []
inputs:
  - name: who
    type: string
    required: false
    default: world
run:
  command: "echo Hello, {{who}}!"
"#,
    )
    .unwrap();
    fs::write(root.join("POWERUP.md"), "# hello-powerup\n\nSays hello.\n").unwrap();
    root
}

#[test]
fn mcp_over_stdio_lists_shows_and_runs_powerups() {
    let sandbox = Sandbox::new();
    write_powerup(&sandbox);

    let stanzas = [
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "cli-test", "version": "1" }
            }
        }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }),
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": { "name": "powerup", "arguments": { "action": "list" } }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": { "name": "powerup", "arguments": { "action": "show", "name": "hello-powerup" } }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "powerup",
                "arguments": { "action": "run", "name": "hello-powerup", "inputs": { "who": "Rust" } }
            }
        }),
    ]
    .iter()
    .map(ToString::to_string)
    .collect::<Vec<_>>()
    .join("\n")
        + "\n";

    let mut command = sandbox.cmd();
    command.arg("mcp").write_stdin(stanzas);
    let assert = command.assert().success();
    let output = assert.get_output();
    let stdout = String::from_utf8(output.stdout.clone()).unwrap();
    let responses = stdout
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();

    assert_eq!(responses.len(), 5, "one response per request");
    assert_eq!(responses[0]["id"], 1);
    assert_eq!(responses[0]["result"]["serverInfo"]["name"], "powerup");

    let tools = responses[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools[0]["name"], "powerup");
    assert!(
        tools.iter().any(|tool| tool["name"] == "hello-powerup"),
        "per-powerup tool should be listed"
    );

    let list_payload: Value = serde_json::from_str(
        responses[2]["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(list_payload["powerups"][0]["name"], "hello-powerup");

    let show_payload: Value = serde_json::from_str(
        responses[3]["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(show_payload["inputs"][0]["default"], "world");

    let run_payload: Value = serde_json::from_str(
        responses[4]["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(run_payload["stdout"], "Hello, Rust!\n");
    assert_eq!(run_payload["exitCode"], 0);
    assert_eq!(responses[4]["result"]["isError"], false);
}

#[test]
fn mcp_keeps_stdout_clean_when_a_tool_fails() {
    let sandbox = Sandbox::new();

    let stanzas = [
        json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
            "name": "powerup", "arguments": { "action": "show", "name": "missing" }
        }})
        .to_string(),
        "{not json".to_owned(),
    ]
    .join("\n")
        + "\n";

    let mut command = sandbox.cmd();
    command.arg("mcp").write_stdin(stanzas);
    let output = command.output().unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines = stdout.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 2);

    let tool: Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(tool["result"]["isError"], true);

    let parse_error: Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(parse_error["error"]["code"], -32700);
}

#[test]
fn mcp_blueprint_actions_list_show_and_create() {
    let sandbox = Sandbox::new();
    let stanzas = [
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "cli-test", "version": "1" }
            }
        }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "powerup", "arguments": { "action": "list-blueprints" } }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": { "name": "powerup", "arguments": {
                "action": "show-blueprint",
                "blueprint": "research-desk"
            } }
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": { "name": "powerup", "arguments": {
                "action": "create-blueprint",
                "blueprint": "research-desk",
                "name": "mcp-research",
                "set": { "depth": "exhaustive" }
            } }
        }),
    ]
    .iter()
    .map(ToString::to_string)
    .collect::<Vec<_>>()
    .join("\n")
        + "\n";

    let mut command = sandbox.cmd();
    command.arg("mcp").write_stdin(stanzas);
    let assert = command.assert().success();
    let output = assert.get_output();
    let stdout = String::from_utf8(output.stdout.clone()).unwrap();
    let responses = stdout
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(responses.len(), 4);

    let list_payload: Value = serde_json::from_str(
        responses[1]["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(list_payload["count"], 6);
    assert!(
        list_payload["blueprints"]
            .as_array()
            .unwrap()
            .iter()
            .any(|blueprint| blueprint["id"] == "release-conductor")
    );

    let show_payload: Value = serde_json::from_str(
        responses[2]["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(show_payload["id"], "research-desk");
    assert_eq!(show_payload["inputs"][0]["name"], "depth");

    let create_payload: Value = serde_json::from_str(
        responses[3]["result"]["content"][0]["text"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(create_payload["name"], "mcp-research");
    assert_eq!(create_payload["shape"], "skill");
    assert!(create_payload["powerups"].as_array().unwrap().len() >= 4);
    assert!(
        Path::new(create_payload["path"].as_str().unwrap())
            .join("tools/scout/powerup.yaml")
            .is_file()
    );

    sandbox
        .cmd()
        .args(["validate", "mcp-research"])
        .assert()
        .success();

    sandbox
        .cmd()
        .args([
            "tool",
            "run",
            "mcp-research",
            "scout",
            "--input",
            "question=Does MCP create?",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("question=Does MCP create?"));
}
