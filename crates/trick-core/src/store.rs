use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

use tracing::warn;

use crate::error::{Error, Result};
use crate::model::MANIFEST_FILE;
use crate::paths::Paths;
use crate::validate::{LoadedTrick, validate_name};

/// Where a trick was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    /// `./tricks` next to the project the user is working in.
    Local,
    /// `~/.trick/tricks`.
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

/// A valid trick plus the scope it was discovered in.
#[derive(Debug, Clone)]
pub struct ListedTrick {
    pub trick: LoadedTrick,
    pub scope: Scope,
}

impl ListedTrick {
    pub fn name(&self) -> &str {
        self.trick.name()
    }

    pub fn version(&self) -> &str {
        self.trick.version()
    }

    pub fn description(&self) -> &str {
        self.trick.description()
    }

    pub fn path(&self) -> &Path {
        self.trick.root()
    }
}

/// A directory that looked like a trick but failed to load.
#[derive(Debug)]
pub struct DiscoveryProblem {
    pub path: PathBuf,
    pub scope: Scope,
    pub error: Error,
}

/// Result of scanning the local and user trick folders.
#[derive(Debug, Default)]
pub struct Discovery {
    pub tricks: Vec<ListedTrick>,
    pub problems: Vec<DiscoveryProblem>,
}

impl Discovery {
    pub fn is_empty(&self) -> bool {
        self.tricks.is_empty()
    }

    pub fn len(&self) -> usize {
        self.tricks.len()
    }
}

/// The installed trick in a successful installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallOutcome {
    pub name: String,
    pub target: PathBuf,
    pub replaced: bool,
}

/// Filesystem-backed storage for tricks.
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

    /// Scans both scopes. Invalid tricks are reported, not fatal.
    pub fn discover(&self) -> Result<Discovery> {
        let mut discovery = Discovery::default();
        scan_dir(&self.paths.local_tricks_dir(), Scope::Local, &mut discovery)?;
        scan_dir(&self.paths.user_tricks_dir(), Scope::User, &mut discovery)?;
        discovery.tricks.sort_by(|left, right| {
            left.name()
                .cmp(right.name())
                .then(left.scope.cmp(&right.scope))
        });
        tracing::debug!(
            local = %self.paths.local_tricks_dir().display(),
            user = %self.paths.user_tricks_dir().display(),
            tricks = discovery.tricks.len(),
            problems = discovery.problems.len(),
            "discovered tricks"
        );
        Ok(discovery)
    }

    /// Resolves a trick by name (local first, then installed) or by path.
    pub fn resolve(&self, target: &str) -> Result<LoadedTrick> {
        let as_path = Path::new(target);
        if as_path.is_absolute() {
            return LoadedTrick::load(as_path);
        }

        let looks_like_path =
            target.contains('/') || target.contains('\\') || target.starts_with('.');
        if looks_like_path {
            return LoadedTrick::load(&self.paths.project_dir().join(as_path));
        }

        if let Err(reason) = validate_name(target) {
            return Err(Error::InvalidName {
                name: target.to_owned(),
                reason,
            });
        }

        let mut searched = Vec::new();
        for scope_dir in [self.paths.local_tricks_dir(), self.paths.user_tricks_dir()] {
            let candidate = scope_dir.join(target);
            searched.push(candidate.clone());
            if candidate.exists() {
                return LoadedTrick::load(&candidate);
            }
        }

        // `trick new` writes ./<name>, so let a freshly created trick run by name.
        let nearby = self.paths.project_dir().join(target);
        searched.push(nearby.clone());
        if nearby.exists() {
            return LoadedTrick::load(&nearby);
        }

        Err(Error::TrickNotFound {
            name: target.to_owned(),
            searched: searched
                .iter()
                .map(|path| format!("`{}`", path.display()))
                .collect::<Vec<_>>()
                .join(", "),
        })
    }

    /// Copies a validated trick into `~/.trick/tricks/<name>`.
    pub fn install(&self, source: &Path, force: bool) -> Result<InstallOutcome> {
        let trick = LoadedTrick::load(source)?;
        let name = trick.name().to_owned();
        let tricks_dir = self.paths.user_tricks_dir();
        fs::create_dir_all(&tricks_dir).map_err(|source| Error::CreateDir {
            path: tricks_dir.clone(),
            source,
        })?;

        let target = tricks_dir.join(&name);
        let existed = target.exists();
        if existed && !force {
            return Err(Error::InstallExists { name, path: target });
        }

        let staging = unique_path(&tricks_dir, &format!(".{name}.install"));
        fs::create_dir(&staging).map_err(|source| Error::CreateDir {
            path: staging.clone(),
            source,
        })?;

        if let Err(error) = copy_dir_contents(trick.root(), &staging) {
            remove_path_best_effort(&staging);
            return Err(error);
        }

        let backup = if existed {
            let backup = unique_path(&tricks_dir, &format!(".{name}.backup"));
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
        })
    }
}

fn scan_dir(dir: &Path, scope: Scope, discovery: &mut Discovery) -> Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(source) => {
            return Err(Error::Inspect {
                path: dir.to_path_buf(),
                source,
            });
        }
    };

    for entry in entries {
        let entry = entry.map_err(|source| Error::Inspect {
            path: dir.to_path_buf(),
            source,
        })?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        let is_dir = fs::metadata(&path)
            .map(|metadata| metadata.is_dir())
            .unwrap_or(false);
        if !is_dir || !path.join(MANIFEST_FILE).is_file() {
            continue;
        }

        match LoadedTrick::load(&path) {
            Ok(trick) => discovery.tricks.push(ListedTrick { trick, scope }),
            Err(error) => discovery
                .problems
                .push(DiscoveryProblem { path, scope, error }),
        }
    }

    Ok(())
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
