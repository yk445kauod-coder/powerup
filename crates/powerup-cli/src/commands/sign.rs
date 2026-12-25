use std::path::{Path, PathBuf};

use anyhow::Result;
use powerup_core::Store;
use powerup_core::signing::{sign_file, signature_path};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(
    store: &Store,
    path: &Path,
    key: Option<&Path>,
    output: Option<&Path>,
    force: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let key_path: PathBuf = key
        .map(Path::to_path_buf)
        .unwrap_or_else(|| store.paths().default_key_path());
    if !key_path.is_file() {
        anyhow::bail!(
            "signing key `{}` was not found; run `powerup key generate` first",
            key_path.display()
        );
    }
    let sidecar = sign_file(path, &key_path, output, force)?;
    let signature_file = output
        .map(Path::to_path_buf)
        .unwrap_or_else(|| signature_path(path));

    if json_output {
        util::print_json(&json!({
            "path": path.display().to_string(),
            "signaturePath": signature_file.display().to_string(),
            "publicKey": sidecar.public_key,
            "algorithm": sidecar.algorithm,
        }))?;
        return Ok(0);
    }

    outln!(
        "{} signed {}",
        printer.sparkle(),
        printer.accent_bold(path.display().to_string())
    );
    outln!(
        "  {} {}",
        printer.bold("signature:"),
        printer.dim(signature_file.display().to_string())
    );
    outln!(
        "  {} {}",
        printer.bold("public key:"),
        printer.dim(&sidecar.public_key)
    );
    Ok(0)
}
