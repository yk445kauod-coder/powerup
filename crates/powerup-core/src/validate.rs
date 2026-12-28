use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use semver::Version;

use crate::doc::PowerupDoc;
use crate::error::{Error, Result};
use crate::model::{
    DOC_FILE, FlowSpec, InputSpec, MANIFEST_FILE, Manifest, PowerupKind, value_to_string,
};
use crate::template::{TemplateError, extract_placeholders, split_command};

/// Maximum length of a powerup name or input name.
pub const NAME_MAX_LEN: usize = 64;

/// Checks the public naming rules for a powerup.
///
/// Names are lowercase ASCII, start with a letter or digit, and use single
/// hyphens between words.
pub fn validate_name(name: &str) -> std::result::Result<(), &'static str> {
    if name.is_empty() {
        return Err("it must not be empty");
    }
    if name.chars().count() > NAME_MAX_LEN {
        return Err("it must be at most 64 characters");
    }
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err("it must not be empty");
    };
    if !(first.is_ascii_lowercase() || first.is_ascii_digit()) {
        return Err("it must start with a lowercase letter or digit");
    }
    if !name
        .chars()
        .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
    {
        return Err("it may only contain lowercase letters, digits and hyphens");
    }
    if name.ends_with('-') {
        return Err("it must not end with a hyphen");
    }
    if name.contains("--") {
        return Err("it must not contain two hyphens in a row");
    }
    Ok(())
}

/// Checks the naming rules for a declared input.
pub fn validate_input_name(name: &str) -> std::result::Result<(), &'static str> {
    if name.is_empty() {
        return Err("it must not be empty");
    }
    if name.chars().count() > NAME_MAX_LEN {
        return Err("it must be at most 64 characters");
    }
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return Err("it must not be empty");
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return Err("it must start with a letter or underscore");
    }
    if !name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
    {
        return Err("it may only contain letters, digits, underscores and hyphens");
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl std::fmt::Display for Severity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Error => "error",
            Self::Warning => "warning",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub severity: Severity,
    pub message: String,
    pub file: Option<PathBuf>,
    pub line: Option<usize>,
    pub column: Option<usize>,
}

impl ValidationIssue {
    pub fn error(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
            file: None,
            line: None,
            column: None,
        }
    }

    pub fn warning(message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            message: message.into(),
            file: None,
            line: None,
            column: None,
        }
    }

    pub fn at(mut self, file: impl Into<PathBuf>) -> Self {
        self.file = Some(file.into());
        self
    }

    pub fn on_line(mut self, line: usize, column: usize) -> Self {
        self.line = Some(line);
        self.column = Some(column);
        self
    }
}

impl std::fmt::Display for ValidationIssue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: ", self.severity)?;
        if let Some(file) = &self.file {
            write!(formatter, "{}", file.display())?;
            if let Some(line) = self.line {
                write!(formatter, ":{line}")?;
                if let Some(column) = self.column {
                    write!(formatter, ":{column}")?;
                }
            }
            write!(formatter, ": ")?;
        }
        formatter.write_str(&self.message)
    }
}

/// Everything found while validating one powerup.
#[derive(Debug, Clone)]
pub struct ValidationReport {
    pub root: PathBuf,
    pub manifest_path: PathBuf,
    pub doc_path: PathBuf,
    pub issues: Vec<ValidationIssue>,
}

impl ValidationReport {
    pub fn is_valid(&self) -> bool {
        !self
            .issues
            .iter()
            .any(|issue| issue.severity == Severity::Error)
    }

    pub fn errors(&self) -> impl Iterator<Item = &ValidationIssue> {
        self.issues
            .iter()
            .filter(|issue| issue.severity == Severity::Error)
    }

    pub fn warnings(&self) -> impl Iterator<Item = &ValidationIssue> {
        self.issues
            .iter()
            .filter(|issue| issue.severity == Severity::Warning)
    }

    pub fn error_count(&self) -> usize {
        self.errors().count()
    }

    pub fn warning_count(&self) -> usize {
        self.warnings().count()
    }
}

impl std::fmt::Display for ValidationReport {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.issues.is_empty() {
            return formatter.write_str("no issues found");
        }
        for (index, issue) in self.issues.iter().enumerate() {
            if index > 0 {
                formatter.write_str("\n")?;
            }
            write!(formatter, "  {issue}")?;
        }
        Ok(())
    }
}

/// A powerup that has been read and validated.
#[derive(Debug, Clone)]
pub struct LoadedPowerup {
    root: PathBuf,
    manifest: Manifest,
    doc: String,
}

impl LoadedPowerup {
    pub fn load(path: &Path) -> Result<Self> {
        let inspection = inspect(path)?;
        let report = inspection.report();
        if !report.is_valid() {
            return Err(Error::Invalid {
                path: report.root.clone(),
                report,
            });
        }

        let manifest = inspection.manifest.ok_or_else(|| Error::Internal {
            path: inspection.manifest_path.clone(),
        })?;
        let doc = inspection.doc.ok_or_else(|| Error::DocumentationMissing {
            dir: inspection.root.clone(),
        })?;

        Ok(Self {
            root: inspection.root,
            manifest,
            doc,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn manifest_path(&self) -> PathBuf {
        self.root.join(MANIFEST_FILE)
    }

    pub fn doc_path(&self) -> PathBuf {
        self.root.join(DOC_FILE)
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn category(&self) -> &str {
        self.manifest.category_label()
    }

    /// Carries an inferred catalog category back to CLI and MCP consumers.
    #[must_use]
    pub fn with_category(mut self, category: &str) -> Self {
        if self.manifest.category.is_empty() && category != "uncategorized" {
            self.manifest.category = category.to_owned();
        }
        self
    }

    pub fn doc(&self) -> &str {
        &self.doc
    }

    pub fn name(&self) -> &str {
        &self.manifest.name
    }

    pub fn version(&self) -> &str {
        &self.manifest.version
    }

    pub fn description(&self) -> &str {
        &self.manifest.description
    }

    pub fn tags(&self) -> &[String] {
        &self.manifest.tags
    }

    pub fn inputs(&self) -> &[InputSpec] {
        &self.manifest.inputs
    }
}

/// Validates a directory or a `powerup.yaml` file and returns all findings.
///
/// Skill powerups also validate every powerup under `tools/`, so an agent can
/// trust that a skill's internal tools are loadable before calling them.
pub fn validate_path(path: &Path) -> Result<ValidationReport> {
    let inspection = inspect(path)?;
    let mut report = inspection.report();
    if inspection.manifest.as_ref().is_some_and(Manifest::is_skill) {
        validate_skill_tools(&inspection.root, &mut report.issues);
    }
    Ok(report)
}

fn validate_skill_tools(root: &Path, issues: &mut Vec<ValidationIssue>) {
    let tools_dir = root.join(crate::tools::TOOLS_DIR);
    if let Ok(metadata) = fs::symlink_metadata(&tools_dir)
        && metadata.file_type().is_symlink()
    {
        issues.push(
            ValidationIssue::error(
                "internal tools directory must be a real directory, not a symbolic link",
            )
            .at(&tools_dir),
        );
        return;
    }
    let entries = match fs::read_dir(&tools_dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => {
            issues.push(
                ValidationIssue::error(format!("could not read internal tools directory: {error}"))
                    .at(&tools_dir),
            );
            return;
        }
    };

    let mut names: BTreeMap<String, PathBuf> = BTreeMap::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                issues.push(
                    ValidationIssue::error(format!("could not inspect an internal tool: {error}"))
                        .at(&tools_dir),
                );
                continue;
            }
        };
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                issues.push(
                    ValidationIssue::error(format!(
                        "could not inspect internal tool `{}`: {error}",
                        name.to_string_lossy()
                    ))
                    .at(&path),
                );
                continue;
            }
        };
        if file_type.is_symlink() {
            issues.push(
                ValidationIssue::error(format!(
                    "internal tool `{}` is a symbolic link; copy the real directory instead",
                    name.to_string_lossy()
                ))
                .at(&path),
            );
            continue;
        }
        if !file_type.is_dir() {
            continue;
        }

        match inspect(&path) {
            Ok(tool) => {
                let label = name.to_string_lossy();
                if let Some(manifest) = &tool.manifest
                    && manifest.name != label
                {
                    issues.push(
                        ValidationIssue::error(format!(
                            "internal tool directory `{label}` contains a manifest named `{}`; the directory and tool name must match",
                            manifest.name
                        ))
                        .at(&tool.manifest_path),
                    );
                }
                if tool.manifest.as_ref().is_some_and(Manifest::is_skill) {
                    issues.push(
                        ValidationIssue::error(format!(
                            "internal tool `{label}` must be executable, a flow, or a Wasm powerup, not a skill"
                        ))
                        .at(&path),
                    );
                }
                for issue in tool.issues {
                    let mut issue = issue;
                    issue.message = format!("internal tool `{label}`: {}", issue.message);
                    issues.push(issue);
                }
                if let Some(manifest) = &tool.manifest
                    && let Some(first) = names.insert(manifest.name.clone(), path.clone())
                {
                    issues.push(
                        ValidationIssue::error(format!(
                            "internal tool name `{}` is used by both `{}` and `{}`",
                            manifest.name,
                            first.display(),
                            path.display()
                        ))
                        .at(&tool.manifest_path),
                    );
                }
            }
            Err(error) => issues.push(
                ValidationIssue::error(format!(
                    "could not validate internal tool `{}`: {error}",
                    name.to_string_lossy()
                ))
                .at(&path),
            ),
        }
    }
}

struct Inspection {
    root: PathBuf,
    manifest_path: PathBuf,
    doc_path: PathBuf,
    manifest: Option<Manifest>,
    doc: Option<String>,
    issues: Vec<ValidationIssue>,
}

impl Inspection {
    fn report(&self) -> ValidationReport {
        ValidationReport {
            root: self.root.clone(),
            manifest_path: self.manifest_path.clone(),
            doc_path: self.doc_path.clone(),
            issues: self.issues.clone(),
        }
    }
}

fn inspect(path: &Path) -> Result<Inspection> {
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(Error::PathNotFound {
                path: path.to_path_buf(),
            });
        }
        Err(source) => {
            return Err(Error::Inspect {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    let (root, manifest_path) = if metadata.is_file() {
        let root = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
        (root, path.to_path_buf())
    } else if metadata.is_dir() {
        (path.to_path_buf(), path.join(MANIFEST_FILE))
    } else {
        return Err(Error::PathNotFound {
            path: path.to_path_buf(),
        });
    };

    let doc_path = root.join(DOC_FILE);
    let mut issues = Vec::new();

    let manifest = read_manifest(&manifest_path, &mut issues)?;
    let doc = read_doc(&doc_path, &mut issues)?;

    if let Some(manifest) = &manifest
        && let Some(wasm) = &manifest.wasm
    {
        let artifact = root.join(&wasm.artifact);
        match fs::read(&artifact) {
            Ok(bytes) if bytes.starts_with(b"\0asm") => {}
            Ok(_) => issues.push(
                ValidationIssue::error(format!(
                    "wasm.artifact `{}` is not a WebAssembly module",
                    artifact.display()
                ))
                .at(&manifest_path),
            ),
            Err(error) => issues.push(
                ValidationIssue::error(format!(
                    "wasm.artifact `{}` was not found: {error}",
                    artifact.display()
                ))
                .at(&manifest_path),
            ),
        }
        if !wasm.source.is_empty() && !root.join(&wasm.source).is_file() {
            issues.push(
                ValidationIssue::error(format!(
                    "wasm.source `{}` was not found",
                    root.join(&wasm.source).display()
                ))
                .at(&manifest_path),
            );
        }
    }

    if let (Some(manifest), Some(doc)) = (&manifest, &doc) {
        match PowerupDoc::parse(doc) {
            Ok(parsed) => {
                check_heading(manifest, parsed.body(), &doc_path, &mut issues);
                check_frontmatter(manifest, parsed.frontmatter(), &doc_path, &mut issues);
            }
            Err(error) => issues.push(
                ValidationIssue::error(format!("invalid frontmatter: {error}")).at(&doc_path),
            ),
        }
    }

    Ok(Inspection {
        root,
        manifest_path,
        doc_path,
        manifest,
        doc,
        issues,
    })
}

fn read_manifest(path: &Path, issues: &mut Vec<ValidationIssue>) -> Result<Option<Manifest>> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            issues.push(
                ValidationIssue::error(format!(
                    "`{MANIFEST_FILE}` is required and was not found next to `{DOC_FILE}`"
                ))
                .at(path),
            );
            return Ok(None);
        }
        Err(source) => {
            return Err(Error::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    match Manifest::from_yaml_str(&text) {
        Ok(manifest) => {
            issues.extend(manifest_issues(&manifest, path));
            Ok(Some(manifest))
        }
        Err(error) => {
            let mut issue = ValidationIssue::error(format!("invalid YAML: {error}")).at(path);
            if let Some(location) = error.location() {
                issue = issue.on_line(location.line(), location.column());
            }
            issues.push(issue);
            Ok(None)
        }
    }
}

fn read_doc(path: &Path, issues: &mut Vec<ValidationIssue>) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            issues.push(
                ValidationIssue::error(format!(
                    "`{DOC_FILE}` is required; explain what the powerup does, its inputs and an example"
                ))
                .at(path),
            );
            Ok(None)
        }
        Err(source) => Err(Error::Read {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn check_frontmatter(
    manifest: &Manifest,
    frontmatter: Option<&crate::doc::SkillFrontmatter>,
    doc_path: &Path,
    issues: &mut Vec<ValidationIssue>,
) {
    let Some(frontmatter) = frontmatter else {
        return;
    };

    if frontmatter.name != manifest.name {
        issues.push(
            ValidationIssue::error(format!(
                "frontmatter name `{}` does not match the powerup name `{}`",
                frontmatter.name, manifest.name
            ))
            .at(doc_path),
        );
    }
    if let Err(reason) = validate_name(&frontmatter.name) {
        issues.push(
            ValidationIssue::error(format!(
                "frontmatter name `{}` is invalid: {reason}",
                frontmatter.name
            ))
            .at(doc_path),
        );
    }
    if frontmatter.description.trim().is_empty() {
        issues
            .push(ValidationIssue::error("frontmatter description must not be empty").at(doc_path));
    }
    if frontmatter.description.chars().count() > 1024 {
        issues.push(
            ValidationIssue::error("frontmatter description must be at most 1024 characters")
                .at(doc_path),
        );
    }
    if let Some(compatibility) = &frontmatter.compatibility
        && compatibility.chars().count() > 500
    {
        issues.push(
            ValidationIssue::error("frontmatter compatibility must be at most 500 characters")
                .at(doc_path),
        );
    }
}

fn check_heading(
    manifest: &Manifest,
    doc: &str,
    doc_path: &Path,
    issues: &mut Vec<ValidationIssue>,
) {
    match first_h1(doc) {
        Some(title) if title == manifest.name => {}
        Some(title) => issues.push(
            ValidationIssue::warning(format!(
                "the H1 heading `{title}` does not match the powerup name `{}`",
                manifest.name
            ))
            .at(doc_path),
        ),
        None => issues.push(
            ValidationIssue::warning(format!(
                "`{DOC_FILE}` should start with an H1 heading equal to the powerup name `{}`",
                manifest.name
            ))
            .at(doc_path),
        ),
    }
}

fn first_h1(doc: &str) -> Option<String> {
    doc.lines().find_map(|line| {
        let line = line.trim_start_matches('\u{feff}').trim_end();
        let rest = line.strip_prefix("# ")?;
        let title = rest.trim().trim_end_matches('#').trim();
        if title.is_empty() {
            None
        } else {
            Some(title.to_owned())
        }
    })
}

/// Structural checks for a parsed manifest.
pub fn manifest_issues(manifest: &Manifest, manifest_path: &Path) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let mut error = |message: String| {
        issues.push(ValidationIssue::error(message).at(manifest_path));
    };

    if let Err(reason) = validate_name(&manifest.name) {
        error(format!("name `{}` is invalid: {reason}", manifest.name));
    }
    if let Err(error_value) = Version::parse(&manifest.version) {
        error(format!(
            "version `{}` is not valid semantic versioning ({}); try `0.1.0`",
            manifest.version, error_value
        ));
    }
    if manifest.description.trim().is_empty() {
        error("description is required; describe the powerup in one sentence".to_owned());
    }
    if !manifest.category.is_empty()
        && let Err(reason) = validate_name(&manifest.category)
    {
        error(format!(
            "category `{}` is invalid: {reason}",
            manifest.category
        ));
    }

    let mut seen_tags: Vec<&str> = Vec::new();
    for tag in &manifest.tags {
        if tag.trim().is_empty() {
            error("tags must not be empty".to_owned());
        } else if tag != tag.trim() {
            error(format!(
                "tag `{tag}` must not have leading or trailing whitespace"
            ));
        } else if tag.chars().any(char::is_whitespace) {
            error(format!("tag `{tag}` must not contain whitespace"));
        } else if tag.chars().count() > 32 {
            error(format!("tag `{tag}` must be at most 32 characters"));
        }
        if seen_tags.contains(&tag.as_str()) {
            error(format!("duplicate tag `{tag}`"));
        }
        seen_tags.push(tag.as_str());
    }

    let mut seen_inputs: Vec<&str> = Vec::new();
    for input in &manifest.inputs {
        if let Err(reason) = validate_input_name(&input.name) {
            error(format!("input name `{}` is invalid: {reason}", input.name));
        }
        if seen_inputs.contains(&input.name.as_str()) {
            error(format!("duplicate input `{}`", input.name));
        }
        seen_inputs.push(input.name.as_str());

        if input.required && input.default.is_some() {
            error(format!(
                "input `{}` is required but also declares a default; drop `required: true` or the default",
                input.name
            ));
        }

        if let Err(message) = input.default_string() {
            error(format!(
                "input `{}` has an invalid default: {message}",
                input.name
            ));
            continue;
        }

        let mut choices = Vec::new();
        for choice in &input.choices {
            match value_to_string(input.kind, choice) {
                Ok(text) => choices.push(text),
                Err(message) => {
                    error(format!(
                        "input `{}` has an invalid choice: {message}",
                        input.name
                    ));
                }
            }
        }

        if let (Some(default), false) = (input.default_string().ok().flatten(), choices.is_empty())
            && !choices.iter().any(|choice| choice == &default)
        {
            error(format!(
                "input `{}` default `{default}` is not one of its declared choices",
                input.name
            ));
        }
    }

    match (&manifest.run, &manifest.flow, &manifest.wasm, manifest.kind) {
        (Some(_), Some(_), _, _) => {
            error("a powerup cannot define both run and flow; keep one execution mode".to_owned());
        }
        (Some(_), _, Some(_), _) => {
            error("a powerup cannot define both run and wasm; keep one execution mode".to_owned());
        }
        (_, Some(_), Some(_), _) => {
            error("a powerup cannot define both flow and wasm; keep one execution mode".to_owned());
        }
        (Some(_), None, None, PowerupKind::Skill) => {
            error(
                "kind: skill cannot also define run; remove run or use an executable powerup"
                    .to_owned(),
            );
        }
        (None, Some(_), None, PowerupKind::Skill) => {
            error("kind: skill cannot define flow; use kind: flow or remove flow".to_owned());
        }
        (None, None, Some(_), PowerupKind::Skill) => {
            error(
                "kind: skill cannot define wasm; remove wasm or use an executable powerup"
                    .to_owned(),
            );
        }
        (None, None, None, PowerupKind::Executable) => {
            error(
                "an executable powerup needs run.command or wasm.artifact; add one, use kind: flow, or set kind: skill"
                    .to_owned(),
            );
        }
        (Some(_), None, None, PowerupKind::Flow) => {
            error("kind: flow cannot also define run; put commands in flow.steps".to_owned());
        }
        (None, None, Some(_), PowerupKind::Flow) => {
            error("kind: flow cannot also define wasm; put commands in flow.steps".to_owned());
        }
        (None, None, None, PowerupKind::Flow) => {
            error("kind: flow requires flow.steps; add at least one step".to_owned());
        }
        (None, Some(_), None, PowerupKind::Executable) => {
            error("flow requires `kind: flow`; add `kind: flow` to the manifest".to_owned());
        }
        _ => {}
    }

    if let Some(wasm) = &manifest.wasm {
        if wasm.artifact.trim().is_empty() {
            error("wasm.artifact must not be empty".to_owned());
        } else {
            let artifact = Path::new(&wasm.artifact);
            if artifact.is_absolute() || wasm.artifact.contains("..") {
                error("wasm.artifact must be a relative path inside the powerup".to_owned());
            } else if artifact.extension().and_then(|value| value.to_str()) != Some("wasm") {
                error("wasm.artifact must end in `.wasm`".to_owned());
            }
        }
        if !wasm.source.is_empty() {
            let source = Path::new(&wasm.source);
            if source.is_absolute() || wasm.source.contains("..") {
                error("wasm.source must be a relative path inside the powerup".to_owned());
            } else if source.extension().and_then(|value| value.to_str()) != Some("rs") {
                error("wasm.source must end in `.rs`".to_owned());
            }
        }
        if let Some(seconds) = wasm.timeout_seconds
            && !(1..=86_400).contains(&seconds)
        {
            error(format!(
                "wasm.timeout_seconds must be between 1 and 86400, found {seconds}"
            ));
        }
    }

    if let Some(command) = manifest.run_command() {
        if command.trim().is_empty() {
            error("run.command must not be empty".to_owned());
        }

        if let Err(template_error) = split_command(command) {
            error(format!("run.command {template_error}"));
        }

        match extract_placeholders(command) {
            Ok(names) => {
                let mut reported: Vec<&str> = Vec::new();
                for name in &names {
                    if manifest.input(name).is_none() && !reported.contains(&name.as_str()) {
                        let declared = if manifest.inputs.is_empty() {
                            "none".to_owned()
                        } else {
                            manifest
                                .inputs
                                .iter()
                                .map(|input| input.name.as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        };
                        error(format!(
                            "run.command references `{{{{{name}}}}}` but no such input is declared; declared inputs: {declared}"
                        ));
                        reported.push(name.as_str());
                    }
                }
            }
            Err(error_value) => {
                error(format!("run.command {error_value}"));
            }
        }
    }

    if let Some(run) = &manifest.run {
        if let Some(seconds) = run.timeout_seconds
            && !(1..=86_400).contains(&seconds)
        {
            error(format!(
                "run.timeout_seconds must be between 1 and 86400, found {seconds}"
            ));
        }

        for (key, value) in &run.env {
            if !is_env_name(key) {
                error(format!(
                    "run.env key `{key}` is invalid; use letters, digits and underscores, starting with a letter or underscore"
                ));
                continue;
            }
            if key.to_ascii_uppercase().starts_with("POWERUP_") {
                error(format!(
                    "run.env key `{key}` is reserved; POWERUP_* variables are set by the runtime"
                ));
            }
            match extract_placeholders(value) {
                Ok(names) => {
                    let mut reported: Vec<&str> = Vec::new();
                    for name in &names {
                        if manifest.input(name).is_none() && !reported.contains(&name.as_str()) {
                            error(format!(
                                "run.env `{key}` references `{{{{{name}}}}}` but no such input is declared"
                            ));
                            reported.push(name.as_str());
                        }
                    }
                }
                Err(error_value) => {
                    error(format!("run.env `{key}` {error_value}"));
                }
            }
        }
    }

    drop(error);

    if let Some(permissions) = &manifest.permissions {
        if !manifest.sandbox {
            issues.push(
                ValidationIssue::warning(
                    "permissions are declared but sandbox is false; they are ignored when running",
                )
                .at(manifest_path),
            );
        }
        if manifest.kind == PowerupKind::Skill {
            issues.push(
                ValidationIssue::warning(
                    "sandboxed permissions have no effect on a skill powerup; it never runs a command",
                )
                .at(manifest_path),
            );
        }
        for path in permissions
            .files
            .read
            .iter()
            .chain(permissions.files.write.iter())
        {
            if path.as_os_str().is_empty() {
                issues.push(
                    ValidationIssue::error("permission paths must not be empty").at(manifest_path),
                );
            } else if path
                .components()
                .any(|component| matches!(component, std::path::Component::ParentDir))
            {
                issues.push(
                    ValidationIssue::error(format!(
                        "permission path `{}` must not contain `..`; use an absolute path for access outside the powerup",
                        path.display()
                    ))
                    .at(manifest_path),
                );
            }
        }
        for command in &permissions.commands {
            if command.trim().is_empty() {
                issues.push(
                    ValidationIssue::error("permission commands must not be empty")
                        .at(manifest_path),
                );
            } else if command != command.trim() {
                issues.push(
                    ValidationIssue::error(format!(
                        "permission command `{command}` must not have surrounding whitespace"
                    ))
                    .at(manifest_path),
                );
            } else if command.contains(char::is_whitespace) && command != "*" {
                issues.push(
                    ValidationIssue::error(format!(
                        "permission command `{command}` must be one executable name, not a command line"
                    ))
                    .at(manifest_path),
                );
            } else if command.contains('*') && command != "*" {
                issues.push(
                    ValidationIssue::error(format!(
                        "permission command `{command}` may only use `*` as the whole entry"
                    ))
                    .at(manifest_path),
                );
            }
        }
        if let Some(command) = manifest.run_command()
            && !permissions.commands.is_empty()
            && !permissions.commands.iter().any(|allowed| allowed == "*")
            && let Ok(parts) = split_command(command)
            && let Some(program) = parts.first()
            && !command_is_allowed(program, &permissions.commands)
        {
            issues.push(
                ValidationIssue::error(format!(
                    "run.command `{program}` is not allowed by permissions.commands; add `{program}` or `*`"
                ))
                .at(manifest_path),
            );
        }
    }

    if let Some(flow) = &manifest.flow {
        if let Some(permissions) = &manifest.permissions
            && !permissions.commands.is_empty()
            && !permissions.commands.iter().any(|allowed| allowed == "*")
        {
            for step in &flow.steps {
                if let Some(command) = &step.command
                    && let Ok(parts) = split_command(command)
                    && let Some(program) = parts.first()
                    && !command_is_allowed(program, &permissions.commands)
                {
                    issues.push(
                        ValidationIssue::error(format!(
                            "flow step `{}` command `{program}` is not allowed by permissions.commands; add `{program}` or `*`",
                            step.id
                        ))
                        .at(manifest_path),
                    );
                }
            }
        }
        flow_issues(manifest, flow, manifest_path, &mut issues);
    }

    issues
}

fn command_is_allowed(program: &str, commands: &[String]) -> bool {
    let program_name = Path::new(program)
        .file_name()
        .and_then(|name| name.to_str());
    commands.iter().any(|allowed| {
        allowed == program
            || allowed == "*"
            || Path::new(allowed)
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| Some(name) == program_name)
    })
}

fn is_env_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

impl From<TemplateError> for Error {
    fn from(error: TemplateError) -> Self {
        Self::Template {
            message: error.to_string(),
        }
    }
}

fn flow_issues(
    manifest: &Manifest,
    flow: &FlowSpec,
    manifest_path: &Path,
    issues: &mut Vec<ValidationIssue>,
) {
    let mut error = |message: String| {
        issues.push(ValidationIssue::error(message).at(manifest_path));
    };

    if flow.steps.is_empty() {
        error("flow.steps must contain at least one step".to_owned());
        return;
    }

    let input_names: BTreeSet<String> = manifest
        .inputs
        .iter()
        .map(|input| input.name.clone())
        .collect();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let positions: BTreeMap<String, usize> = flow
        .steps
        .iter()
        .enumerate()
        .map(|(index, step)| (step.id.clone(), index))
        .collect();
    let dependencies: Vec<Vec<usize>> = flow
        .steps
        .iter()
        .enumerate()
        .map(|(index, step)| match &step.needs {
            Some(needs) => needs
                .iter()
                .filter_map(|name| positions.get(name).copied())
                .filter(|position| *position < index)
                .collect(),
            None if index == 0 => Vec::new(),
            None => vec![index - 1],
        })
        .collect();

    for (index, step) in flow.steps.iter().enumerate() {
        let available = flow_step_available(&flow.steps, &input_names, &dependencies, index);

        if let Err(reason) = validate_input_name(&step.id) {
            error(format!("step id `{}` is invalid: {reason}", step.id));
        }
        if !seen.insert(step.id.clone()) {
            error(format!("duplicate flow step id `{}`", step.id));
        }
        if let Some(needs) = &step.needs {
            let mut seen_needs: BTreeSet<&str> = BTreeSet::new();
            for dependency in needs {
                if dependency == &step.id {
                    error(format!(
                        "step `{}` cannot depend on itself in `needs`",
                        step.id
                    ));
                    continue;
                }
                if !seen_needs.insert(dependency.as_str()) {
                    error(format!(
                        "step `{}` lists dependency `{dependency}` more than once in `needs`",
                        step.id
                    ));
                    continue;
                }
                match positions.get(dependency) {
                    Some(position) if *position >= index => error(format!(
                        "step `{}` needs `{dependency}`, but a step can only depend on an earlier step",
                        step.id
                    )),
                    Some(_) => {}
                    None => error(format!(
                        "step `{}` needs unknown step `{dependency}` in `needs`",
                        step.id
                    )),
                }
            }
        }

        match (&step.powerup, &step.command) {
            (Some(_), Some(_)) => error(format!(
                "step `{}` must declare either `powerup` or `command`, not both",
                step.id
            )),
            (None, None) => error(format!(
                "step `{}` must declare either `powerup` or `command`",
                step.id
            )),
            _ => {}
        }

        if let Some(condition) = &step.when {
            if condition.trim().is_empty() {
                error(format!("step `{}` has an empty `when` condition", step.id));
            } else {
                validate_flow_placeholders(
                    condition,
                    &available,
                    &format!("step `{}` when", step.id),
                    &mut error,
                );
            }
        }

        if let Some(retry) = &step.retry {
            if !(1..=10).contains(&retry.attempts) {
                error(format!(
                    "step `{}` retry.attempts must be between 1 and 10, found {}",
                    step.id, retry.attempts
                ));
            }
            if retry.delay_ms > 60_000 {
                error(format!(
                    "step `{}` retry.delay_ms must be between 0 and 60000, found {}",
                    step.id, retry.delay_ms
                ));
            }
            if !retry.backoff.is_finite() || !(1.0..=10.0).contains(&retry.backoff) {
                error(format!(
                    "step `{}` retry.backoff must be a finite number between 1.0 and 10.0, found {}",
                    step.id, retry.backoff
                ));
            }
        }

        if let Some(target) = &step.powerup {
            if target.trim().is_empty() {
                error(format!("step `{}` powerup must not be empty", step.id));
            }
            if !step.env.is_empty() {
                error(format!(
                    "step `{}` uses `env`, which is only valid on command steps",
                    step.id
                ));
            }
            if step.timeout_seconds.is_some() || step.cwd != crate::model::WorkingDirectory::Inherit
            {
                error(format!(
                    "step `{}` sets command options (`timeout_seconds`/`cwd`) on a powerup step; put them on the child powerup",
                    step.id
                ));
            }
            for (key, template) in &step.inputs {
                validate_flow_placeholders(
                    template,
                    &available,
                    &format!("step `{}` input `{key}`", step.id),
                    &mut error,
                );
            }
        }

        if let Some(command) = &step.command {
            if !step.inputs.is_empty() {
                error(format!(
                    "step `{}` uses `inputs`, which is only valid on powerup steps",
                    step.id
                ));
            }
            if command.trim().is_empty() {
                error(format!("step `{}` command must not be empty", step.id));
            } else {
                if let Err(template_error) = split_command(command) {
                    error(format!("step `{}` command {template_error}", step.id));
                }
                validate_flow_placeholders(
                    command,
                    &available,
                    &format!("step `{}` command", step.id),
                    &mut error,
                );
            }
            if let Some(seconds) = step.timeout_seconds
                && !(1..=86_400).contains(&seconds)
            {
                error(format!(
                    "step `{}` timeout_seconds must be between 1 and 86400, found {seconds}",
                    step.id
                ));
            }
            for (key, value) in &step.env {
                if !is_env_name(key) {
                    error(format!(
                        "step `{}` env key `{key}` is invalid; use letters, digits and underscores",
                        step.id
                    ));
                    continue;
                }
                if key.to_ascii_uppercase().starts_with("POWERUP_") {
                    error(format!(
                        "step `{}` env key `{key}` is reserved; POWERUP_* variables are set by the runtime",
                        step.id
                    ));
                }
                validate_flow_placeholders(
                    value,
                    &available,
                    &format!("step `{}` env `{key}`", step.id),
                    &mut error,
                );
            }
        }
    }

    if !flow.output.trim().is_empty() {
        let mut available = input_names;
        for step in &flow.steps {
            for field in [
                "stdout",
                "stderr",
                "output",
                "exit_code",
                "success",
                "attempts",
            ] {
                available.insert(format!("steps.{}.{}", step.id, field));
            }
        }
        validate_flow_placeholders(flow.output.trim(), &available, "flow.output", &mut error);
    }
}

fn flow_step_available(
    steps: &[crate::model::FlowStep],
    inputs: &BTreeSet<String>,
    dependencies: &[Vec<usize>],
    index: usize,
) -> BTreeSet<String> {
    let mut available = inputs.clone();
    let mut visited = BTreeSet::new();
    let mut stack = dependencies[index].clone();
    while let Some(dependency) = stack.pop() {
        if !visited.insert(dependency) {
            continue;
        }
        let step = &steps[dependency];
        for field in [
            "stdout",
            "stderr",
            "output",
            "exit_code",
            "success",
            "attempts",
        ] {
            available.insert(format!("steps.{}.{}", step.id, field));
        }
        stack.extend(dependencies[dependency].iter().copied());
    }
    available
}

fn validate_flow_placeholders(
    template: &str,
    available: &BTreeSet<String>,
    context: &str,
    error: &mut impl FnMut(String),
) {
    match extract_placeholders(template) {
        Ok(names) => {
            for name in names {
                if !available.contains(&name) {
                    error(format!(
                        "{context} references `{{{{{name}}}}}` but it is not an input or a dependency output"
                    ));
                }
            }
        }
        Err(template_error) => error(format!("{context} {template_error}")),
    }
}
