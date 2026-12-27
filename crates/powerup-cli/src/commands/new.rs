use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use powerup_core::{
    FlowSpec, FlowStep, Manifest, PowerupKind, RunSpec, SkillFrontmatter, WasmSpec, validate_name,
};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(
    name: &str,
    skill: bool,
    flow: bool,
    wasm: bool,
    category: Option<&str>,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    if let Err(reason) = validate_name(name) {
        bail!("invalid powerup name `{name}`: {reason}");
    }
    if let Some(category) = category
        && let Err(reason) = validate_name(category)
    {
        bail!("invalid category `{category}`: {reason}");
    }

    let cwd = std::env::current_dir().context("could not determine the current directory")?;
    let root = cwd.join(name);
    if root.exists() {
        bail!(
            "`{}` already exists; choose another name or remove it first",
            root.display()
        );
    }

    fs::create_dir(&root).with_context(|| format!("could not create `{}`", root.display()))?;

    let description = if skill {
        format!("Instructions for {name}")
    } else if flow {
        format!("A new flow called {name}")
    } else if wasm {
        format!("A Rust WebAssembly powerup called {name}")
    } else {
        format!("A new powerup called {name}")
    };
    let wasm_artifact = format!("{}.wasm", name.replace('-', "_"));
    let manifest = Manifest {
        name: name.to_owned(),
        version: "0.1.0".to_owned(),
        description: description.clone(),
        author: String::new(),
        tags: Vec::new(),
        category: category.unwrap_or_default().to_owned(),
        inputs: Vec::new(),
        wasm: wasm.then(|| WasmSpec {
            artifact: wasm_artifact.clone(),
            source: "src/lib.rs".to_owned(),
            timeout_seconds: Some(30),
        }),
        flow: flow.then(|| FlowSpec {
            steps: vec![
                FlowStep {
                    id: "greet".to_owned(),
                    description: "Print the first line.".to_owned(),
                    command: Some(format!("echo Hello from {name}!")),
                    ..FlowStep::default()
                },
                FlowStep {
                    id: "finish".to_owned(),
                    description: "Print the closing line.".to_owned(),
                    command: Some("echo Flow complete.".to_owned()),
                    ..FlowStep::default()
                },
            ],
            output: "{{steps.greet.stdout}}{{steps.finish.stdout}}".to_owned(),
        }),
        run: if skill || flow || wasm {
            None
        } else {
            Some(RunSpec {
                command: format!("echo Hello from {name}!"),
                ..RunSpec::default()
            })
        },
        kind: if skill {
            PowerupKind::Skill
        } else if flow {
            PowerupKind::Flow
        } else {
            PowerupKind::Executable
        },
        sandbox: false,
        permissions: None,
    };

    let yaml = manifest
        .to_yaml_string()
        .context("could not serialize the new powerup.yaml")?;
    let doc = if skill {
        skill_documentation(name, &description)?
    } else if flow {
        flow_documentation(name, &description)?
    } else if wasm {
        wasm_documentation(name, &description, &wasm_artifact)?
    } else {
        documentation(name, &description)?
    };

    if let Err(error) = write_files(&root, &yaml, &doc, (!skill).then_some(name)) {
        let _ = fs::remove_dir_all(&root);
        return Err(error);
    }
    if wasm {
        if let Err(error) = write_wasm_files(&root, name, &wasm_artifact)
            .and_then(|_| super::build::compile(&root, &manifest).map(|_| ()))
        {
            let _ = fs::remove_dir_all(&root);
            return Err(error);
        }
        let _ = fs::remove_dir_all(root.join("target"));
    }

    if json_output {
        util::print_json(&json!({
            "name": name,
            "path": root.display().to_string(),
            "kind": if skill {
                "skill"
            } else if flow {
                "flow"
            } else {
                "executable"
            },
            "category": category,
            "files": {
                "manifest": root.join("powerup.yaml").display().to_string(),
                "doc": root.join("POWERUP.md").display().to_string(),
                "test": (!skill).then(|| root.join("tests/hello.yaml").display().to_string()),
                "wasm": wasm.then(|| root.join(&wasm_artifact).display().to_string()),
            },
        }))?;
        return Ok(0);
    }

    outln!(
        "{} created {} in {}",
        printer.sparkle(),
        printer.accent_bold(name),
        printer.dim(format!("./{name}"))
    );
    outln!(
        "  {} {}",
        printer.bold("next:"),
        printer.accent(format!("cd {name}"))
    );
    outln!(
        "  {} {}",
        printer.bold("then:"),
        printer.accent("powerup validate .")
    );
    if skill {
        outln!("        {}", printer.accent(format!("powerup show {name}")));
        outln!(
            "        {}",
            printer.accent(format!("powerup export skill {name}"))
        );
    } else {
        outln!("        {}", printer.accent(format!("powerup test {name}")));
        outln!("        {}", printer.accent(format!("powerup run {name}")));
        if wasm {
            outln!(
                "  {} {}",
                printer.bold("source:"),
                printer.accent("src/lib.rs")
            );
        }
        if flow {
            outln!(
                "        {}",
                printer.accent(format!("powerup show {name}  # inspect steps"))
            );
        }
    }

    Ok(0)
}

fn write_files(root: &Path, yaml: &str, doc: &str, test_name: Option<&str>) -> Result<()> {
    fs::write(root.join("powerup.yaml"), yaml)
        .with_context(|| format!("could not write `{}`", root.join("powerup.yaml").display()))?;
    fs::write(root.join("POWERUP.md"), doc)
        .with_context(|| format!("could not write `{}`", root.join("POWERUP.md").display()))?;
    if let Some(name) = test_name {
        let tests = root.join("tests");
        fs::create_dir(&tests)
            .with_context(|| format!("could not create `{}`", tests.display()))?;
        fs::write(
            tests.join("hello.yaml"),
            format!(
                "name: generated greeting\nexpect:\n  exit_code: 0\n  stdout_contains:\n    - \"Hello from {name}!\"\n"
            ),
        )
        .with_context(|| {
            format!(
                "could not write `{}`",
                tests.join("hello.yaml").display()
            )
        })?;
    }
    Ok(())
}

fn write_wasm_files(root: &Path, name: &str, artifact: &str) -> Result<()> {
    let source_dir = root.join("src");
    fs::create_dir(&source_dir)
        .with_context(|| format!("could not create `{}`", source_dir.display()))?;
    fs::write(
        root.join("Cargo.toml"),
        format!(
            "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[lib]\ncrate-type = [\"cdylib\"]\n\n[profile.release]\nopt-level = \"s\"\nlto = true\nstrip = true\n"
        ),
    )
    .with_context(|| format!("could not write `{}`", root.join("Cargo.toml").display()))?;
    fs::write(source_dir.join("lib.rs"), wasm_source(name))
        .with_context(|| format!("could not write `{}`", source_dir.join("lib.rs").display()))?;
    let _ = artifact;
    Ok(())
}

fn wasm_source(name: &str) -> String {
    let response =
        format!("{{\"stdout\":\"Hello from {name}!\\n\",\"stderr\":\"\",\"exit_code\":0}}");
    format!(
        r#"//! Generated by `powerup new --wasm`.
use std::alloc::{{alloc, Layout}};

static OUTPUT: &str = {response:?};

#[unsafe(no_mangle)]
pub extern "C" fn powerup_alloc(len: u32) -> u32 {{
    if len == 0 {{
        return 0;
    }}
    let Ok(layout) = Layout::from_size_align(len as usize, 1) else {{
        return 0;
    }};
    (unsafe {{ alloc(layout) }}) as u32
}}

#[unsafe(no_mangle)]
pub extern "C" fn powerup_run(_pointer: u32, _length: u32) -> i32 {{
    0
}}

#[unsafe(no_mangle)]
pub extern "C" fn powerup_output_ptr() -> u32 {{
    OUTPUT.as_ptr() as u32
}}

#[unsafe(no_mangle)]
pub extern "C" fn powerup_output_len() -> u32 {{
    OUTPUT.len() as u32
}}
"#
    )
}

fn wasm_documentation(name: &str, description: &str, artifact: &str) -> Result<String> {
    Ok(format!(
        r#"# {name}

{description}

This powerup is a Rust guest compiled to WebAssembly. The host passes a JSON
request and reads a JSON response; the guest imports no host functions, so it
cannot open files, use the network or spawn processes.

## Quick start

```sh
powerup build .
powerup test .
powerup run {name}
```

## Inputs

This starter has no inputs. Add entries under `inputs:` in `powerup.yaml`, then
read them from the request in `src/lib.rs`.

## Implementation

- `Cargo.toml` builds a `cdylib` for `wasm32-unknown-unknown`.
- `src/lib.rs` exports `powerup_alloc`, `powerup_run`, `powerup_output_ptr` and
  `powerup_output_len`.
- `{artifact}` is the checked-in build artifact used by `powerup run`.

Rebuild after editing the source:

```sh
powerup build .
```
"#
    ))
}

fn documentation(name: &str, description: &str) -> Result<String> {
    let frontmatter = SkillFrontmatter::new(name, description);
    let yaml = serde_yaml::to_string(&frontmatter)
        .context("could not serialize the POWERUP.md frontmatter")?;
    Ok(format!(
        r#"---
{yaml}---

# {name}

{description}

## What it does

Prints a friendly greeting. Change `run.command` in `powerup.yaml` to make the powerup
do something useful, and keep this file in sync so people and agents know what it does.

## Inputs

This powerup has no inputs yet. Declare one in `powerup.yaml`, give it a default, then
use `{{{{input_name}}}}` inside `run.command`.

## Usage

```sh
powerup validate .
powerup test .
powerup run {name}
```

## Notes

`powerup run {name}` looks in `./powerups` first and then `~/.powerup/powerups`. Use
`powerup install .` to make this powerup available from any project.
"#
    ))
}

fn flow_documentation(name: &str, description: &str) -> Result<String> {
    let frontmatter = SkillFrontmatter::new(name, description);
    let yaml = serde_yaml::to_string(&frontmatter)
        .context("could not serialize the POWERUP.md frontmatter")?;
    Ok(format!(
        r#"---
{yaml}---

# {name}

{description}

## What it does

Runs two command steps in order and returns their combined output. Each step can
read the output of earlier steps with `{{{{steps.<id>.stdout}}}}`.

## Flow

The scaffold has a `greet` step and a `finish` step. Edit `flow.steps` in
`powerup.yaml` to add more steps, run child powerups with `powerup: <name>`, or
skip a step with `when`.

## Usage

```sh
powerup validate .
powerup test .
powerup run {name}
powerup show {name}
```

## Notes

A step may declare either `command` or `powerup`, never both. Use
`continue_on_error: true` when a later step should still run after a failure.
"#
    ))
}

fn skill_documentation(name: &str, description: &str) -> Result<String> {
    let frontmatter = SkillFrontmatter::new(name, description);
    let yaml = serde_yaml::to_string(&frontmatter)
        .context("could not serialize the POWERUP.md frontmatter")?;
    Ok(format!(
        r#"---
{yaml}---

# {name}

{description}

## When to use

Use this skill when the task matches the description above. Drop this directory into
an Agent Skills aware tool, or run `powerup export skill {name}` to produce a
`SKILL.md` directory.

## Workflow

1. Read the task and identify the concrete artifact or decision it needs.
2. Follow the checklist below, using any supporting files in `references/`.
3. Keep changes focused, explain trade-offs, and state assumptions explicitly.
4. Return a short summary with the result and any follow-up work.

## Checklist

- Confirm the scope and success criteria before changing anything.
- Prefer existing project conventions over new ones.
- Call out risks, missing information and validation steps.
- Do not invent facts; quote commands and files you actually inspected.

## Supporting files

Add reusable checklists to `references/` and automation to `scripts/`. Put small
executable capabilities under `tools/`; create one with `powerup tool new {name} <tool>`.
All supporting directories are copied by `powerup export skill` and included in
`powerup pack`.
"#
    ))
}
