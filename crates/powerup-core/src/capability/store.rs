use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::capability::model::{CAPABILITY_DOC_FILE, CAPABILITY_MANIFEST_FILE, CapabilityManifest};
use crate::error::{Error, Result};
use crate::paths::Paths;

/// A capability parsed from disk.
#[derive(Debug, Clone)]
pub struct LoadedCapability {
    root: PathBuf,
    manifest: CapabilityManifest,
    doc: String,
}

#[derive(Debug)]
pub struct CapabilityProblem {
    pub path: PathBuf,
    pub error: Error,
}

#[derive(Debug, Default)]
pub struct CapabilityDiscovery {
    pub capabilities: Vec<LoadedCapability>,
    pub problems: Vec<CapabilityProblem>,
}

impl CapabilityDiscovery {
    pub fn is_empty(&self) -> bool {
        self.capabilities.is_empty()
    }

    pub fn len(&self) -> usize {
        self.capabilities.len()
    }
}

#[derive(Debug, Clone)]
pub struct CapabilityStore {
    paths: Paths,
}

impl LoadedCapability {
    pub fn load(root: &Path) -> Result<Self> {
        if !root.is_dir() {
            return Err(Error::Read {
                path: root.to_path_buf(),
                source: std::io::Error::new(std::io::ErrorKind::NotFound, "not a directory"),
            });
        }
        let manifest_path = root.join(CAPABILITY_MANIFEST_FILE);
        if !manifest_path.is_file() {
            return Err(Error::ManifestMissing {
                dir: root.to_path_buf(),
                file: CAPABILITY_MANIFEST_FILE,
            });
        }
        let manifest_text = fs::read_to_string(&manifest_path).map_err(|source| Error::Read {
            path: manifest_path.clone(),
            source,
        })?;
        let manifest =
            CapabilityManifest::from_yaml_str(&manifest_text).map_err(|source| Error::Yaml {
                path: manifest_path,
                source,
            })?;
        let doc_path = root.join(CAPABILITY_DOC_FILE);
        if !doc_path.is_file() {
            return Err(Error::DocumentationMissing {
                dir: root.to_path_buf(),
            });
        }
        let doc = fs::read_to_string(&doc_path).map_err(|source| Error::Read {
            path: doc_path,
            source,
        })?;
        Ok(Self {
            root: root.to_path_buf(),
            manifest,
            doc,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn manifest(&self) -> &CapabilityManifest {
        &self.manifest
    }

    pub fn doc(&self) -> &str {
        &self.doc
    }

    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    pub fn manifest_path(&self) -> PathBuf {
        self.root.join(CAPABILITY_MANIFEST_FILE)
    }

    pub fn doc_path(&self) -> PathBuf {
        self.root.join(CAPABILITY_DOC_FILE)
    }
}

impl CapabilityStore {
    pub fn new(paths: Paths) -> Self {
        Self { paths }
    }

    pub fn paths(&self) -> &Paths {
        &self.paths
    }

    pub fn discover(&self) -> Result<CapabilityDiscovery> {
        let mut discovery = CapabilityDiscovery::default();
        let mut seen: BTreeMap<String, PathBuf> = BTreeMap::new();
        for root in [
            self.paths.local_capabilities_dir(),
            self.paths.user_capabilities_dir(),
        ] {
            for directory in capability_directories(&root)? {
                match LoadedCapability::load(&directory) {
                    Ok(capability) => {
                        let id = capability.id().to_owned();
                        if let Some(first) = seen.get(&id) {
                            discovery.problems.push(CapabilityProblem {
                                path: directory.clone(),
                                error: Error::DuplicatePowerup {
                                    name: id,
                                    first: first.clone(),
                                    second: directory,
                                },
                            });
                            continue;
                        }
                        seen.insert(id, capability.root.clone());
                        discovery.capabilities.push(capability);
                    }
                    Err(error) => discovery.problems.push(CapabilityProblem {
                        path: directory,
                        error,
                    }),
                }
            }
        }
        discovery
            .capabilities
            .sort_by(|left, right| left.id().cmp(right.id()));
        discovery
            .problems
            .sort_by(|left, right| left.path.cmp(&right.path));
        Ok(discovery)
    }

    pub fn resolve(&self, target: &str) -> Result<LoadedCapability> {
        let path_like = target.starts_with('.')
            || target.starts_with('/')
            || target.contains('/')
            || target.contains('\\');
        if path_like {
            let path = Path::new(target);
            if path.is_dir() {
                return LoadedCapability::load(path);
            }
            return Err(Error::CapabilityNotFound {
                name: target.to_owned(),
                searched: path.display().to_string(),
            });
        }

        crate::validate::validate_name(target).map_err(|reason| Error::InvalidName {
            name: target.to_owned(),
            reason,
        })?;
        let local = self.paths.local_capabilities_dir().join(target);
        if local.is_dir() {
            return LoadedCapability::load(&local);
        }
        let user = self.paths.user_capabilities_dir().join(target);
        if user.is_dir() {
            return LoadedCapability::load(&user);
        }
        Err(Error::CapabilityNotFound {
            name: target.to_owned(),
            searched: format!("{} and {}", local.display(), user.display()),
        })
    }
}

fn capability_directories(root: &Path) -> Result<Vec<PathBuf>> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    let entries = fs::read_dir(root).map_err(|source| Error::Read {
        path: root.to_path_buf(),
        source,
    })?;
    let mut directories = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| Error::Read {
            path: root.to_path_buf(),
            source,
        })?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let file_type = entry.file_type().map_err(|source| Error::Read {
            path: entry.path(),
            source,
        })?;
        if file_type.is_dir() {
            directories.push(entry.path());
        }
    }
    directories.sort();
    Ok(directories)
}
