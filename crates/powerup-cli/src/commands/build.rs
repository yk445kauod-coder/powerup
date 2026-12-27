use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use powerup_core::Manifest;

use crate::style::Printer;
use crate::util;

struct Target {
    root: PathBuf,
    manifest: Manifest,
}

pub fn run(store: &powerup_core::Store, target: &str, printer: Printer, json: bool) -> Result<u8> {
    let target = resolve(store, target)?;
    let artifact = compile(&target.root, &target.manifest)?;
    let validation = powerup_core::validate_path(&target.root)?;
    if !validation.is_valid() {
        let messages = validation
            .issues
            .iter()
            .map(|issue| issue.message.as_str())
            .collect::<Vec<_>>()
            .join("; ");
        bail!("built artifact did not validate: {messages}");
    }
    let size = std::fs::metadata(&artifact)
        .map(|metadata| metadata.len())
        .unwrap_or(0);
    if json {
        util::print_json(&serde_json::json!({
            "name": target.manifest.name,
            "artifact": artifact.display().to_string(),
            "bytes": size,
        }))?;
    } else {
        outln!(
            "{} built {} ({} bytes)",
            printer.green("✓"),
            artifact.display(),
            size
        );
    }
    Ok(0)
}

pub(crate) fn compile(root: &Path, manifest: &Manifest) -> Result<PathBuf> {
    let Some(spec) = manifest.wasm.as_ref() else {
        bail!(
            "powerup `{}` has no wasm section; add `wasm.artifact` and `wasm.source`",
            manifest.name
        );
    };
    if spec.source.trim().is_empty() {
        bail!(
            "powerup `{}` has no wasm.source; set it to the .rs file to compile",
            manifest.name
        );
    }
    let source = root.join(&spec.source);
    if !source.is_file() {
        bail!("wasm.source `{}` was not found", source.display());
    }
    let cargo_manifest = root.join("Cargo.toml");
    if !cargo_manifest.is_file() {
        bail!(
            "powerup `{}` has no Cargo.toml next to wasm.source; add one for the Rust guest",
            manifest.name
        );
    }
    let target_dir = root.join("target");
    let status = std::process::Command::new("cargo")
        .arg("build")
        .arg("--manifest-path")
        .arg(&cargo_manifest)
        .arg("--target")
        .arg("wasm32-unknown-unknown")
        .arg("--release")
        .arg("--target-dir")
        .arg(&target_dir)
        .status()
        .context("could not start cargo; install a Rust toolchain with the wasm32-unknown-unknown target")?;
    if !status.success() {
        bail!("cargo build failed for `{}`", manifest.name);
    }
    let artifact = root.join(&spec.artifact);
    let built = find_wasm(&target_dir, &artifact)?;
    if built != artifact {
        if let Some(parent) = artifact.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("could not create `{}`", parent.display()))?;
        }
        std::fs::copy(&built, &artifact).with_context(|| {
            format!(
                "could not copy built wasm from `{}` to `{}`",
                built.display(),
                artifact.display()
            )
        })?;
    }
    Ok(artifact)
}

fn resolve(store: &powerup_core::Store, target: &str) -> Result<Target> {
    let path = Path::new(target);
    if path.exists() {
        let (root, manifest_path) = if path.is_file() {
            let root = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
            (root, path.to_path_buf())
        } else {
            (path.to_path_buf(), path.join("powerup.yaml"))
        };
        let text = std::fs::read_to_string(&manifest_path)
            .with_context(|| format!("could not read `{}`", manifest_path.display()))?;
        let manifest = Manifest::from_yaml_str(&text)
            .with_context(|| format!("could not parse `{}`", manifest_path.display()))?;
        return Ok(Target { root, manifest });
    }
    let powerup = store.resolve(target)?;
    Ok(Target {
        root: powerup.root().to_path_buf(),
        manifest: powerup.manifest().clone(),
    })
}

fn find_wasm(target_dir: &Path, artifact: &Path) -> Result<PathBuf> {
    let release = target_dir.join("wasm32-unknown-unknown").join("release");
    if let Some(name) = artifact.file_name()
        && release.join(name).is_file()
    {
        return Ok(release.join(name));
    }
    let mut candidates = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&release) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) == Some("wasm") {
                candidates.push(path);
            }
        }
    }
    candidates.sort();
    candidates
        .pop()
        .ok_or_else(|| anyhow::anyhow!("cargo produced no .wasm file in `{}`", release.display()))
}
