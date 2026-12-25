use std::path::{Path, PathBuf};

use anyhow::Result;
use powerup_core::Store;
use powerup_core::signing::{generate_key, read_key};
use serde_json::json;

use crate::style::Printer;
use crate::util;

fn key_path(store: &Store, key: Option<&Path>) -> PathBuf {
    key.map(Path::to_path_buf)
        .unwrap_or_else(|| store.paths().default_key_path())
}

pub fn generate(
    store: &Store,
    output: Option<&Path>,
    force: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let path = key_path(store, output);
    let public_key = generate_key(&path, force)?;

    if json_output {
        util::print_json(&json!({
            "path": path.display().to_string(),
            "publicKey": public_key,
            "algorithm": "ed25519",
        }))?;
        return Ok(0);
    }

    outln!(
        "{} generated {}",
        printer.sparkle(),
        printer.accent_bold(path.display().to_string())
    );
    outln!("  {} {public_key}", printer.bold("public key:"));
    outln!(
        "  {} keep this file private; publish the public key, not the key file",
        printer.dim("note:")
    );
    Ok(0)
}

pub fn show(store: &Store, key: Option<&Path>, printer: Printer, json_output: bool) -> Result<u8> {
    let path = key_path(store, key);
    let signing_key = read_key(&path)?;
    let public_key = signing_key.verifying_key();
    let public_hex = public_key
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();

    if json_output {
        util::print_json(&json!({
            "path": path.display().to_string(),
            "publicKey": public_hex,
            "algorithm": "ed25519",
        }))?;
        return Ok(0);
    }

    outln!("{} {public_hex}", printer.bold("public key:"));
    outln!(
        "  {} {}",
        printer.bold("private key:"),
        printer.dim(path.display().to_string())
    );
    Ok(0)
}
