#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::{Path, PathBuf};

use powerup_core::{InputKind, InputSpec, Manifest, RunSpec};

pub const HELLO_YAML: &str = r#"name: hello-powerup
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
"#;

pub const HELLO_DOC: &str = "# hello-powerup\n\nSays hello to someone.\n";

pub fn write_files(root: &Path, manifest: &str, doc: &str) -> PathBuf {
    fs::create_dir_all(root).unwrap();
    fs::write(root.join("powerup.yaml"), manifest).unwrap();
    fs::write(root.join("POWERUP.md"), doc).unwrap();
    root.to_path_buf()
}

pub fn write_powerup(root: &Path, name: &str) -> PathBuf {
    write_files(
        root,
        &format!(
            r#"name: {name}
version: 0.1.0
description: A test powerup
author: ""
tags: []
inputs: []
run:
  command: "echo test"
"#
        ),
        &format!("# {name}\n\nA test powerup.\n"),
    )
}

pub fn manifest(name: &str, inputs: &str, command: &str) -> String {
    format!(
        r#"name: {name}
version: 2.3.4
description: A generated test powerup
author: ""
tags: []
inputs:
{inputs}
run:
  command: {command}
"#
    )
}

pub fn doc_for(name: &str) -> String {
    format!("# {name}\n\nDocumentation for {name}.\n")
}

pub fn string_input(name: &str, required: bool, default: Option<&str>) -> InputSpec {
    InputSpec {
        name: name.to_owned(),
        kind: InputKind::String,
        required,
        default: default.map(|value| serde_yaml::Value::String(value.to_owned())),
        description: String::new(),
        choices: Vec::new(),
    }
}

pub fn write_manifest(root: &Path, name: &str, command: &str, inputs: Vec<InputSpec>) -> PathBuf {
    let manifest = Manifest {
        name: name.to_owned(),
        version: "0.1.0".to_owned(),
        description: "A test powerup".to_owned(),
        author: String::new(),
        tags: Vec::new(),
        category: String::new(),
        inputs,
        wasm: None,
        flow: None,
        run: Some(RunSpec {
            command: command.to_owned(),
            ..RunSpec::default()
        }),
        kind: powerup_core::PowerupKind::Executable,
        sandbox: false,
        permissions: None,
    };
    let yaml = serde_yaml::to_string(&manifest).unwrap();
    write_files(root, &yaml, &doc_for(name))
}
