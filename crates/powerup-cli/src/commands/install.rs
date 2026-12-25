use std::fs;
use std::path::Path;

use anyhow::Result;
use powerup_core::remote::{download_pack, fetch_index, fetch_signature};
use powerup_core::{Store, pack, signing};
use serde_json::json;

use crate::style::Printer;
use crate::util;

pub struct InstallOptions<'a> {
    pub sha256: Option<&'a str>,
    pub registry: Option<&'a str>,
    pub version: Option<&'a str>,
    pub force: bool,
}

pub async fn run(
    store: &Store,
    target: &str,
    options: InstallOptions<'_>,
    printer: Printer,
    json_output: bool,
) -> Result<u8> {
    let InstallOptions {
        sha256,
        registry,
        version,
        force,
    } = options;
    let looks_like_path = target.contains('/')
        || target.contains('\\')
        || target.starts_with('.')
        || Path::new(target).exists();
    let is_url = target.contains("://");
    let registry_name = if !is_url && !looks_like_path && registry.is_some() {
        Some(target)
    } else {
        None
    };
    let mut source_label = target.to_owned();
    let mut signature_key: Option<String> = None;
    let mut verified_checksum = sha256.map(str::to_ascii_lowercase);
    let download = if is_url {
        Some(download_pack(target, sha256).await?)
    } else if let Some(name) = registry_name {
        let Some(registry_url) = registry else {
            anyhow::bail!("no registry configured; pass --registry or set POWERUP_REGISTRY");
        };
        let index = fetch_index(registry_url).await?;
        let entry = index.find(name, version).ok_or_else(|| {
            let available = index
                .powerups
                .iter()
                .map(|entry| format!("{}@{}", entry.name, entry.version))
                .collect::<Vec<_>>()
                .join(", ");
            anyhow::anyhow!(
                "powerup `{name}` was not found in `{registry_url}`; available: {}",
                if available.is_empty() {
                    "none"
                } else {
                    &available
                }
            )
        })?;
        let url = entry.resolve_download(registry_url)?;
        source_label = format!("{name}@{} from {registry_url}", entry.version);
        let download = download_pack(&url, Some(sha256.unwrap_or(&entry.sha256))).await?;
        if let Some(public_key) = &entry.public_key {
            let signature_url = entry.resolve_signature(registry_url)?.ok_or_else(|| {
                anyhow::anyhow!(
                    "registry entry `{name}` has a publicKey but no signature URL; refusing to install"
                )
            })?;
            let sidecar = fetch_signature(&signature_url).await?;
            let data = fs::read(&download.path)?;
            signing::verify_bytes(&data, &sidecar, Some(public_key))?;
            signature_key = Some(public_key.clone());
        }
        Some(download)
    } else {
        None
    };

    let path = download
        .as_ref()
        .map(|download| download.path.clone())
        .unwrap_or_else(|| Path::new(target).to_path_buf());
    if let Some(expected) = sha256
        && !is_url
        && registry_name.is_none()
    {
        if !pack::looks_like_pack(&path) {
            anyhow::bail!("--sha256 is only supported for pack archives and remote URLs");
        }
        pack::verify(&path, Some(expected))?;
        verified_checksum = Some(expected.to_ascii_lowercase());
    }

    if let Some(download) = &download {
        verified_checksum = Some(download.sha256.clone());
        let sidecar = pack::checksum_path(&download.path);
        let file_name = download
            .path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "pack.powerup.tar.gz".to_owned());
        fs::write(&sidecar, format!("{}  {file_name}\n", download.sha256))?;
    }

    let source_is_archive = pack::looks_like_pack(&path);
    let outcome = if source_is_archive {
        store.install_archive(&path, force)?
    } else {
        store.install(&path, force)?
    };

    let installed = store.resolve(&outcome.name)?;
    if json_output {
        util::print_json(&json!({
            "name": outcome.name,
            "target": outcome.target.display().to_string(),
            "source": source_label,
            "replaced": outcome.replaced,
            "signedBy": signature_key,
            "kind": installed.manifest().kind.as_str(),
            "version": installed.version(),
            "skill": installed.manifest().is_skill(),
            "checksum": outcome.checksum.clone().or(verified_checksum.clone()),
        }))?;
        return Ok(0);
    }

    let verb = if outcome.replaced {
        "replaced"
    } else {
        "installed"
    };
    outln!(
        "{} {} {} {}",
        printer.sparkle(),
        printer.accent_bold(verb),
        printer.accent_bold(&outcome.name),
        printer.dim(format!("at {}", outcome.target.display()))
    );
    if let Some(public_key) = &signature_key {
        outln!(
            "  {} ed25519 {}",
            printer.bold("signature:"),
            printer.dim(public_key)
        );
    }
    match outcome.checksum.as_ref().or(verified_checksum.as_ref()) {
        Some(checksum) => outln!(
            "  {} sha256 {}",
            printer.bold("verified:"),
            printer.dim(checksum)
        ),
        None if source_is_archive && verified_checksum.is_none() => outln!(
            "  {} no .sha256 sidecar; install was not checksum-verified",
            printer.yellow("warning:")
        ),
        None => {}
    }
    if installed.manifest().is_skill() {
        outln!(
            "  {} {}",
            printer.bold("show:"),
            printer.accent(format!("powerup show {}", outcome.name))
        );
        outln!(
            "  {} {}",
            printer.bold("export:"),
            printer.accent(format!("powerup export skill {}", outcome.name))
        );
    } else {
        outln!(
            "  {} {}",
            printer.bold("run:"),
            printer.accent(format!("powerup run {}", outcome.name))
        );
    }

    Ok(0)
}
