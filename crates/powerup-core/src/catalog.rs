//! Repository catalog scanning.
//!
//! A catalog is a directory tree of powerups, commonly `./powerups/<category>/<name>`.
//! Unlike a registry, a catalog is local: it holds the source directories, so
//! `powerup catalog` can inspect every manifest and documentation file without
//! building archives.

use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::model::MANIFEST_FILE;
use crate::validate::LoadedPowerup;

/// Maximum category nesting understood by the scanner.
pub const MAX_CATALOG_DEPTH: usize = 8;

/// One valid powerup found in a catalog.
#[derive(Debug, Clone)]
pub struct CatalogEntry {
    pub powerup: LoadedPowerup,
    /// Explicit `category` from the manifest, or the first folder below the
    /// catalog root, or `uncategorized`.
    pub category: String,
}

impl CatalogEntry {
    pub fn name(&self) -> &str {
        self.powerup.name()
    }

    pub fn version(&self) -> &str {
        self.powerup.version()
    }

    pub fn description(&self) -> &str {
        self.powerup.description()
    }

    pub fn kind(&self) -> &'static str {
        self.powerup.manifest().kind.as_str()
    }

    pub fn tags(&self) -> &[String] {
        self.powerup.tags()
    }

    pub fn path(&self) -> &Path {
        self.powerup.root()
    }

    pub fn doc_path(&self) -> PathBuf {
        self.powerup.doc_path()
    }
}

/// A directory that looked like a powerup but could not be loaded, or a
/// duplicate name.
#[derive(Debug)]
pub struct CatalogProblem {
    pub path: PathBuf,
    pub error: Error,
}

/// The result of scanning a catalog tree.
#[derive(Debug, Default)]
pub struct Catalog {
    pub root: PathBuf,
    pub entries: Vec<CatalogEntry>,
    pub problems: Vec<CatalogProblem>,
}

impl Catalog {
    /// Scans `root` recursively. A missing root is an empty catalog.
    pub fn scan(root: &Path) -> Result<Self> {
        let root = if root.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            root.to_path_buf()
        };
        let mut catalog = Self {
            root: root.clone(),
            entries: Vec::new(),
            problems: Vec::new(),
        };
        if !root.exists() {
            return Ok(catalog);
        }
        walk(&root, &root, 0, &mut catalog)?;
        catalog.entries.sort_by(|left, right| {
            left.category
                .cmp(&right.category)
                .then_with(|| left.name().cmp(right.name()))
        });

        let mut unique: Vec<CatalogEntry> = Vec::new();
        let mut seen: std::collections::BTreeMap<String, PathBuf> =
            std::collections::BTreeMap::new();
        for entry in catalog.entries.drain(..) {
            if let Some(first) = seen.get(entry.name()) {
                catalog.problems.push(CatalogProblem {
                    path: entry.path().to_path_buf(),
                    error: Error::DuplicatePowerup {
                        name: entry.name().to_owned(),
                        first: first.clone(),
                        second: entry.path().to_path_buf(),
                    },
                });
            } else {
                seen.insert(entry.name().to_owned(), entry.path().to_path_buf());
                unique.push(entry);
            }
        }
        catalog.entries = unique;
        Ok(catalog)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn categories(&self) -> std::collections::BTreeMap<String, usize> {
        let mut counts = std::collections::BTreeMap::new();
        for entry in &self.entries {
            *counts.entry(entry.category.clone()).or_insert(0) += 1;
        }
        counts
    }

    /// A human catalog, grouped by category and suitable for `CATALOG.md`.
    pub fn to_markdown(&self) -> String {
        let mut output = String::from("# Powerup Library\n\n");
        let categories = self.categories();
        output.push_str(&format!(
            "{} powerups across {} categories.\n\n",
            self.len(),
            categories.len()
        ));
        for (category, count) in categories {
            output.push_str(&format!("## {category} ({count})\n\n"));
            output.push_str("| Powerup | Version | Kind | Description |\n");
            output.push_str("| --- | --- | --- | --- |\n");
            for entry in self
                .entries
                .iter()
                .filter(|entry| entry.category == category)
            {
                let description = entry.description().replace('|', "\\|").replace('\n', " ");
                let link = entry
                    .path()
                    .strip_prefix(&self.root)
                    .map(|path| path.join("POWERUP.md").display().to_string())
                    .unwrap_or_else(|_| format!("{}/POWERUP.md", entry.name()))
                    .replace('\\', "/");
                output.push_str(&format!(
                    "| [`{}`]({link}) | {} | {} | {} |\n",
                    entry.name(),
                    entry.version(),
                    entry.kind(),
                    description
                ));
            }
            output.push('\n');
        }
        if !self.problems.is_empty() {
            output.push_str("## Problems\n\n");
            for problem in &self.problems {
                output.push_str(&format!(
                    "- `{}`: {}\n",
                    problem.path.display(),
                    problem.error
                ));
            }
        }
        output
    }
}

fn walk(root: &Path, dir: &Path, depth: usize, catalog: &mut Catalog) -> Result<()> {
    if depth > MAX_CATALOG_DEPTH {
        return Ok(());
    }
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
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        let file_type = entry.file_type().map_err(|source| Error::Inspect {
            path: path.clone(),
            source,
        })?;
        if !file_type.is_dir() {
            continue;
        }
        if path.join(MANIFEST_FILE).is_file() {
            match LoadedPowerup::load(&path) {
                Ok(powerup) => {
                    let category = effective_category(root, &path, powerup.category());
                    let powerup = powerup.with_category(&category);
                    catalog.entries.push(CatalogEntry { powerup, category });
                }
                Err(error) => catalog.problems.push(CatalogProblem { path, error }),
            }
        } else {
            walk(root, &path, depth + 1, catalog)?;
        }
    }
    Ok(())
}

fn effective_category(root: &Path, path: &Path, declared: &str) -> String {
    if !declared.is_empty() && declared != "uncategorized" {
        return declared.to_owned();
    }
    let Ok(relative) = path.strip_prefix(root) else {
        return "uncategorized".to_owned();
    };
    let components: Vec<_> = relative
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .collect();
    if components.len() >= 2 {
        components[0].to_owned()
    } else {
        "uncategorized".to_owned()
    }
}
