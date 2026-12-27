use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

use tracing::warn;

use crate::catalog::Catalog;
use crate::error::{Error, Result};
use crate::model::MANIFEST_FILE;
use crate::pack;
use crate::paths::Paths;
use crate::validate::{LoadedPowerup, validate_name};

/// Where a powerup was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    /// `./powerups` next to the project the user is working in.
    Local,
    /// `~/.powerup/powerups`.
    User,
}

impl Scope {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::User => "installed",
        }
    }
}

impl std::fmt::Display for Scope {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.label())
    }
}

/// A valid powerup plus the scope it was discovered in.
#[derive(Debug, Clone)]
pub struct ListedPowerup {
    pub powerup: LoadedPowerup,
    pub scope: Scope,
}

impl ListedPowerup {
    pub fn name(&self) -> &str {
        self.powerup.name()
    }

    pub fn version(&self) -> &str {
        self.powerup.version()
    }

    pub fn description(&self) -> &str {
        self.powerup.description()
    }

    pub fn path(&self) -> &Path {
        self.powerup.root()
    }
}

/// A directory that looked like a powerup but failed to load.
#[derive(Debug)]
pub struct DiscoveryProblem {
    pub path: PathBuf,
    pub scope: Scope,
    pub error: Error,
}

/// Result of scanning the local and user powerup folders.
#[derive(Debug, Default)]
pub struct Discovery {
    pub powerups: Vec<ListedPowerup>,
    pub problems: Vec<DiscoveryProblem>,
}

impl Discovery {
    pub fn is_empty(&self) -> bool {
        self.powerups.is_empty()
    }

    pub fn len(&self) -> usize {
        self.powerups.len()
    }
}

/// The installed powerup in a successful installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallOutcome {
    pub name: String,
    pub target: PathBuf,
    pub replaced: bool,
    /// Present when the source archive carried a verified SHA-256 checksum.
    pub checksum: Option<String>,
}

/// Filesystem-backed storage for powerups.
#[derive(Debug, Clone)]
pub struct Store {
    paths: Paths,
}

impl Store {
    pub fn new(paths: Paths) -> Self {
        Self { paths }
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    /// Scans both scopes recursively. Categories are folders below each scope,
    /// so `./powerups/security/threat-model` is discovered as `threat-model`.
    /// Invalid powerups are reported, not fatal.
    pub fn discover(&self) -> Result<Discovery> {
        let mut discovery = Discovery::default();
        for (dir, scope) in [
            (self.paths.local_powerups_dir(), Scope::Local),
            (self.paths.user_powerups_dir(), Scope::User),
        ] {
            let catalog = Catalog::scan(&dir)?;
            for entry in catalog.entries {
                discovery.powerups.push(ListedPowerup {
                    powerup: entry.powerup.with_category(&entry.category),
                    scope,
                });
            }
            for problem in catalog.problems {
                discovery.problems.push(DiscoveryProblem {
                    path: problem.path,
                    scope,
                    error: problem.error,
                });
            }
        }
        discovery.powerups.sort_by(|left, right| {
            left.name()
                .cmp(right.name())
                .then(left.scope.cmp(&right.scope))
        });
        tracing::debug!(
            local = %self.paths.local_powerups_dir().display(),
            user = %self.paths.user_powerups_dir().display(),
            powerups = discovery.powerups.len(),
            problems = discovery.problems.len(),
            "discovered powerups"
        );
        Ok(discovery)
    }

    /// Resolves a powerup by name (local first, then installed) or by path.
    pub fn resolve(&self, target: &str) -> Result<LoadedPowerup> {
        let as_path = Path::new(target);
        if as_path.is_absolute() {
            return LoadedPowerup::load(as_path);
        }

        let looks_like_path =
            target.contains('/') || target.contains('\\') || target.starts_with('.');
        if looks_like_path {
            let direct = self.paths.project_dir().join(as_path);
            if direct.exists() {
                return LoadedPowerup::load(&direct);
            }
            // Catalog paths may be written as `category/name`; resolve those
            // against the local and installed scopes without changing the
            // meaning of an existing project-relative path.
            for scope_dir in [
                self.paths.local_powerups_dir(),
                self.paths.user_powerups_dir(),
            ] {
                let candidate = scope_dir.join(as_path);
                if candidate.exists() {
                    return LoadedPowerup::load(&candidate);
                }
            }
            return LoadedPowerup::load(&direct);
        }

        if let Err(reason) = validate_name(target) {
            return Err(Error::InvalidName {
                name: target.to_owned(),
                reason,
            });
        }

        let mut searched = Vec::new();
        for scope_dir in [
            self.paths.local_powerups_dir(),
            self.paths.user_powerups_dir(),
        ] {
            let candidate = scope_dir.join(target);
            searched.push(candidate.clone());
            if candidate.exists() {
                return LoadedPowerup::load(&candidate);
            }
        }

        // `powerup new` writes ./<name>, so let a freshly created powerup run by name.
        let nearby = self.paths.project_dir().join(target);
        searched.push(nearby.clone());
        if nearby.exists() {
            return LoadedPowerup::load(&nearby);
        }

        // Catalog repositories may nest powerups by category. Fall back to a
        // recursive scan so `powerup run code-review` works from a repository root.
        if let Ok(discovery) = self.discover() {
            for scope in [Scope::Local, Scope::User] {
                if let Some(listed) = discovery
                    .powerups
                    .iter()
                    .find(|listed| listed.name() == target && listed.scope == scope)
                {
                    return Ok(listed.powerup.clone());
                }
            }
        }

        Err(Error::PowerupNotFound {
            name: target.to_owned(),
            searched: searched
                .iter()
                .map(|path| format!("`{}`", path.display()))
                .collect::<Vec<_>>()
                .join(", "),
        })
    }

    /// Copies a validated powerup into `~/.powerup/powerups/<name>`.
    pub fn install(&self, source: &Path, force: bool) -> Result<InstallOutcome> {
        let powerup = LoadedPowerup::load(source)?;
        let name = powerup.name().to_owned();
        let powerups_dir = self.paths.user_powerups_dir();
        fs::create_dir_all(&powerups_dir).map_err(|source| Error::CreateDir {
            path: powerups_dir.clone(),
            source,
        })?;

        let target = powerups_dir.join(&name);
        let existed = target.exists();
        if existed && !force {
            return Err(Error::InstallExists { name, path: target });
        }

        let staging = unique_path(&powerups_dir, &format!(".{name}.install"));
        fs::create_dir(&staging).map_err(|source| Error::CreateDir {
            path: staging.clone(),
            source,
        })?;

        if let Err(error) = copy_dir_contents(powerup.root(), &staging) {
            remove_path_best_effort(&staging);
            return Err(error);
        }

        let backup = if existed {
            let backup = unique_path(&powerups_dir, &format!(".{name}.backup"));
            if let Err(source) = fs::rename(&target, &backup) {
                remove_path_best_effort(&staging);
                return Err(Error::Copy {
                    from: target,
                    to: backup,
                    source,
                });
            }
            Some(backup)
        } else {
            None
        };

        if let Err(source) = fs::rename(&staging, &target) {
            if let Some(backup) = &backup
                && let Err(rollback) = fs::rename(backup, &target)
            {
                warn!(
                    "could not restore previous install from `{}`: {rollback}",
                    backup.display()
                );
            }
            remove_path_best_effort(&staging);
            return Err(Error::Copy {
                from: staging,
                to: target,
                source,
            });
        }

        if let Some(backup) = backup {
            remove_path_best_effort(&backup);
        }

        Ok(InstallOutcome {
            name,
            target,
            replaced: existed,
            checksum: None,
        })
    }

    /// Extracts a `.powerup.tar.gz` pack into a staging directory, validates it,
    /// then installs it with the same atomic path as a directory install.
    pub fn install_archive(&self, archive: &Path, force: bool) -> Result<InstallOutcome> {
        let verified = pack::verify_sidecar_if_present(archive)?;
        let powerups_dir = self.paths.user_powerups_dir();
        fs::create_dir_all(&powerups_dir).map_err(|source| Error::CreateDir {
            path: powerups_dir.clone(),
            source,
        })?;

        let staging = unique_path(&powerups_dir, ".powerup-extract");
        fs::create_dir(&staging).map_err(|source| Error::CreateDir {
            path: staging.clone(),
            source,
        })?;
        if let Err(error) = pack::extract(archive, &staging) {
            remove_path_best_effort(&staging);
            return Err(error);
        }
        let root = match pack_root(&staging) {
            Ok(root) => root,
            Err(error) => {
                remove_path_best_effort(&staging);
                return Err(error);
            }
        };
        let mut result = self.install(&root, force);
        remove_path_best_effort(&staging);
        if let Ok(outcome) = &mut result {
            outcome.checksum = verified.map(|value| value.checksum);
        }
        result
    }
}

fn pack_root(staging: &Path) -> Result<PathBuf> {
    if staging.join(MANIFEST_FILE).is_file() {
        return Ok(staging.to_path_buf());
    }
    let mut candidates = Vec::new();
    let entries = fs::read_dir(staging).map_err(|source| Error::Inspect {
        path: staging.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| Error::Inspect {
            path: staging.to_path_buf(),
            source,
        })?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path.is_dir() && path.join(MANIFEST_FILE).is_file() {
            candidates.push(path);
        }
    }
    match candidates.len() {
        1 => candidates.pop().ok_or_else(|| Error::PackInvalid {
            path: staging.to_path_buf(),
            reason: "the archive does not contain a powerup".to_owned(),
        }),
        _ => Err(Error::PackInvalid {
            path: staging.to_path_buf(),
            reason:
                "the archive must contain powerup.yaml at the root or in one top-level directory"
                    .to_owned(),
        }),
    }
}

fn copy_dir_contents(source: &Path, target: &Path) -> Result<()> {
    let entries = fs::read_dir(source).map_err(|error| Error::Inspect {
        path: source.to_path_buf(),
        source: error,
    })?;

    for entry in entries {
        let entry = entry.map_err(|error| Error::Inspect {
            path: source.to_path_buf(),
            source: error,
        })?;
        if matches!(
            entry.file_name().to_str(),
            Some("target" | ".powerup-target" | ".git")
        ) {
            continue;
        }
        let from = entry.path();
        let to = target.join(entry.file_name());
        let file_type = entry.file_type().map_err(|error| Error::Inspect {
            path: from.clone(),
            source: error,
        })?;

        if file_type.is_symlink() {
            return Err(Error::UnsupportedSymlink { path: from });
        }
        if file_type.is_dir() {
            fs::create_dir(&to).map_err(|error| Error::CreateDir {
                path: to.clone(),
                source: error,
            })?;
            copy_dir_contents(&from, &to)?;
        } else if file_type.is_file() {
            fs::copy(&from, &to).map_err(|error| Error::Copy {
                from: from.clone(),
                to: to.clone(),
                source: error,
            })?;
        } else {
            return Err(Error::UnsupportedFileType { path: from });
        }
    }

    Ok(())
}

fn unique_path(dir: &Path, prefix: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    dir.join(format!("{prefix}-{}-{nanos}", process::id()))
}

fn remove_path_best_effort(path: &Path) {
    let result = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => Err(error),
    };
    if let Err(error) = result {
        warn!("could not clean up `{}`: {error}", path.display());
    }
}
