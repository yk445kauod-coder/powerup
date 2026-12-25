//! Ed25519 signatures for portable powerup packs.
//!
//! A signature sidecar lives next to an archive and is JSON so that it can be
//! inspected, stored in a registry, and verified with standard tools.

use std::fs;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Suffix used for the signature sidecar.
pub const SIGNATURE_SUFFIX: &str = ".sig";
/// Algorithm name written into signature sidecars.
pub const ALGORITHM: &str = "ed25519";

/// A detached signature over an archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SignatureFile {
    pub algorithm: String,
    /// Lowercase hex-encoded 32-byte Ed25519 public key.
    pub public_key: String,
    /// Lowercase hex-encoded 64-byte Ed25519 signature.
    pub signature: String,
}

impl SignatureFile {
    pub fn verifying_key(&self) -> Result<VerifyingKey> {
        parse_public_key(&self.public_key)
    }

    pub fn signature_value(&self) -> Result<Signature> {
        let bytes = decode_hex(&self.signature).map_err(|reason| Error::SignatureInvalid {
            reason: format!("signature is not valid hex: {reason}"),
        })?;
        let bytes: [u8; 64] = bytes.try_into().map_err(|_| Error::SignatureInvalid {
            reason: "signature must decode to 64 bytes".to_owned(),
        })?;
        Ok(Signature::from_bytes(&bytes))
    }
}

/// Returns the conventional signature path for an archive.
pub fn signature_path(pack: &Path) -> PathBuf {
    let mut name = pack.as_os_str().to_os_string();
    name.push(SIGNATURE_SUFFIX);
    PathBuf::from(name)
}

/// Generates a key and writes the private key as lowercase hex.
///
/// Returns the public key so callers can print it for a registry or teammate.
pub fn generate_key(path: &Path, force: bool) -> Result<String> {
    if path.exists() && !force {
        return Err(Error::KeyExists {
            path: path.to_path_buf(),
        });
    }
    let mut secret = [0_u8; 32];
    OsRng.fill_bytes(&mut secret);
    let signing = SigningKey::from_bytes(&secret);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|source| Error::CreateDir {
            path: parent.to_path_buf(),
            source,
        })?;
    }
    fs::write(path, format!("{}\n", encode_hex(&signing.to_bytes()))).map_err(|source| {
        Error::Write {
            path: path.to_path_buf(),
            source,
        }
    })?;
    restrict_key_permissions(path)?;
    Ok(encode_hex(signing.verifying_key().as_bytes()))
}

/// Reads a private key from a hex file.
pub fn read_key(path: &Path) -> Result<SigningKey> {
    let text = fs::read_to_string(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let bytes = decode_hex(text.trim()).map_err(|reason| Error::KeyInvalid {
        path: path.to_path_buf(),
        reason: format!("private key is not valid hex: {reason}"),
    })?;
    let bytes: [u8; 32] = bytes.try_into().map_err(|_| Error::KeyInvalid {
        path: path.to_path_buf(),
        reason: "private key must decode to 32 bytes".to_owned(),
    })?;
    Ok(SigningKey::from_bytes(&bytes))
}

/// Signs the archive at `pack`, writing `<pack>.sig` unless `output` is given.
pub fn sign_file(
    pack: &Path,
    key_path: &Path,
    output: Option<&Path>,
    force: bool,
) -> Result<SignatureFile> {
    if !pack.is_file() {
        return Err(Error::PathNotFound {
            path: pack.to_path_buf(),
        });
    }
    let output = output
        .map(Path::to_path_buf)
        .unwrap_or_else(|| signature_path(pack));
    if output.exists() && !force {
        return Err(Error::SignatureExists { path: output });
    }
    let key = read_key(key_path)?;
    let data = fs::read(pack).map_err(|source| Error::Read {
        path: pack.to_path_buf(),
        source,
    })?;
    let signature = key.sign(&data);
    let sidecar = SignatureFile {
        algorithm: ALGORITHM.to_owned(),
        public_key: encode_hex(key.verifying_key().as_bytes()),
        signature: encode_hex(&signature.to_bytes()),
    };
    let json = serde_json::to_string_pretty(&sidecar).map_err(|error| Error::SignatureInvalid {
        reason: format!("could not serialize signature: {error}"),
    })?;
    fs::write(&output, format!("{json}\n")).map_err(|source| Error::Write {
        path: output,
        source,
    })?;
    Ok(sidecar)
}

/// Verifies a detached signature. If `expected_public_key` is provided, the
/// signer must match it; otherwise only the mathematical signature is checked.
pub fn verify_file(
    pack: &Path,
    signature_path: &Path,
    expected_public_key: Option<&str>,
) -> Result<SignatureFile> {
    if !pack.is_file() {
        return Err(Error::PathNotFound {
            path: pack.to_path_buf(),
        });
    }
    let text = fs::read_to_string(signature_path).map_err(|source| Error::Read {
        path: signature_path.to_path_buf(),
        source,
    })?;
    let sidecar: SignatureFile =
        serde_json::from_str(&text).map_err(|error| Error::SignatureInvalid {
            reason: format!("could not parse signature file: {error}"),
        })?;
    let data = fs::read(pack).map_err(|source| Error::Read {
        path: pack.to_path_buf(),
        source,
    })?;
    verify_bytes(&data, &sidecar, expected_public_key)?;
    Ok(sidecar)
}

/// Verifies a signature over bytes, optionally pinning the signer key.
pub fn verify_bytes(
    data: &[u8],
    sidecar: &SignatureFile,
    expected_public_key: Option<&str>,
) -> Result<()> {
    if sidecar.algorithm != ALGORITHM {
        return Err(Error::SignatureInvalid {
            reason: format!(
                "unsupported signature algorithm `{}`; expected `{ALGORITHM}`",
                sidecar.algorithm
            ),
        });
    }
    let verifying_key = sidecar.verifying_key()?;
    if let Some(expected) = expected_public_key {
        let expected_key = parse_public_key(expected)?;
        if expected_key.as_bytes() != verifying_key.as_bytes() {
            return Err(Error::SignatureKeyMismatch {
                expected: encode_hex(expected_key.as_bytes()),
                actual: sidecar.public_key.clone(),
            });
        }
    }
    let signature = sidecar.signature_value()?;
    verifying_key
        .verify(data, &signature)
        .map_err(|_| Error::SignatureInvalid {
            reason: "signature does not match the supplied data".to_owned(),
        })?;
    Ok(())
}

/// Parses a hex public key, accepting an optional `ed25519:` prefix.
pub fn parse_public_key(text: &str) -> Result<VerifyingKey> {
    let text = text.trim();
    let text = text.strip_prefix("ed25519:").unwrap_or(text);
    let bytes = decode_hex(text).map_err(|reason| Error::SignatureInvalid {
        reason: format!("public key is not valid hex: {reason}"),
    })?;
    let bytes: [u8; 32] = bytes.try_into().map_err(|_| Error::SignatureInvalid {
        reason: "public key must decode to 32 bytes".to_owned(),
    })?;
    VerifyingKey::from_bytes(&bytes).map_err(|error| Error::SignatureInvalid {
        reason: format!("public key is invalid: {error}"),
    })
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn decode_hex(text: &str) -> std::result::Result<Vec<u8>, String> {
    let text = text.trim();
    if text.len() % 2 != 0 {
        return Err("hex string has an odd length".to_owned());
    }
    let mut bytes = Vec::with_capacity(text.len() / 2);
    let raw = text.as_bytes();
    let mut index = 0;
    while index < raw.len() {
        let high = hex_nibble(raw[index])?;
        let low = hex_nibble(raw[index + 1])?;
        bytes.push((high << 4) | low);
        index += 2;
    }
    Ok(bytes)
}

fn hex_nibble(byte: u8) -> std::result::Result<u8, String> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        _ => Err(format!("`{}` is not a hex digit", char::from(byte))),
    }
}

#[cfg(unix)]
fn restrict_key_permissions(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = fs::metadata(path)
        .map_err(|source| Error::Read {
            path: path.to_path_buf(),
            source,
        })?
        .permissions();
    permissions.set_mode(0o600);
    fs::set_permissions(path, permissions).map_err(|source| Error::Write {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(not(unix))]
fn restrict_key_permissions(_path: &Path) -> Result<()> {
    Ok(())
}
