use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use trick_core::{Manifest, RunSpec, validate_name};

use crate::style::Printer;

pub fn run(name: &str, printer: Printer) -> Result<u8> {
    if let Err(reason) = validate_name(name) {
        bail!("invalid trick name `{name}`: {reason}");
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
        description: format!("A new trick called {name}"),
        author: String::new(),
        tags: Vec::new(),
        inputs: Vec::new(),
        run: RunSpec {
            command: format!("echo Hello from {name}!"),
        },
    };

    let yaml = manifest
        .to_yaml_string()
        .context("could not serialize the new trick.yaml")?;
    let doc = documentation(name, &manifest.description);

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
        printer.accent("trick validate .")
    );
    outln!("        {}", printer.accent(format!("trick run {name}")));

    Ok(0)
}

fn write_files(root: &Path, yaml: &str, doc: &str) -> Result<()> {
    fs::write(root.join("trick.yaml"), yaml)
        .with_context(|| format!("could not write `{}`", root.join("trick.yaml").display()))?;
    fs::write(root.join("TRICK.md"), doc)
        .with_context(|| format!("could not write `{}`", root.join("TRICK.md").display()))?;
    Ok(())
}

fn documentation(name: &str, description: &str) -> String {
    format!(
        r#"# {name}

{description}

## What it does

Prints a friendly greeting. Change `run.command` in `trick.yaml` to make the trick
do something useful, and keep this file in sync so people and agents know what it does.

## Inputs

This trick has no inputs yet. Declare one in `trick.yaml`, give it a default, then
use `{{{{input_name}}}}` inside `run.command`.

## Usage

```sh
trick validate .
trick run {name}
```

## Notes

`trick run {name}` looks in `./tricks` first and then `~/.trick/tricks`. Use
`trick install .` to make this trick available from any project.
"#
    )
}
