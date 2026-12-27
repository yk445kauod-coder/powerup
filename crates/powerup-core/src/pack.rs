//! Portable `.powerup.tar.gz` archives.
//!
//! Packs contain the two required powerup files plus every supporting file,
//! including `scripts/`, `references/`, `assets/`, `tests/` and fixtures. Extraction is deliberately strict: only
//! regular files and directories are accepted, paths may not escape the target
//! directory, and both entry count and uncompressed size are bounded.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Write};
use std::path::{Component, Path, PathBuf};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use sha2::{Digest, Sha256};
use tar::{Archive, Builder, EntryType, Header};

use crate::error::{Error, Result};
use crate::validate::LoadedPowerup;

/// Default suffix for a portable powerup pack.
pub const PACK_SUFFIX: &str = ".powerup.tar.gz";
/// Maximum number of entries accepted from an archive.
pub const MAX_ENTRIES: usize = 4096;
/// Maximum uncompressed bytes accepted from an archive.
pub const MAX_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackOutcome {
    pub path: PathBuf,
    pub name: String,
    pub version: String,
    pub files: usize,
    pub bytes: u64,
    pub checksum: String,
    pub checksum_path: PathBuf,
}

/// The result of verifying an archive against a SHA-256 checksum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyOutcome {
    pub path: PathBuf,
    pub checksum: String,
    pub checksum_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    File,
    Directory,
}

#[derive(Debug)]
struct EntryRecord {
    relative: PathBuf,
    kind: EntryKind,
    size: u64,
    mode: u32,
}

/// Returns whether a path looks like a portable pack rather than a directory.
pub fn looks_like_pack(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    name.ends_with(PACK_SUFFIX)
        || name.ends_with(".tar.gz")
        || name.ends_with(".tgz")
        || name.ends_with(".powerup")
}

/// Packs a validated powerup into a `.powerup.tar.gz` archive.
pub fn pack(source: &Path, output: &Path, force: bool) -> Result<PackOutcome> {
    let powerup = LoadedPowerup::load(source)?;
    let root = powerup.root();
    let mut entries = Vec::new();
    collect_entries(root, Path::new(""), &mut entries)?;

    // `powerup pack .` writes into the source directory. Never re-pack the
    // archive that is being replaced.
    let root_abs = std::path::absolute(root).map_err(|source| Error::Inspect {
        path: root.to_path_buf(),
        source,
    })?;
    let output_abs = std::path::absolute(output).map_err(|source| Error::Inspect {
        path: output.to_path_buf(),
        source,
    })?;
    if let Ok(relative) = output_abs.strip_prefix(&root_abs) {
        let relative = relative.to_path_buf();
        entries.retain(|entry| entry.relative != relative);
    }
    let checksum_file = checksum_path(output);
    let checksum_abs = std::path::absolute(&checksum_file).map_err(|source| Error::Inspect {
        path: checksum_file.clone(),
        source,
    })?;
    if let Ok(relative) = checksum_abs.strip_prefix(&root_abs) {
        let relative = relative.to_path_buf();
        entries.retain(|entry| entry.relative != relative);
    }

    if output.exists() && !force {
        return Err(Error::PackExists {
            path: output.to_path_buf(),
        });
    }
    if let Some(parent) = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|source| Error::CreateDir {
            path: parent.to_path_buf(),
            source,
        })?;
    }

    let file_name = output
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "powerup".to_owned());
    let temporary = output.with_file_name(format!(".{file_name}.tmp-{}", std::process::id()));

    let result = write_archive(root, &temporary, &entries);
    if let Err(error) = result {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    fs::rename(&temporary, output).map_err(|source| Error::Write {
        path: output.to_path_buf(),
        source,
    })?;

    let checksum = sha256_file(output)?;
    let checksum_file = checksum_path(output);
    let sidecar = format!("{checksum}  {file_name}\n");
    write_atomic(&checksum_file, sidecar.as_bytes())?;

    Ok(PackOutcome {
        path: output.to_path_buf(),
        name: powerup.name().to_owned(),
        version: powerup.version().to_owned(),
        files: entries
            .iter()
            .filter(|entry| entry.kind == EntryKind::File)
            .count(),
        bytes: entries.iter().map(|entry| entry.size).sum(),
        checksum,
        checksum_path: checksum_file,
    })
}

/// Returns the sidecar path used for an archive checksum.
pub fn checksum_path(archive: &Path) -> PathBuf {
    let mut name = archive.as_os_str().to_os_string();
    name.push(".sha256");
    PathBuf::from(name)
}

/// Verifies an archive against a supplied checksum or its `.sha256` sidecar.
pub fn verify(archive: &Path, expected: Option<&str>) -> Result<VerifyOutcome> {
    let sidecar = checksum_path(archive);
    let (expected, checksum_path) = match expected {
        Some(value) => (normalize_checksum(archive, value)?, None),
        None => {
            let raw = fs::read_to_string(&sidecar).map_err(|source| {
                if source.kind() == io::ErrorKind::NotFound {
                    Error::ChecksumMissing {
                        path: sidecar.clone(),
                    }
                } else {
                    Error::Read {
                        path: sidecar.clone(),
                        source,
                    }
                }
            })?;
            (parse_sidecar(archive, &raw)?, Some(sidecar.clone()))
        }
    };

    let actual = sha256_file(archive)?;
    if actual != expected {
        return Err(Error::ChecksumMismatch {
            path: archive.to_path_buf(),
            expected,
            actual,
        });
    }
    Ok(VerifyOutcome {
        path: archive.to_path_buf(),
        checksum: actual,
        checksum_path,
    })
}

/// Verifies a sidecar when one exists, otherwise returns `Ok(None)`.
pub fn verify_sidecar_if_present(archive: &Path) -> Result<Option<VerifyOutcome>> {
    if !checksum_path(archive).is_file() {
        return Ok(None);
    }
    verify(archive, None).map(Some)
}

fn parse_sidecar(archive: &Path, raw: &str) -> Result<String> {
    let first = raw
        .split_whitespace()
        .next()
        .ok_or_else(|| Error::ChecksumInvalid {
            path: checksum_path(archive),
            reason: "the file is empty".to_owned(),
        })?;
    normalize_checksum(archive, first)
}

fn normalize_checksum(archive: &Path, value: &str) -> Result<String> {
    let normalized = value.trim().to_ascii_lowercase();
    if normalized.len() != 64 || !normalized.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(Error::ChecksumInvalid {
            path: checksum_path(archive),
            reason: "expected 64 hexadecimal characters".to_owned(),
        });
    }
    Ok(normalized)
}

pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file = File::open(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "checksum".to_owned());
    let temporary = path.with_file_name(format!(".{file_name}.tmp-{}", std::process::id()));
    if let Err(source) = fs::write(&temporary, bytes) {
        let _ = fs::remove_file(&temporary);
        return Err(Error::Write {
            path: temporary,
            source,
        });
    }
    if path.exists() {
        fs::remove_file(path).map_err(|source| Error::Write {
            path: path.to_path_buf(),
            source,
        })?;
    }
    fs::rename(&temporary, path).map_err(|source| {
        let _ = fs::remove_file(&temporary);
        Error::Write {
            path: path.to_path_buf(),
            source,
        }
    })
}

/// Extracts a pack into an existing, empty directory.
///
/// The caller owns cleanup. Extraction fails on symlinks, hard links, absolute
/// paths, parent components, duplicate paths and oversized archives.
pub fn extract(archive: &Path, target: &Path) -> Result<()> {
    let file = File::open(archive).map_err(|source| Error::Read {
        path: archive.to_path_buf(),
        source,
    })?;
    let decoder = GzDecoder::new(BufReader::new(file));
    let mut archive_reader = Archive::new(decoder);
    let entries = archive_reader.entries().map_err(|source| Error::Read {
        path: archive.to_path_buf(),
        source,
    })?;

    let mut count = 0usize;
    let mut total = 0u64;
    for entry in entries {
        let mut entry = entry.map_err(|source| Error::Read {
            path: archive.to_path_buf(),
            source,
        })?;
        count += 1;
        if count > MAX_ENTRIES {
            return Err(Error::PackInvalid {
                path: archive.to_path_buf(),
                reason: format!("it contains more than {MAX_ENTRIES} entries"),
            });
        }

        let header = entry.header();
        let kind = header.entry_type();
        if kind.is_symlink()
            || kind.is_hard_link()
            || kind.is_fifo()
            || kind.is_character_special()
            || kind.is_block_special()
        {
            return Err(Error::UnsafeArchive {
                path: archive.to_path_buf(),
                reason: format!("entry type {kind:?} is not supported"),
            });
        }
        let is_dir = kind == EntryType::Directory;
        let is_file = kind == EntryType::Regular || kind == EntryType::Continuous;
        if !is_dir && !is_file {
            return Err(Error::UnsafeArchive {
                path: archive.to_path_buf(),
                reason: format!("entry type {kind:?} is not supported"),
            });
        }

        let relative = entry.path().map_err(|source| Error::Read {
            path: archive.to_path_buf(),
            source,
        })?;
        let relative = safe_relative_path(&relative).map_err(|reason| Error::UnsafeArchive {
            path: archive.to_path_buf(),
            reason: reason.to_owned(),
        })?;
        if relative.as_os_str().is_empty() {
            continue;
        }
        let destination = target.join(&relative);

        if is_dir {
            fs::create_dir_all(&destination).map_err(|source| Error::CreateDir {
                path: destination.clone(),
                source,
            })?;
            continue;
        }

        let size = header.size().map_err(|source| Error::Read {
            path: archive.to_path_buf(),
            source,
        })?;
        let mode = header.mode().unwrap_or(0o644);
        total = total
            .checked_add(size)
            .filter(|total| *total <= MAX_BYTES)
            .ok_or_else(|| Error::PackInvalid {
                path: archive.to_path_buf(),
                reason: format!("uncompressed content exceeds {MAX_BYTES} bytes"),
            })?;

        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent).map_err(|source| Error::CreateDir {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&destination)
            .map_err(|source| Error::Write {
                path: destination.clone(),
                source,
            })?;
        io::copy(&mut entry, &mut output).map_err(|source| Error::Write {
            path: destination.clone(),
            source,
        })?;
        output.flush().map_err(|source| Error::Write {
            path: destination.clone(),
            source,
        })?;
        set_mode(&destination, mode)?;
    }

    Ok(())
}

/// Derives a default file name for a pack.
pub fn default_file_name(name: &str, version: &str) -> String {
    format!("{name}-{version}{PACK_SUFFIX}")
}

fn collect_entries(root: &Path, relative: &Path, entries: &mut Vec<EntryRecord>) -> Result<()> {
    let directory = root.join(relative);
    let mut children = fs::read_dir(&directory)
        .map_err(|source| Error::Inspect {
            path: directory.clone(),
            source,
        })?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|source| Error::Inspect {
            path: directory.clone(),
            source,
        })?;
    children.sort_by_key(|entry| entry.file_name());

    for child in children {
        let name = child.file_name();
        if matches!(name.to_str(), Some(".git" | "target" | ".powerup-target")) {
            continue;
        }
        let path = child.path();
        let child_relative = relative.join(&name);
        let metadata = fs::symlink_metadata(&path).map_err(|source| Error::Inspect {
            path: path.clone(),
            source,
        })?;
        if metadata.file_type().is_symlink() {
            return Err(Error::UnsupportedSymlink { path });
        }
        if metadata.is_dir() {
            entries.push(EntryRecord {
                relative: child_relative.clone(),
                kind: EntryKind::Directory,
                size: 0,
                mode: 0o755,
            });
            collect_entries(root, &child_relative, entries)?;
        } else if metadata.is_file() {
            entries.push(EntryRecord {
                relative: child_relative,
                kind: EntryKind::File,
                size: metadata.len(),
                mode: file_mode(&metadata),
            });
        } else {
            return Err(Error::UnsupportedFileType { path });
        }
    }

    Ok(())
}

fn write_archive(root: &Path, output: &Path, entries: &[EntryRecord]) -> Result<()> {
    let file = File::create(output).map_err(|source| Error::Write {
        path: output.to_path_buf(),
        source,
    })?;
    let encoder = GzEncoder::new(BufWriter::new(file), Compression::default());
    let mut builder = Builder::new(encoder);

    for entry in entries {
        let mut header = Header::new_gnu();
        header.set_mtime(0);
        header.set_uid(0);
        header.set_gid(0);
        header.set_mode(entry.mode);
        let path = entry.relative.to_string_lossy().replace('\\', "/");
        header.set_path(&path).map_err(|source| Error::Write {
            path: output.to_path_buf(),
            source,
        })?;

        if entry.kind == EntryKind::Directory {
            header.set_entry_type(EntryType::Directory);
            header.set_size(0);
            header.set_cksum();
            builder
                .append(&header, io::empty())
                .map_err(|source| Error::Write {
                    path: output.to_path_buf(),
                    source,
                })?;
        } else {
            header.set_entry_type(EntryType::Regular);
            header.set_size(entry.size);
            header.set_cksum();
            let source_path = root.join(&entry.relative);
            let mut input = File::open(&source_path).map_err(|source| Error::Read {
                path: source_path,
                source,
            })?;
            builder
                .append(&header, &mut input)
                .map_err(|source| Error::Write {
                    path: output.to_path_buf(),
                    source,
                })?;
        }
    }

    builder.finish().map_err(|source| Error::Write {
        path: output.to_path_buf(),
        source,
    })?;
    let encoder = builder.into_inner().map_err(|source| Error::Write {
        path: output.to_path_buf(),
        source,
    })?;
    encoder.finish().map_err(|source| Error::Write {
        path: output.to_path_buf(),
        source,
    })?;
    Ok(())
}

fn safe_relative_path(path: &Path) -> std::result::Result<PathBuf, &'static str> {
    let mut safe = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => safe.push(part),
            Component::CurDir => {}
            Component::ParentDir => return Err("path contains `..`"),
            Component::RootDir | Component::Prefix(_) => return Err("path is absolute"),
        }
    }
    Ok(safe)
}

fn file_mode(metadata: &fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o777
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        0o644
    }
}

fn set_mode(path: &Path, mode: u32) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if mode & 0o111 == 0 { 0o644 } else { 0o755 };
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).map_err(|source| {
            Error::Write {
                path: path.to_path_buf(),
                source,
            }
        })?;
    }
    #[cfg(not(unix))]
    {
        let _ = (path, mode);
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use tempfile::tempdir;

    fn write_powerup(root: &Path) {
        fs::write(
            root.join("powerup.yaml"),
            "name: pack-test\nversion: 0.1.0\ndescription: Pack test\nrun:\n  command: echo hi\n",
        )
        .unwrap();
        fs::write(root.join("POWERUP.md"), "# pack-test\n\nPacks files.\n").unwrap();
        fs::create_dir(root.join("scripts")).unwrap();
        fs::write(root.join("scripts/run.sh"), "#!/bin/sh\necho hi\n").unwrap();
    }

    #[test]
    fn packs_and_extracts_a_powerup() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir(&source).unwrap();
        write_powerup(&source);
        let archive = temp.path().join("pack-test.powerup.tar.gz");

        let outcome = pack(&source, &archive, false).unwrap();
        assert_eq!(outcome.name, "pack-test");
        assert!(archive.is_file());

        let target = temp.path().join("target");
        fs::create_dir(&target).unwrap();
        extract(&archive, &target).unwrap();
        assert!(target.join("powerup.yaml").is_file());
        assert!(target.join("POWERUP.md").is_file());
        assert!(target.join("scripts/run.sh").is_file());
    }

    #[test]
    fn refuses_to_overwrite_without_force() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir(&source).unwrap();
        write_powerup(&source);
        let archive = temp.path().join("pack-test.powerup.tar.gz");
        pack(&source, &archive, false).unwrap();

        let error = pack(&source, &archive, false).unwrap_err();
        assert!(matches!(error, Error::PackExists { .. }), "{error}");
        pack(&source, &archive, true).unwrap();
    }

    #[test]
    fn writes_and_verifies_a_sha256_sidecar() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir(&source).unwrap();
        write_powerup(&source);
        let archive = temp.path().join("pack-test.powerup.tar.gz");

        let outcome = pack(&source, &archive, false).unwrap();
        assert_eq!(outcome.checksum.len(), 64);
        assert!(outcome.checksum_path.is_file());

        let verified = verify(&archive, None).unwrap();
        assert_eq!(verified.checksum, outcome.checksum);

        let sidecar = fs::read_to_string(outcome.checksum_path).unwrap();
        assert!(sidecar.starts_with(&outcome.checksum));
    }

    #[test]
    fn rejects_a_tampered_archive() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir(&source).unwrap();
        write_powerup(&source);
        let archive = temp.path().join("pack-test.powerup.tar.gz");
        pack(&source, &archive, false).unwrap();

        let mut bytes = fs::read(&archive).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 0xff;
        fs::write(&archive, bytes).unwrap();

        let error = verify(&archive, None).unwrap_err();
        assert!(matches!(error, Error::ChecksumMismatch { .. }), "{error}");
    }

    #[test]
    fn verifies_an_explicit_checksum_without_a_sidecar() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        fs::create_dir(&source).unwrap();
        write_powerup(&source);
        let archive = temp.path().join("pack-test.powerup.tar.gz");
        let outcome = pack(&source, &archive, false).unwrap();
        fs::remove_file(checksum_path(&archive)).unwrap();

        let verified = verify(&archive, Some(&outcome.checksum)).unwrap();
        assert_eq!(verified.checksum, outcome.checksum);
        assert!(verify(&archive, None).is_err());
    }

    #[test]
    fn does_not_pack_its_own_archive_or_sidecar() {
        let temp = tempdir().unwrap();
        write_powerup(temp.path());
        let archive = temp.path().join("pack-test.powerup.tar.gz");
        pack(temp.path(), &archive, false).unwrap();
        pack(temp.path(), &archive, true).unwrap();

        let target = temp.path().join("target");
        fs::create_dir(&target).unwrap();
        extract(&archive, &target).unwrap();
        assert!(!target.join("pack-test.powerup.tar.gz").exists());
        assert!(!target.join("pack-test.powerup.tar.gz.sha256").exists());
    }

    #[test]
    fn detects_pack_files() {
        let temp = tempdir().unwrap();
        let archive = temp.path().join("x.powerup.tar.gz");
        fs::write(&archive, b"not really a pack").unwrap();
        assert!(looks_like_pack(&archive));
        assert!(!looks_like_pack(temp.path()));
    }

    #[test]
    fn rejects_symlink_entries() {
        let temp = tempdir().unwrap();
        let archive = temp.path().join("bad.tar.gz");
        let file = File::create(&archive).unwrap();
        let encoder = GzEncoder::new(BufWriter::new(file), Compression::default());
        let mut builder = Builder::new(encoder);
        let mut header = Header::new_gnu();
        header.set_entry_type(EntryType::Symlink);
        header.set_size(0);
        header.set_mode(0o777);
        header.set_path("link").unwrap();
        header.set_link_name("/tmp/escape").unwrap();
        header.set_cksum();
        builder.append(&header, Cursor::new(Vec::new())).unwrap();
        builder.finish().unwrap();
        builder.into_inner().unwrap().finish().unwrap();

        let target = temp.path().join("target");
        fs::create_dir(&target).unwrap();
        let error = extract(&archive, &target).unwrap_err();
        assert!(matches!(error, Error::UnsafeArchive { .. }), "{error}");
    }
}
