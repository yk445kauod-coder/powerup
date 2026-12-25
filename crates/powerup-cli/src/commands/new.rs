use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use powerup_core::{Manifest, PowerupKind, RunSpec, SkillFrontmatter, validate_name};

use crate::style::Printer;

pub fn run(name: &str, printer: Printer) -> Result<u8> {
    if let Err(reason) = validate_name(name) {
        bail!("invalid powerup name `{name}`: {reason}");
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

    let manifest = Manifest {
        name: name.to_owned(),
        version: "0.1.0".to_owned(),
        description: format!("A new powerup called {name}"),
        author: String::new(),
        tags: Vec::new(),
        inputs: Vec::new(),
        run: Some(RunSpec {
            command: format!("echo Hello from {name}!"),
        }),
        kind: PowerupKind::Executable,
    };

    let yaml = manifest
        .to_yaml_string()
        .context("could not serialize the new powerup.yaml")?;
    let doc = documentation(name, &manifest.description)?;

    if let Err(error) = write_files(&root, &yaml, &doc) {
        let _ = fs::remove_dir_all(&root);
        return Err(error);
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
    outln!("        {}", printer.accent(format!("powerup run {name}")));

    Ok(0)
}

fn write_files(root: &Path, yaml: &str, doc: &str) -> Result<()> {
    fs::write(root.join("powerup.yaml"), yaml)
        .with_context(|| format!("could not write `{}`", root.join("powerup.yaml").display()))?;
    fs::write(root.join("POWERUP.md"), doc)
        .with_context(|| format!("could not write `{}`", root.join("POWERUP.md").display()))?;
    Ok(())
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
powerup run {name}
```

## Notes

`powerup run {name}` looks in `./powerups` first and then `~/.powerup/powerups`. Use
`powerup install .` to make this powerup available from any project.
"#
    ))
}
