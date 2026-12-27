use std::env;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

/// Folder created in the user's home directory.
pub const BASE_DIR_NAME: &str = ".powerup";
/// Project-local folder that `powerup list` scans.
pub const PROJECT_DIR_NAME: &str = "powerups";
/// Optional override for tests, containers and CI.
pub const HOME_ENV: &str = "POWERUP_HOME";

/// Resolved storage locations for powerups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    base_dir: PathBuf,
    project_dir: PathBuf,
}

impl Paths {
    pub fn new(base_dir: impl Into<PathBuf>, project_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
            project_dir: project_dir.into(),
        }
    }

    /// Uses `POWERUP_HOME` when set, otherwise `<home>/.powerup`.
    /// Local powerups are always read from `./powerups` in the current directory.
    pub fn discover() -> Result<Self> {
        let base_dir = user_base_dir()?;
        let project_dir = env::current_dir().map_err(Error::CurrentDir)?;
        Ok(Self::new(base_dir, project_dir))
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn project_dir(&self) -> &Path {
        &self.project_dir
    }

    pub fn user_powerups_dir(&self) -> PathBuf {
        self.base_dir.join(PROJECT_DIR_NAME)
    }

    pub fn keys_dir(&self) -> PathBuf {
        self.base_dir.join("keys")
    }

    pub fn default_key_path(&self) -> PathBuf {
        self.keys_dir().join("default.key")
    }

    pub fn local_powerups_dir(&self) -> PathBuf {
        self.project_dir.join(PROJECT_DIR_NAME)
    }

    pub fn user_capabilities_dir(&self) -> PathBuf {
        self.base_dir.join("capabilities")
    }

    pub fn local_capabilities_dir(&self) -> PathBuf {
        self.project_dir.join("capabilities")
    }
}

/// Returns the base storage directory without touching the filesystem.
pub fn user_base_dir() -> Result<PathBuf> {
    match env::var_os(HOME_ENV) {
        Some(value) if value.is_empty() => Err(Error::EmptyHomeOverride),
        Some(value) => Ok(PathBuf::from(value)),
        None => dirs::home_dir()
            .map(|home| home.join(BASE_DIR_NAME))
            .ok_or(Error::HomeDir),
    }
}
