use std::path::{Path, PathBuf};

use anyhow::Result;
use powerup_core::pack;
use powerup_core::signing::{signature_path, verify_file};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub fn run(
    path: &Path,
    expected: Option<&str>,
    signature: Option<&Path>,
    public_key: Option<&str>,
    require_signature: bool,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let outcome = pack::verify(path, expected)?;

    let default_signature = signature_path(path);
    let signature_file: Option<PathBuf> = match signature {
        Some(path) => Some(path.to_path_buf()),
        None if default_signature.is_file() => Some(default_signature),
        None => None,
    };
    if (require_signature || public_key.is_some()) && signature_file.is_none() {
        anyhow::bail!(
            "no signature sidecar found for `{}`; sign it with `powerup sign {}` or pass --signature",
            path.display(),
            path.display()
        );
    }
    let verified_signature = match &signature_file {
        Some(signature_file) => Some(verify_file(path, signature_file, public_key)?),
        None => None,
    };

    if json_output {
        util::print_json(&json!({
            "path": outcome.path.display().to_string(),
            "checksum": outcome.checksum,
            "checksumPath": outcome.checksum_path.map(|path| path.display().to_string()),
            "verified": true,
            "signature": verified_signature.as_ref().map(|signature| json!({
                "path": signature_file.as_ref().map(|path| path.display().to_string()),
                "publicKey": signature.public_key,
                "algorithm": signature.algorithm,
                "verified": true,
            })),
        }))?;
        return Ok(0);
    }

    outln!(
        "{} verified {}",
        printer.sparkle(),
        printer.accent_bold(outcome.path.display().to_string())
    );
    outln!(
        "  {} sha256 {}",
        printer.bold("checksum:"),
        printer.dim(&outcome.checksum)
    );
    if let Some(signature) = verified_signature {
        outln!(
            "  {} ed25519 {}",
            printer.bold("signature:"),
            printer.dim(&signature.public_key)
        );
    }
    Ok(0)
}
