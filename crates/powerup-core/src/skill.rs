//! Import and export Agent Skills (`SKILL.md`) as powerups.

use std::fs;
use std::path::{Path, PathBuf};

use crate::doc::{PowerupDoc, SkillFrontmatter};
use crate::error::{Error, Result};
use crate::model::{DOC_FILE, MANIFEST_FILE, Manifest, PowerupKind};
use crate::validate::{LoadedPowerup, validate_name};

/// A skill imported into a powerup directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillImport {
    pub name: String,
    pub root: PathBuf,
    pub manifest_path: PathBuf,
    pub doc_path: PathBuf,
}

/// A powerup exported as an Agent Skill directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillExport {
    pub name: String,
    pub root: PathBuf,
    pub skill_path: PathBuf,
}

/// Imports a `SKILL.md` file or a directory containing one.
///
/// The original `SKILL.md` becomes `POWERUP.md`, so frontmatter and supporting
/// files survive unchanged. A `powerup.yaml` with `kind: skill` is generated.
pub fn import_skill(source: &Path, target: &Path, force: bool) -> Result<SkillImport> {
    let (skill_file, source_dir) = resolve_source(source)?;
    let raw = fs::read_to_string(&skill_file).map_err(|source_error| Error::Read {
        path: skill_file.clone(),
        source: source_error,
    })?;
    let parsed = PowerupDoc::parse(&raw).map_err(|source_error| Error::Doc {
        path: skill_file.clone(),
        source: source_error,
    })?;
    let frontmatter =
        parsed
            .frontmatter
            .as_ref()
            .ok_or_else(|| Error::SkillFrontmatterMissing {
                path: skill_file.clone(),
            })?;

    validate_name(&frontmatter.name).map_err(|reason| Error::InvalidName {
        name: frontmatter.name.clone(),
        reason,
    })?;
    if frontmatter.description.trim().is_empty() {
        return Err(Error::SkillInvalid {
            path: skill_file.clone(),
            reason: "the skill description must not be empty".to_owned(),
        });
    }
    if let Some(source_dir) = &source_dir
        && target.starts_with(source_dir)
    {
        return Err(Error::SkillTargetInsideSource {
            path: source_dir.clone(),
        });
    }
    if target.exists() {
        if !force {
            return Err(Error::SkillTargetExists {
                path: target.to_path_buf(),
            });
        }
        remove_existing(target)?;
    }

    fs::create_dir_all(target).map_err(|source_error| Error::CreateDir {
        path: target.to_path_buf(),
        source: source_error,
    })?;

    let result = (|| {
        if let Some(source_dir) = &source_dir {
            copy_skill_files(source_dir, target)?;
        }
        fs::write(target.join(DOC_FILE), &raw).map_err(|source_error| Error::Write {
            path: target.join(DOC_FILE),
            source: source_error,
        })?;

        let manifest = manifest_from_frontmatter(frontmatter);
        let yaml = manifest
            .to_yaml_string()
            .map_err(|source_error| Error::Yaml {
                path: target.join(MANIFEST_FILE),
                source: source_error,
            })?;
        fs::write(target.join(MANIFEST_FILE), yaml).map_err(|source_error| Error::Write {
            path: target.join(MANIFEST_FILE),
            source: source_error,
        })?;

        LoadedPowerup::load(target)?;
        Ok(())
    })();

    if let Err(error) = result {
        let _ = fs::remove_dir_all(target);
        return Err(error);
    }

    Ok(SkillImport {
        name: frontmatter.name.clone(),
        root: target.to_path_buf(),
        manifest_path: target.join(MANIFEST_FILE),
        doc_path: target.join(DOC_FILE),
    })
}

/// Exports a powerup as a portable `SKILL.md` directory.
///
/// A powerup that already has frontmatter keeps it verbatim. Older powerups get
/// frontmatter generated from `powerup.yaml`.
pub fn export_skill(powerup: &LoadedPowerup, target: &Path, force: bool) -> Result<SkillExport> {
    let source = powerup.root();
    if target.starts_with(source) {
        return Err(Error::SkillTargetInsideSource {
            path: source.to_path_buf(),
        });
    }
    if target.exists() {
        if !force {
            return Err(Error::SkillTargetExists {
                path: target.to_path_buf(),
            });
        }
        remove_existing(target)?;
    }

    fs::create_dir_all(target).map_err(|source_error| Error::CreateDir {
        path: target.to_path_buf(),
        source: source_error,
    })?;

    let result = (|| {
        for directory in ["scripts", "references", "assets", crate::tools::TOOLS_DIR] {
            let from = source.join(directory);
            if from.is_dir() {
                let to = target.join(directory);
                fs::create_dir(&to).map_err(|source_error| Error::CreateDir {
                    path: to.clone(),
                    source: source_error,
                })?;
                copy_dir_contents(&from, &to)?;
            }
        }

        let skill = skill_markdown(powerup)?;
        fs::write(target.join("SKILL.md"), skill).map_err(|source_error| Error::Write {
            path: target.join("SKILL.md"),
            source: source_error,
        })?;
        Ok(())
    })();

    if let Err(error) = result {
        let _ = fs::remove_dir_all(target);
        return Err(error);
    }

    Ok(SkillExport {
        name: powerup.name().to_owned(),
        root: target.to_path_buf(),
        skill_path: target.join("SKILL.md"),
    })
}

fn manifest_from_frontmatter(frontmatter: &SkillFrontmatter) -> Manifest {
    let version = frontmatter
        .metadata_value("version")
        .unwrap_or("0.1.0")
        .to_owned();
    let author = frontmatter
        .metadata_value("author")
        .unwrap_or("")
        .to_owned();
    let tags = frontmatter
        .metadata_value("tags")
        .map(|tags| {
            tags.split(',')
                .map(str::trim)
                .filter(|tag| !tag.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();

    Manifest {
        name: frontmatter.name.clone(),
        version,
        description: frontmatter.description.clone(),
        author,
        tags,
        category: String::new(),
        inputs: Vec::new(),
        flow: None,
        wasm: None,
        run: None,
        kind: PowerupKind::Skill,
        sandbox: false,
        permissions: None,
    }
}

fn skill_markdown(powerup: &LoadedPowerup) -> Result<String> {
    let raw = powerup.doc();
    let parsed = PowerupDoc::parse(raw).map_err(|source| Error::Doc {
        path: powerup.doc_path(),
        source,
    })?;

    if parsed.frontmatter.is_some() {
        return Ok(raw.to_owned());
    }

    let mut metadata = std::collections::BTreeMap::new();
    metadata.insert("version".to_owned(), powerup.version().to_owned());
    if !powerup.manifest().author.is_empty() {
        metadata.insert("author".to_owned(), powerup.manifest().author.clone());
    }
    let frontmatter = SkillFrontmatter {
        name: powerup.name().to_owned(),
        description: powerup.description().to_owned(),
        license: None,
        compatibility: None,
        metadata,
        allowed_tools: None,
    };
    let yaml = serde_yaml::to_string(&frontmatter).map_err(|source| Error::Yaml {
        path: powerup.doc_path(),
        source,
    })?;
    Ok(format!("---\n{yaml}---\n\n{raw}"))
}

fn resolve_source(source: &Path) -> Result<(PathBuf, Option<PathBuf>)> {
    let metadata = fs::metadata(source).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            Error::PathNotFound {
                path: source.to_path_buf(),
            }
        } else {
            Error::Inspect {
                path: source.to_path_buf(),
                source: error,
            }
        }
    })?;

    if metadata.is_file() {
        return Ok((source.to_path_buf(), None));
    }
    if !metadata.is_dir() {
        return Err(Error::PathNotFound {
            path: source.to_path_buf(),
        });
    }

    let file = source.join("SKILL.md");
    if !file.is_file() {
        return Err(Error::SkillFileMissing {
            path: source.to_path_buf(),
        });
    }
    Ok((file, Some(source.to_path_buf())))
}

fn copy_skill_files(source: &Path, target: &Path) -> Result<()> {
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
        if from.file_name().is_some_and(|name| name == "SKILL.md") {
            continue;
        }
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

fn remove_existing(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path).map_err(|source| Error::Inspect {
        path: path.to_path_buf(),
        source,
    })?;
    if metadata.is_dir() {
        fs::remove_dir_all(path).map_err(|source| Error::Remove {
            path: path.to_path_buf(),
            source,
        })
    } else {
        fs::remove_file(path).map_err(|source| Error::Remove {
            path: path.to_path_buf(),
            source,
        })
    }
}
