//! Internal tools carried by skill powerups.
//!
//! A skill can keep executable powerups under its `tools/` directory. Each
//! tool is a normal powerup, so it reuses the same manifest validation,
//! execution and sandbox rules as top-level powerups. Tools are deliberately
//! not catalog entries: they belong to the skill that owns them.

use std::fs;
use std::path::PathBuf;

use crate::error::{Error, Result};
use crate::model::{DOC_FILE, InputSpec, MANIFEST_FILE, Manifest, PowerupKind, RunSpec};
use crate::validate::{LoadedPowerup, validate_name};

/// Directory inside a skill that contains its internal tools.
pub const TOOLS_DIR: &str = "tools";

/// One executable tool owned by a skill.
#[derive(Debug, Clone)]
pub struct SkillTool {
    pub skill: String,
    pub powerup: LoadedPowerup,
}

impl SkillTool {
    pub fn name(&self) -> &str {
        self.powerup.name()
    }

    /// The stable name used by the MCP server and tool-focused CLI commands.
    pub fn call_name(&self) -> String {
        format!("{}__{}", self.skill, self.name())
    }
}

/// A tool-shaped directory that could not be loaded.
#[derive(Debug)]
pub struct ToolProblem {
    pub path: PathBuf,
    pub error: Error,
}

/// Tools found under one skill.
#[derive(Debug, Default)]
pub struct ToolDiscovery {
    pub tools: Vec<SkillTool>,
    pub problems: Vec<ToolProblem>,
}

impl ToolDiscovery {
    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }

    pub fn len(&self) -> usize {
        self.tools.len()
    }
}

/// The specification used when an agent or a human authors a new tool.
#[derive(Debug, Clone)]
pub struct NewTool {
    pub name: String,
    pub description: String,
    pub command: String,
    pub inputs: Vec<InputSpec>,
}

/// Returns the internal tools directory for a skill.
pub fn tools_dir(skill: &LoadedPowerup) -> PathBuf {
    skill.root().join(TOOLS_DIR)
}

/// Scans `tools/` for valid powerups. Invalid tools are reported rather than
/// making the owning skill unloadable.
pub fn discover_tools(skill: &LoadedPowerup) -> ToolDiscovery {
    let mut discovery = ToolDiscovery::default();
    if !skill.manifest().is_skill() {
        discovery.problems.push(ToolProblem {
            path: skill.root().to_path_buf(),
            error: Error::SkillInvalid {
                path: skill.root().to_path_buf(),
                reason: "internal tools can only belong to a `kind: skill` powerup".to_owned(),
            },
        });
        return discovery;
    }

    let directory = tools_dir(skill);
    if let Ok(metadata) = fs::symlink_metadata(&directory)
        && metadata.file_type().is_symlink()
    {
        discovery.problems.push(ToolProblem {
            path: directory.clone(),
            error: Error::UnsupportedSymlink { path: directory },
        });
        return discovery;
    }
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return discovery,
        Err(error) => {
            discovery.problems.push(ToolProblem {
                path: directory.clone(),
                error: Error::Inspect {
                    path: directory,
                    source: error,
                },
            });
            return discovery;
        }
    };

    let mut seen = std::collections::BTreeMap::new();
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                discovery.problems.push(ToolProblem {
                    path: directory.clone(),
                    error: Error::Inspect {
                        path: directory.clone(),
                        source: error,
                    },
                });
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
                discovery.problems.push(ToolProblem {
                    path: path.clone(),
                    error: Error::Inspect {
                        path: path.clone(),
                        source: error,
                    },
                });
                continue;
            }
        };
        if file_type.is_symlink() {
            discovery.problems.push(ToolProblem {
                path: path.clone(),
                error: Error::UnsupportedSymlink { path },
            });
            continue;
        }
        if !file_type.is_dir() {
            continue;
        }

        let directory_name = name.to_string_lossy();
        match LoadedPowerup::load(&path) {
            Ok(powerup) if powerup.manifest().is_skill() => {
                discovery.problems.push(ToolProblem {
                    path: path.clone(),
                    error: Error::SkillInvalid {
                        path,
                        reason: "a tool must be executable, a flow, or a Wasm powerup, not a skill"
                            .to_owned(),
                    },
                });
            }
            Ok(powerup) if powerup.name() != directory_name => {
                discovery.problems.push(ToolProblem {
                    path: path.clone(),
                    error: Error::SkillInvalid {
                        path,
                        reason: format!(
                            "tool directory `{directory_name}` contains a manifest named `{}`; the directory and tool name must match",
                            powerup.name()
                        ),
                    },
                });
            }
            Ok(powerup) => {
                if let Some(first) =
                    seen.insert(powerup.name().to_owned(), powerup.root().to_path_buf())
                {
                    discovery.problems.push(ToolProblem {
                        path: powerup.root().to_path_buf(),
                        error: Error::DuplicatePowerup {
                            name: powerup.name().to_owned(),
                            first,
                            second: powerup.root().to_path_buf(),
                        },
                    });
                } else {
                    discovery.tools.push(SkillTool {
                        skill: skill.name().to_owned(),
                        powerup,
                    });
                }
            }
            Err(error) => discovery.problems.push(ToolProblem { path, error }),
        }
    }

    discovery
        .tools
        .sort_by(|left, right| left.name().cmp(right.name()));
    discovery
        .problems
        .sort_by(|left, right| left.path.cmp(&right.path));
    discovery
}

/// Resolves a tool by its public name inside a skill.
pub fn resolve_tool(skill: &LoadedPowerup, name: &str) -> Result<SkillTool> {
    validate_name(name).map_err(|reason| Error::InvalidName {
        name: name.to_owned(),
        reason,
    })?;
    if !skill.manifest().is_skill() {
        return Err(Error::SkillInvalid {
            path: skill.root().to_path_buf(),
            reason: "internal tools can only belong to a `kind: skill` powerup".to_owned(),
        });
    }

    let directory = tools_dir(skill);
    if let Ok(metadata) = fs::symlink_metadata(&directory)
        && metadata.file_type().is_symlink()
    {
        return Err(Error::UnsupportedSymlink { path: directory });
    }
    let path = directory.join(name);
    if let Ok(metadata) = fs::symlink_metadata(&path)
        && metadata.file_type().is_symlink()
    {
        return Err(Error::UnsupportedSymlink { path });
    }
    if !path.is_dir() {
        return Err(Error::ToolNotFound {
            skill: skill.name().to_owned(),
            name: name.to_owned(),
            dir: tools_dir(skill),
        });
    }

    let powerup = LoadedPowerup::load(&path)?;
    if powerup.manifest().is_skill() {
        return Err(Error::SkillInvalid {
            path,
            reason: "a tool must be executable, a flow, or a Wasm powerup, not a skill".to_owned(),
        });
    }
    if powerup.name() != name {
        return Err(Error::SkillInvalid {
            path,
            reason: format!(
                "tool directory `{name}` contains a manifest named `{}`; the directory and tool name must match",
                powerup.name()
            ),
        });
    }
    Ok(SkillTool {
        skill: skill.name().to_owned(),
        powerup,
    })
}

/// Creates a new command tool inside a skill.
///
/// The tool is a complete powerup directory with `powerup.yaml` and
/// `POWERUP.md`, so it can be validated, tested, packed and executed like any
/// other powerup. Creation is atomic from the caller's point of view: a
/// partially written tool is removed before an error is returned.
pub fn create_tool(skill: &LoadedPowerup, spec: &NewTool, force: bool) -> Result<SkillTool> {
    if !skill.manifest().is_skill() {
        return Err(Error::SkillInvalid {
            path: skill.root().to_path_buf(),
            reason: "internal tools can only belong to a `kind: skill` powerup".to_owned(),
        });
    }
    validate_name(&spec.name).map_err(|reason| Error::InvalidName {
        name: spec.name.clone(),
        reason,
    })?;
    if spec.command.trim().is_empty() {
        return Err(Error::EmptyCommand);
    }

    let directory = tools_dir(skill);
    if let Ok(metadata) = fs::symlink_metadata(&directory)
        && metadata.file_type().is_symlink()
    {
        return Err(Error::UnsupportedSymlink { path: directory });
    }
    fs::create_dir_all(&directory).map_err(|source| Error::CreateDir {
        path: directory.clone(),
        source,
    })?;
    let target = directory.join(&spec.name);
    if let Ok(metadata) = fs::symlink_metadata(&target) {
        if metadata.file_type().is_symlink() {
            return Err(Error::UnsupportedSymlink { path: target });
        }
        if !force {
            return Err(Error::ToolExists {
                skill: skill.name().to_owned(),
                name: spec.name.clone(),
                path: target,
            });
        }
        fs::remove_dir_all(&target).map_err(|source| Error::Remove {
            path: target.clone(),
            source,
        })?;
    }

    let description = if spec.description.trim().is_empty() {
        format!("Internal tool for the {} skill", skill.name())
    } else {
        spec.description.trim().to_owned()
    };
    let manifest = Manifest {
        name: spec.name.clone(),
        version: "0.1.0".to_owned(),
        description: description.clone(),
        author: skill.manifest().author.clone(),
        tags: Vec::new(),
        category: String::new(),
        inputs: spec.inputs.clone(),
        run: Some(RunSpec {
            command: spec.command.clone(),
            ..RunSpec::default()
        }),
        flow: None,
        wasm: None,
        kind: PowerupKind::Executable,
        sandbox: false,
        permissions: None,
    };

    fs::create_dir(&target).map_err(|source| Error::CreateDir {
        path: target.clone(),
        source,
    })?;
    let result = (|| {
        let yaml = manifest.to_yaml_string().map_err(|source| Error::Yaml {
            path: target.join(MANIFEST_FILE),
            source,
        })?;
        fs::write(target.join(MANIFEST_FILE), yaml).map_err(|source| Error::Write {
            path: target.join(MANIFEST_FILE),
            source,
        })?;
        fs::write(
            target.join(DOC_FILE),
            tool_documentation(&spec.name, &description, &spec.inputs),
        )
        .map_err(|source| Error::Write {
            path: target.join(DOC_FILE),
            source,
        })?;
        let powerup = LoadedPowerup::load(&target)?;
        Ok(SkillTool {
            skill: skill.name().to_owned(),
            powerup,
        })
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(&target);
    }
    result
}

fn tool_documentation(name: &str, description: &str, inputs: &[InputSpec]) -> String {
    let mut doc = format!("# {name}\n\n{description}\n");
    if inputs.is_empty() {
        doc.push_str("\nThis internal tool takes no inputs.\n");
    } else {
        doc.push_str(
            "\n## Inputs\n\n| Name | Type | Required | Description |\n| --- | --- | --- | --- |\n",
        );
        for input in inputs {
            doc.push_str(&format!(
                "| `{}` | {} | {} | {} |\n",
                input.name,
                input.kind.as_str(),
                if input.required { "yes" } else { "no" },
                if input.description.is_empty() {
                    "—"
                } else {
                    &input.description
                }
            ));
        }
    }
    doc.push_str(
        "\n## Usage\n\nCall this tool from the owning skill or through the Powerup MCP server.\n",
    );
    doc
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::model::InputKind;
    use std::path::Path;
    use tempfile::TempDir;

    fn write_skill(root: &Path, name: &str) {
        fs::create_dir_all(root).unwrap();
        fs::write(
            root.join(MANIFEST_FILE),
            format!("name: {name}\nversion: 0.1.0\ndescription: A skill\nkind: skill\n"),
        )
        .unwrap();
        fs::write(root.join(DOC_FILE), format!("# {name}\n")).unwrap();
    }

    #[test]
    fn creates_and_discovers_a_tool() {
        let temp = TempDir::new().unwrap();
        let skill_path = temp.path().join("demo");
        write_skill(&skill_path, "demo");
        let skill = LoadedPowerup::load(&skill_path).unwrap();
        let spec = NewTool {
            name: "lookup".to_owned(),
            description: "Look up a value".to_owned(),
            command: "echo {{query}}".to_owned(),
            inputs: vec![InputSpec {
                name: "query".to_owned(),
                kind: InputKind::String,
                required: true,
                default: None,
                description: "The value to look up".to_owned(),
                choices: Vec::new(),
            }],
        };

        let created = create_tool(&skill, &spec, false).unwrap();
        assert_eq!(created.name(), "lookup");
        assert_eq!(created.call_name(), "demo__lookup");

        let discovery = discover_tools(&skill);
        assert_eq!(discovery.len(), 1);
        assert!(discovery.problems.is_empty());
        assert_eq!(discovery.tools[0].name(), "lookup");
        assert!(discovery.tools[0].powerup.inputs()[0].required);
    }

    #[test]
    fn refuses_to_replace_a_tool_without_force() {
        let temp = TempDir::new().unwrap();
        let skill_path = temp.path().join("demo");
        write_skill(&skill_path, "demo");
        let skill = LoadedPowerup::load(&skill_path).unwrap();
        let spec = NewTool {
            name: "lookup".to_owned(),
            description: String::new(),
            command: "echo ok".to_owned(),
            inputs: Vec::new(),
        };
        create_tool(&skill, &spec, false).unwrap();
        let error = create_tool(&skill, &spec, false).unwrap_err();
        assert!(matches!(error, Error::ToolExists { .. }));
        create_tool(&skill, &spec, true).unwrap();
    }

    #[test]
    fn reports_invalid_and_duplicate_tools() {
        let temp = TempDir::new().unwrap();
        let skill_path = temp.path().join("demo");
        write_skill(&skill_path, "demo");
        let skill = LoadedPowerup::load(&skill_path).unwrap();

        let invalid = tools_dir(&skill).join("broken");
        fs::create_dir_all(&invalid).unwrap();
        fs::write(invalid.join(MANIFEST_FILE), "not: [valid").unwrap();
        fs::write(invalid.join(DOC_FILE), "# broken\n").unwrap();

        let other = tools_dir(&skill).join("other");
        fs::create_dir_all(&other).unwrap();
        fs::write(
            other.join(MANIFEST_FILE),
            "name: lookup\nversion: 0.1.0\ndescription: Duplicate\nrun:\n  command: echo ok\n",
        )
        .unwrap();
        fs::write(other.join(DOC_FILE), "# lookup\n").unwrap();
        create_tool(
            &skill,
            &NewTool {
                name: "lookup".to_owned(),
                description: "First".to_owned(),
                command: "echo ok".to_owned(),
                inputs: Vec::new(),
            },
            false,
        )
        .unwrap();

        let discovery = discover_tools(&skill);
        assert_eq!(discovery.len(), 1);
        assert_eq!(discovery.problems.len(), 2);
    }

    #[test]
    fn requires_tool_directory_and_manifest_names_to_match() {
        let temp = TempDir::new().unwrap();
        let skill_path = temp.path().join("demo");
        write_skill(&skill_path, "demo");
        let skill = LoadedPowerup::load(&skill_path).unwrap();
        let tool = tools_dir(&skill).join("other");
        fs::create_dir_all(&tool).unwrap();
        fs::write(
            tool.join(MANIFEST_FILE),
            "name: lookup\nversion: 0.1.0\ndescription: Mismatch\nrun:\n  command: echo ok\n",
        )
        .unwrap();
        fs::write(tool.join(DOC_FILE), "# lookup\n").unwrap();

        let discovery = discover_tools(&skill);
        assert!(discovery.is_empty());
        assert_eq!(discovery.problems.len(), 1);
        let error = resolve_tool(&skill, "other").unwrap_err();
        assert!(
            error
                .to_string()
                .contains("directory and tool name must match")
        );
    }

    #[test]
    fn resolves_missing_tools_with_a_clear_error() {
        let temp = TempDir::new().unwrap();
        let skill_path = temp.path().join("demo");
        write_skill(&skill_path, "demo");
        let skill = LoadedPowerup::load(&skill_path).unwrap();
        let error = resolve_tool(&skill, "missing").unwrap_err();
        assert!(matches!(error, Error::ToolNotFound { .. }));
    }
}
