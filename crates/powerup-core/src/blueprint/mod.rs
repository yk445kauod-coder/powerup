//! Built-in deep blueprints and a safe project builder.

mod builtin;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{Error, Result};
use crate::model::MANIFEST_FILE;
use crate::validate::{validate_name, validate_path};

pub use builtin::{blueprint_ids, blueprints, find_blueprint};

/// One file in a blueprint. Paths are always relative to the generated root.
#[derive(Debug, Clone, Copy)]
pub struct BlueprintFile {
    pub path: &'static str,
    pub template: &'static str,
}

impl BlueprintFile {
    pub const fn new(path: &'static str, template: &'static str) -> Self {
        Self { path, template }
    }
}

/// The amount of judgement a blueprint expects from its user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlueprintLevel {
    Starter,
    Advanced,
    Expert,
}

impl BlueprintLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Starter => "starter",
            Self::Advanced => "advanced",
            Self::Expert => "expert",
        }
    }
}

impl std::fmt::Display for BlueprintLevel {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// What a generated blueprint creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlueprintShape {
    Powerup,
    Skill,
    Suite,
}

impl BlueprintShape {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Powerup => "powerup",
            Self::Skill => "skill",
            Self::Suite => "suite",
        }
    }
}

impl std::fmt::Display for BlueprintShape {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// One configurable value exposed by a blueprint.
#[derive(Debug, Clone, Copy)]
pub struct BlueprintInput {
    pub name: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub default: Option<&'static str>,
    pub choices: &'static [&'static str],
}

/// A complete built-in blueprint.
#[derive(Debug, Clone, Copy)]
pub struct Blueprint {
    pub id: &'static str,
    pub title: &'static str,
    pub tagline: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub tags: &'static [&'static str],
    pub level: BlueprintLevel,
    pub shape: BlueprintShape,
    pub default_description: &'static str,
    pub inputs: &'static [BlueprintInput],
    pub files: &'static [BlueprintFile],
    pub next: &'static [&'static str],
}

impl Blueprint {
    pub fn input(&self, name: &str) -> Option<&BlueprintInput> {
        self.inputs.iter().find(|input| input.name == name)
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(tag))
    }
}

/// Options for rendering a blueprint into a directory.
#[derive(Debug, Clone)]
pub struct BuildOptions {
    pub output: PathBuf,
    pub force: bool,
    pub description: Option<String>,
    pub author: Option<String>,
    pub category: Option<String>,
    pub vars: BTreeMap<String, String>,
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            output: PathBuf::from("."),
            force: false,
            description: None,
            author: None,
            category: None,
            vars: BTreeMap::new(),
        }
    }
}

/// The result of a successful blueprint build.
#[derive(Debug, Clone)]
pub struct BlueprintReport {
    pub blueprint: &'static str,
    pub name: String,
    pub title: String,
    pub path: PathBuf,
    pub shape: BlueprintShape,
    pub files: Vec<String>,
    pub powerups: Vec<String>,
    pub warnings: usize,
    pub next: Vec<String>,
}

/// Renders a blueprint into a new directory and validates every generated
/// powerup before replacing the destination.
pub fn build_blueprint(
    blueprint: &'static Blueprint,
    name: &str,
    options: &BuildOptions,
) -> Result<BlueprintReport> {
    if let Err(reason) = validate_name(name) {
        return Err(Error::InvalidName {
            name: name.to_owned(),
            reason,
        });
    }

    let values = build_values(blueprint, name, options)?;
    let parent = &options.output;
    fs::create_dir_all(parent).map_err(|source| Error::CreateDir {
        path: parent.clone(),
        source,
    })?;
    let target = parent.join(name);
    if target.exists() && !options.force {
        return Err(Error::BlueprintTargetExists { path: target });
    }

    let staging = unique_staging(parent, name);
    fs::create_dir(&staging).map_err(|source| Error::CreateDir {
        path: staging.clone(),
        source,
    })?;

    let result = (|| {
        let mut files = Vec::with_capacity(blueprint.files.len());
        for file in blueprint.files {
            let relative = safe_relative_path(file.path)?;
            let rendered = render_template(file, &values)?;
            let destination = staging.join(&relative);
            if let Some(directory) = destination.parent() {
                fs::create_dir_all(directory).map_err(|source| Error::CreateDir {
                    path: directory.to_path_buf(),
                    source,
                })?;
            }
            fs::write(&destination, rendered).map_err(|source| Error::Write {
                path: destination,
                source,
            })?;
            files.push(relative.display().to_string().replace('\\', "/"));
        }
        let warnings = validate_generated(&staging)?;
        let powerups = collect_manifest_roots(&staging)?;
        Ok((files, powerups, warnings))
    })();

    let (files, powerups, warnings) = match result {
        Ok(report) => report,
        Err(error) => {
            let _ = fs::remove_dir_all(&staging);
            return Err(error);
        }
    };

    let backup = if target.exists() {
        let backup = unique_backup(parent, name);
        if let Err(source) = fs::rename(&target, &backup) {
            let _ = fs::remove_dir_all(&staging);
            return Err(Error::Write {
                path: target,
                source,
            });
        }
        Some(backup)
    } else {
        None
    };
    if let Err(source) = fs::rename(&staging, &target) {
        let _ = fs::remove_dir_all(&staging);
        if let Some(backup) = &backup {
            let _ = fs::rename(backup, &target);
        }
        return Err(Error::Write {
            path: target,
            source,
        });
    }
    if let Some(backup) = backup {
        remove_path(&backup);
    }

    let mut next = Vec::with_capacity(blueprint.next.len());
    for step in blueprint.next {
        next.push(render_string(step, &values).unwrap_or_else(|_| (*step).to_owned()));
    }
    Ok(BlueprintReport {
        blueprint: blueprint.id,
        name: name.to_owned(),
        title: values
            .get("title")
            .cloned()
            .unwrap_or_else(|| name.to_owned()),
        path: target,
        shape: blueprint.shape,
        files,
        powerups,
        warnings,
        next,
    })
}

fn build_values(
    blueprint: &Blueprint,
    name: &str,
    options: &BuildOptions,
) -> Result<BTreeMap<String, String>> {
    let allowed = build_allowed(blueprint);
    for key in options.vars.keys() {
        if !allowed.contains_key(key.as_str()) {
            let accepted = allowed.keys().copied().collect::<Vec<_>>().join(", ");
            return Err(Error::BlueprintVariable {
                key: key.clone(),
                accepted,
            });
        }
    }

    let mut values = BTreeMap::new();
    for input in blueprint.inputs {
        let value = options
            .vars
            .get(input.name)
            .cloned()
            .or_else(|| input.default.map(ToOwned::to_owned))
            .unwrap_or_default();
        if !input.choices.is_empty()
            && !input
                .choices
                .iter()
                .any(|choice| choice.eq_ignore_ascii_case(&value))
        {
            return Err(Error::BlueprintVariable {
                key: input.name.to_owned(),
                accepted: input.choices.join(", "),
            });
        }
        values.insert(input.name.to_owned(), value);
    }

    values.insert("name".to_owned(), name.to_owned());
    values.insert(
        "title".to_owned(),
        options
            .vars
            .get("title")
            .cloned()
            .unwrap_or_else(|| humanize(name)),
    );
    values.insert(
        "version".to_owned(),
        options
            .vars
            .get("version")
            .cloned()
            .unwrap_or_else(|| "0.1.0".to_owned()),
    );
    values.insert(
        "description".to_owned(),
        options
            .description
            .clone()
            .or_else(|| options.vars.get("description").cloned())
            .unwrap_or_else(|| blueprint.default_description.to_owned()),
    );
    values.insert(
        "author".to_owned(),
        options
            .author
            .clone()
            .or_else(|| options.vars.get("author").cloned())
            .unwrap_or_default(),
    );
    values.insert(
        "category".to_owned(),
        options
            .category
            .clone()
            .or_else(|| options.vars.get("category").cloned())
            .unwrap_or_else(|| blueprint.category.to_owned()),
    );

    let keys = values.keys().cloned().collect::<Vec<_>>();
    for key in keys {
        let value = values.get(&key).cloned().unwrap_or_default();
        values.insert(format!("{key}_yaml"), yaml_quote(&value));
    }
    Ok(values)
}

fn build_allowed(blueprint: &Blueprint) -> BTreeMap<&'static str, ()> {
    let mut allowed = BTreeMap::new();
    for key in ["title", "version", "description", "author", "category"] {
        allowed.insert(key, ());
    }
    for input in blueprint.inputs {
        allowed.insert(input.name, ());
    }
    allowed
}

fn render_template(file: &BlueprintFile, values: &BTreeMap<String, String>) -> Result<String> {
    render_string(file.template, values).map_err(|reason| Error::BlueprintTemplate {
        file: file.path.to_owned(),
        reason,
    })
}

fn render_string(
    template: &str,
    values: &BTreeMap<String, String>,
) -> std::result::Result<String, String> {
    let mut output = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("<<") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find(">>") else {
            return Err("unterminated `<<` placeholder".to_owned());
        };
        let key = after[..end].trim();
        if key.is_empty() {
            return Err("empty `<<>>` placeholder".to_owned());
        }
        let Some(value) = values.get(key) else {
            return Err(format!(
                "unknown placeholder `<<{key}>>`; available: {}",
                values.keys().cloned().collect::<Vec<_>>().join(", ")
            ));
        };
        output.push_str(value);
        rest = &after[end + 2..];
    }
    output.push_str(rest);
    Ok(output)
}

fn safe_relative_path(path: &str) -> Result<PathBuf> {
    let candidate = Path::new(path);
    if candidate.as_os_str().is_empty() || candidate.is_absolute() {
        return Err(Error::BlueprintTemplate {
            file: path.to_owned(),
            reason: "blueprint file paths must be relative and non-empty".to_owned(),
        });
    }
    let mut safe = PathBuf::new();
    for component in candidate.components() {
        match component {
            Component::Normal(value) => safe.push(value),
            Component::CurDir
            | Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_) => {
                return Err(Error::BlueprintTemplate {
                    file: path.to_owned(),
                    reason: "blueprint file paths must not contain `.` or `..` components"
                        .to_owned(),
                });
            }
        }
    }
    if safe.as_os_str().is_empty() {
        return Err(Error::BlueprintTemplate {
            file: path.to_owned(),
            reason: "blueprint file path is empty".to_owned(),
        });
    }
    Ok(safe)
}

fn validate_generated(root: &Path) -> Result<usize> {
    let manifests = collect_manifests(root)?;
    if manifests.is_empty() {
        return Err(Error::BlueprintEmpty {
            path: root.to_path_buf(),
        });
    }
    let mut validated = BTreeSet::new();
    let mut warnings = 0;
    for manifest in &manifests {
        let Some(directory) = manifest.parent() else {
            continue;
        };
        if !validated.insert(directory.to_path_buf()) {
            continue;
        }
        let report = validate_path(directory)?;
        if !report.is_valid() {
            return Err(Error::BlueprintInvalid {
                path: directory.to_path_buf(),
                report,
            });
        }
        warnings += report.warning_count();
    }
    Ok(warnings)
}

fn collect_manifest_roots(root: &Path) -> Result<Vec<String>> {
    Ok(collect_manifests(root)?
        .iter()
        .filter_map(|path| {
            path.strip_prefix(root)
                .ok()
                .and_then(|relative| relative.parent())
                .map(|parent| parent.display().to_string().replace('\\', "/"))
        })
        .collect())
}

fn collect_manifests(root: &Path) -> Result<Vec<PathBuf>> {
    let mut manifests = Vec::new();
    walk_manifests(root, &mut manifests)?;
    manifests.sort();
    Ok(manifests)
}

fn walk_manifests(directory: &Path, manifests: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(directory).map_err(|source| Error::Inspect {
        path: directory.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| Error::Inspect {
            path: directory.to_path_buf(),
            source,
        })?;
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let file_type = entry.file_type().map_err(|source| Error::Inspect {
            path: entry.path(),
            source,
        })?;
        if file_type.is_dir() {
            walk_manifests(&entry.path(), manifests)?;
        } else if file_type.is_file() && name == MANIFEST_FILE {
            manifests.push(entry.path());
        }
    }
    Ok(())
}

fn remove_path(path: &Path) {
    let _ = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
}

fn unique_backup(parent: &Path, name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    for attempt in 0..100 {
        let candidate = parent.join(format!(
            ".{name}.blueprint-backup-{}-{stamp}-{attempt}",
            process::id()
        ));
        if !candidate.exists() {
            return candidate;
        }
    }
    parent.join(format!(".{name}.blueprint-backup-{}", process::id()))
}

fn unique_staging(parent: &Path, name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    for attempt in 0..100 {
        let candidate = parent.join(format!(
            ".{name}.blueprint-{}-{stamp}-{attempt}",
            process::id()
        ));
        if !candidate.exists() {
            return candidate;
        }
    }
    parent.join(format!(".{name}.blueprint-{}", process::id()))
}

fn humanize(name: &str) -> String {
    name.split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn yaml_quote(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use tempfile::TempDir;

    #[test]
    fn lists_distinct_blueprints_with_files() {
        let ids = blueprint_ids();
        assert!(ids.contains(&"research-desk"));
        assert!(ids.contains(&"release-conductor"));
        let unique = ids.iter().collect::<BTreeSet<_>>();
        assert_eq!(unique.len(), ids.len());
        for blueprint in blueprints() {
            assert!(!blueprint.files.is_empty());
            assert!(blueprint.files.iter().all(|file| !file.path.is_empty()));
        }
    }

    #[test]
    fn renders_a_deep_skill_and_validates_it() {
        let temp = TempDir::new().unwrap();
        let options = BuildOptions {
            output: temp.path().to_path_buf(),
            description: Some("A custom research desk".to_owned()),
            vars: BTreeMap::from([("depth".to_owned(), "exhaustive".to_owned())]),
            ..BuildOptions::default()
        };
        let blueprint = find_blueprint("research-desk").unwrap();
        let report = build_blueprint(blueprint, "team-research", &options).unwrap();

        assert_eq!(report.name, "team-research");
        assert_eq!(report.shape, BlueprintShape::Skill);
        assert!(report.path.join("tools/scout/powerup.yaml").is_file());
        assert!(report.powerups.len() >= 4);
        assert!(
            fs::read_to_string(report.path.join("POWERUP.md"))
                .unwrap()
                .contains("A custom research desk")
        );
        let scout = fs::read_to_string(report.path.join("tools/scout/powerup.yaml")).unwrap();
        assert!(scout.contains("choices: [quick, deep, exhaustive]"));
        assert!(scout.contains("default: \"exhaustive\""));
    }

    #[test]
    fn renders_a_suite_with_multiple_powerups() {
        let temp = TempDir::new().unwrap();
        let options = BuildOptions {
            output: temp.path().to_path_buf(),
            ..BuildOptions::default()
        };
        let blueprint = find_blueprint("release-conductor").unwrap();
        let report = build_blueprint(blueprint, "ship-lab", &options).unwrap();

        assert_eq!(report.shape, BlueprintShape::Suite);
        assert!(report.path.join(".mcp.json").is_file());
        assert!(
            report
                .powerups
                .iter()
                .any(|path| path.starts_with("powerups/release-conductor"))
        );
        assert!(
            report
                .powerups
                .iter()
                .any(|path| path.starts_with("powerups/release-gate"))
        );
    }

    #[test]
    fn every_builtin_builds_and_validates() {
        let temp = TempDir::new().unwrap();
        for blueprint in blueprints() {
            let name = format!("check-{}", blueprint.id);
            let options = BuildOptions {
                output: temp.path().to_path_buf(),
                ..BuildOptions::default()
            };
            let report = build_blueprint(blueprint, &name, &options).unwrap();
            assert_eq!(report.files.len(), blueprint.files.len());
            assert!(!report.powerups.is_empty());
            assert!(
                report.path.join("POWERUP.md").is_file() || report.path.join("README.md").is_file()
            );
        }
    }

    #[test]
    fn rejects_unknown_variables_and_existing_targets() {
        let temp = TempDir::new().unwrap();
        let blueprint = find_blueprint("content-foundry").unwrap();
        let unknown = BuildOptions {
            output: temp.path().to_path_buf(),
            vars: BTreeMap::from([("typo".to_owned(), "x".to_owned())]),
            ..BuildOptions::default()
        };
        assert!(matches!(
            build_blueprint(blueprint, "content", &unknown),
            Err(Error::BlueprintVariable { .. })
        ));
        let invalid_choice = BuildOptions {
            output: temp.path().to_path_buf(),
            vars: BTreeMap::from([("format".to_owned(), "novel".to_owned())]),
            ..BuildOptions::default()
        };
        assert!(matches!(
            build_blueprint(blueprint, "content", &invalid_choice),
            Err(Error::BlueprintVariable { .. })
        ));

        let options = BuildOptions {
            output: temp.path().to_path_buf(),
            ..BuildOptions::default()
        };
        build_blueprint(blueprint, "content", &options).unwrap();
        assert!(matches!(
            build_blueprint(blueprint, "content", &options),
            Err(Error::BlueprintTargetExists { .. })
        ));
        build_blueprint(
            blueprint,
            "content",
            &BuildOptions {
                force: true,
                ..options
            },
        )
        .unwrap();
    }

    #[test]
    fn rejects_unsafe_template_paths_and_unresolved_placeholders() {
        assert!(matches!(
            safe_relative_path("../escape"),
            Err(Error::BlueprintTemplate { .. })
        ));
        assert!(matches!(
            safe_relative_path("/absolute"),
            Err(Error::BlueprintTemplate { .. })
        ));
        assert!(matches!(
            render_string("<<missing>>", &BTreeMap::new()),
            Err(reason) if reason.contains("unknown placeholder")
        ));
    }
}
