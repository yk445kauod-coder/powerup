use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use powerup_core::{PowerupDoc, import_skill};

use crate::style::Printer;

pub fn run(path: &Path, output: Option<PathBuf>, force: bool, printer: Printer) -> Result<u8> {
    let target = match output {
        Some(output) => output,
        None => {
            let name = read_skill_name(path)?;
            std::env::current_dir()
                .context("could not determine the current directory")?
                .join(name)
        }
    };

    let outcome = import_skill(path, &target, force)?;
    outln!(
        "{} imported {} into {}",
        printer.sparkle(),
        printer.accent_bold(&outcome.name),
        printer.dim(outcome.root.display().to_string())
    );
    outln!(
        "  {} {}",
        printer.bold("show:"),
        printer.accent(format!("powerup show {}", outcome.name))
    );
    outln!(
        "  {} {}",
        printer.bold("install:"),
        printer.accent(format!("powerup install {}", outcome.root.display()))
    );
    Ok(0)
}

fn read_skill_name(path: &Path) -> Result<String> {
    let file = if path.is_dir() {
        path.join("SKILL.md")
    } else {
        path.to_path_buf()
    };
    let raw = fs::read_to_string(&file)
        .with_context(|| format!("could not read `{}`", file.display()))?;
    let doc = PowerupDoc::parse(&raw)
        .with_context(|| format!("invalid frontmatter in `{}`", file.display()))?;
    match doc.frontmatter {
        Some(frontmatter) => Ok(frontmatter.name),
        None => bail!(
            "`{}` has no YAML frontmatter; add name and description like a SKILL.md",
            file.display()
        ),
    }
}
