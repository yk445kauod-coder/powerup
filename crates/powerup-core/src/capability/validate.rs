use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::capability::model::{
    CAPABILITY_DOC_FILE, CAPABILITY_MANIFEST_FILE, CapabilityManifest, CapabilityPermissions,
    FilesystemScope, is_safe_component,
};
use crate::error::Result;
use crate::model::{Manifest, Permissions};
use crate::validate::{LoadedPowerup, Severity, ValidationIssue, ValidationReport, validate_name};

pub fn validate_capability(root: &Path) -> Result<ValidationReport> {
    let manifest_path = root.join(CAPABILITY_MANIFEST_FILE);
    let doc_path = root.join(CAPABILITY_DOC_FILE);
    let mut report = ValidationReport {
        root: root.to_path_buf(),
        manifest_path: manifest_path.clone(),
        doc_path: doc_path.clone(),
        issues: Vec::new(),
    };

    let manifest_text = match fs::read_to_string(&manifest_path) {
        Ok(text) => text,
        Err(source) => {
            report.issues.push(
                ValidationIssue::error(format!("cannot read capability manifest: {source}"))
                    .at(manifest_path),
            );
            return Ok(report);
        }
    };
    let manifest = match CapabilityManifest::from_yaml_str(&manifest_text) {
        Ok(manifest) => manifest,
        Err(source) => {
            report.issues.push(
                ValidationIssue::error(format!("invalid capability manifest: {source}"))
                    .at(manifest_path),
            );
            return Ok(report);
        }
    };

    report
        .issues
        .extend(capability_manifest_issues(&manifest, root));

    match fs::read_to_string(&doc_path) {
        Ok(doc) => {
            let expected = format!("# {}", manifest.id);
            let first_heading = doc.lines().find(|line| line.trim_start().starts_with("# "));
            if first_heading.map(str::trim) != Some(expected.as_str()) {
                report.issues.push(
                    ValidationIssue::error(format!(
                        "CAPABILITY.md must start with the H1 `{expected}`"
                    ))
                    .at(doc_path),
                );
            }
        }
        Err(source) => {
            report.issues.push(
                ValidationIssue::error(format!("cannot read CAPABILITY.md: {source}")).at(doc_path),
            );
        }
    }

    Ok(report)
}

pub fn capability_manifest_issues(
    manifest: &CapabilityManifest,
    root: &Path,
) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let manifest_path = root.join(CAPABILITY_MANIFEST_FILE);

    if let Err(reason) = validate_name(&manifest.id) {
        issues.push(
            ValidationIssue::error(format!("invalid capability id `{}`: {reason}", manifest.id))
                .at(&manifest_path),
        );
    }
    if semver::Version::parse(&manifest.version).is_err() {
        issues.push(
            ValidationIssue::error(format!(
                "capability version `{}` is not valid semver",
                manifest.version
            ))
            .at(&manifest_path),
        );
    }
    if manifest.quality.min_score > 100 {
        issues.push(
            ValidationIssue::error("quality.min_score must be between 0 and 100")
                .at(&manifest_path),
        );
    }
    for command in &manifest.environment {
        if command.is_empty()
            || command.contains('/')
            || command.contains('\\')
            || command.chars().any(char::is_whitespace)
        {
            issues.push(
                ValidationIssue::error(format!(
                    "environment entry `{command}` must be a single executable name"
                ))
                .at(&manifest_path),
            );
        }
    }
    for eval in &manifest.evals {
        let path = Path::new(&eval.workspace);
        if eval.workspace.is_empty() || path.is_absolute() || eval.workspace.contains("..") {
            issues.push(
                ValidationIssue::error(format!(
                    "evaluation `{}` workspace must be a safe relative path",
                    eval.id
                ))
                .at(&manifest_path),
            );
        }
    }

    let evidence_names: BTreeSet<&str> = match (&manifest.workflow, &manifest.playbook) {
        (Some(workflow), None) => workflow.steps.iter().map(|step| step.id.as_str()).collect(),
        (None, Some(playbook)) => {
            if playbook.evidence.is_empty() {
                issues.push(
                    ValidationIssue::error("a playbook must declare at least one evidence item")
                        .at(&manifest_path),
                );
            }
            playbook.evidence.iter().map(String::as_str).collect()
        }
        _ => BTreeSet::new(),
    };
    for evidence in &manifest.quality.required_evidence {
        if !evidence_names.contains(evidence.as_str()) {
            issues.push(
                ValidationIssue::error(format!(
                    "required evidence `{evidence}` does not name a workflow step or playbook evidence item"
                ))
                .at(&manifest_path),
            );
        }
    }

    if let Some(workflow) = &manifest.workflow {
        let mut seen = BTreeSet::new();
        for step in &workflow.steps {
            if !is_safe_component(&step.id) {
                issues.push(
                    ValidationIssue::error(format!(
                        "step id `{}` must be a safe single path component",
                        step.id
                    ))
                    .at(&manifest_path),
                );
            }
            if !seen.insert(step.id.as_str()) {
                issues.push(
                    ValidationIssue::error(format!("duplicate step id `{}`", step.id))
                        .at(&manifest_path),
                );
            }
            let Some(tool) = step.tool.as_deref() else {
                continue;
            };
            let tool_root = root.join(crate::tools::TOOLS_DIR).join(tool);
            let tool_manifest = tool_root.join(crate::model::MANIFEST_FILE);
            if !tool_manifest.is_file() {
                issues.push(
                    ValidationIssue::error(format!(
                        "tool step `{}` references missing `tools/{tool}`",
                        step.id
                    ))
                    .at(&manifest_path),
                );
                continue;
            }
            if let Ok(text) = fs::read_to_string(&tool_manifest)
                && let Ok(tool_manifest_data) = Manifest::from_yaml_str(&text)
                && tool_manifest_data.is_skill()
            {
                issues.push(
                    ValidationIssue::error(format!("capability tool `{tool}` must not be a skill"))
                        .at(tool_manifest.clone()),
                );
                continue;
            }
            match LoadedPowerup::load(&tool_root) {
                Ok(loaded) => {
                    if loaded.manifest().is_skill() {
                        issues.push(
                            ValidationIssue::error(format!(
                                "capability tool `{tool}` must not be a skill"
                            ))
                            .at(tool_manifest.clone()),
                        );
                    }
                    if loaded.manifest().name != tool {
                        issues.push(
                            ValidationIssue::error(format!(
                                "tool directory `tools/{tool}` declares name `{}`",
                                loaded.manifest().name
                            ))
                            .at(tool_manifest.clone()),
                        );
                    }
                    issues.extend(tool_permission_issues(
                        &manifest.permissions,
                        loaded.manifest(),
                        &tool_manifest,
                    ));
                }
                Err(error) => issues.push(
                    ValidationIssue::error(format!("invalid capability tool `{tool}`: {error}"))
                        .at(tool_manifest),
                ),
            }
        }
    }

    if !issues.iter().any(|issue| issue.severity == Severity::Error) {
        issues.push(
            ValidationIssue::warning(format!(
                "capability `{}` is valid but has not been promoted",
                manifest.id
            ))
            .at(manifest_path),
        );
    }
    issues
}

pub fn tool_permission_issues(
    capability: &CapabilityPermissions,
    tool: &Manifest,
    path: &Path,
) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let Some(tool_permissions) = tool.permissions.as_ref() else {
        return issues;
    };
    if tool_permissions.network && !capability.network {
        issues.push(
            ValidationIssue::error(format!(
                "tool `{}` requests network access but the capability denies it",
                tool.name
            ))
            .at(path.to_path_buf()),
        );
    }
    check_commands(capability, tool_permissions, path, &mut issues);
    if capability.filesystem == FilesystemScope::ReadOnly
        && !tool_permissions.files.write.is_empty()
    {
        issues.push(
            ValidationIssue::error(format!(
                "tool `{}` writes files but the capability is read-only",
                tool.name
            ))
            .at(path.to_path_buf()),
        );
    }
    issues
}

fn check_commands(
    capability: &CapabilityPermissions,
    tool: &Permissions,
    path: &Path,
    issues: &mut Vec<ValidationIssue>,
) {
    for command in &tool.commands {
        if !capability.commands.iter().any(|allowed| allowed == command) {
            issues.push(
                ValidationIssue::error(format!(
                    "tool command `{command}` exceeds the capability command allowlist"
                ))
                .at(path.to_path_buf()),
            );
        }
    }
}

pub fn expected_doc_path(root: &Path) -> PathBuf {
    root.join(CAPABILITY_DOC_FILE)
}
