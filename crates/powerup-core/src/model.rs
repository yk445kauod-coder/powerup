use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_yaml::Value;

/// The name of the manifest file that describes a powerup.
pub const MANIFEST_FILE: &str = "powerup.yaml";
/// The name of the human and agent friendly documentation file.
pub const DOC_FILE: &str = "POWERUP.md";

/// A complete `powerup.yaml` document.
///
/// Unknown fields are rejected on purpose: a typo in a manifest should be a
/// clear error instead of a silently ignored setting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Optional catalog category, for example `security` or `frontend`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub category: String,
    #[serde(default)]
    pub inputs: Vec<InputSpec>,
    /// Executable powerups run a command. Skill-only powerups carry instructions
    /// and are consumed by agents without running anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<RunSpec>,
    /// A multi-step workflow. Only valid with `kind: flow`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flow: Option<FlowSpec>,
    /// A Rust implementation compiled to WebAssembly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wasm: Option<WasmSpec>,
    #[serde(default, skip_serializing_if = "PowerupKind::is_default")]
    pub kind: PowerupKind,
    /// Opt in to capability-gated execution.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sandbox: bool,
    /// Capabilities the sandbox grants. Omitted means deny network and writes,
    /// read only the powerup directory and the system runtime.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Permissions>,
}

impl Manifest {
    pub fn from_yaml_str(yaml: &str) -> std::result::Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(yaml)
    }

    pub fn to_yaml_string(&self) -> std::result::Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }

    pub fn input(&self, name: &str) -> Option<&InputSpec> {
        self.inputs.iter().find(|input| input.name == name)
    }

    pub fn input_names(&self) -> Vec<&str> {
        self.inputs
            .iter()
            .map(|input| input.name.as_str())
            .collect()
    }

    /// The catalog category, or `uncategorized` when absent.
    pub fn category_label(&self) -> &str {
        if self.category.is_empty() {
            "uncategorized"
        } else {
            &self.category
        }
    }

    pub fn run_command(&self) -> Option<&str> {
        self.run.as_ref().map(|run| run.command.as_str())
    }

    /// Returns whether the powerup can be executed, including flows and Wasm.
    pub fn is_executable(&self) -> bool {
        self.run.is_some() || self.flow.is_some() || self.wasm.is_some()
    }

    pub fn is_skill(&self) -> bool {
        self.kind == PowerupKind::Skill
    }

    pub fn is_flow(&self) -> bool {
        self.kind == PowerupKind::Flow
    }
}

/// A WebAssembly implementation built from Rust source.
///
/// The artifact is a `.wasm` file in the powerup directory. The optional source
/// is the `.rs` file `powerup build` compiles; keeping it in the package makes
/// the capability auditable without requiring a registry download.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WasmSpec {
    pub artifact: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u64>,
}

/// How a powerup is consumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PowerupKind {
    /// Runs a command through `powerup run`.
    #[default]
    Executable,
    /// Instructions for an agent, optionally with scripts and references.
    Skill,
    /// Runs a sequence of command and powerup steps.
    Flow,
}

impl PowerupKind {
    pub const fn is_default(&self) -> bool {
        matches!(self, Self::Executable)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Executable => "executable",
            Self::Skill => "skill",
            Self::Flow => "flow",
        }
    }
}

impl std::fmt::Display for PowerupKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// One declared input of a powerup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputSpec {
    pub name: String,
    #[serde(rename = "type", default)]
    pub kind: InputKind,
    #[serde(default)]
    pub required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<Value>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Value>,
}

impl InputSpec {
    /// Validates a raw string from the CLI and returns its canonical form.
    pub fn normalize_raw(&self, raw: &str) -> std::result::Result<String, String> {
        self.normalize_raw_at(raw, None)
    }

    /// Validates a raw value, resolving a relative path against `base`.
    pub fn normalize_raw_at(
        &self,
        raw: &str,
        base: Option<&std::path::Path>,
    ) -> std::result::Result<String, String> {
        let normalized = match self.kind {
            InputKind::String => raw.to_owned(),
            InputKind::Integer => raw
                .trim()
                .parse::<i64>()
                .map(|value| value.to_string())
                .map_err(|_| format!("`{raw}` is not an integer"))?,
            InputKind::Number => {
                let value = raw
                    .trim()
                    .parse::<f64>()
                    .map_err(|_| format!("`{raw}` is not a number"))?;
                if !value.is_finite() {
                    return Err(format!("`{raw}` is not a finite number"));
                }
                value.to_string()
            }
            InputKind::Boolean => match raw.trim().to_ascii_lowercase().as_str() {
                "true" => "true".to_owned(),
                "false" => "false".to_owned(),
                _ => return Err(format!("`{raw}` is not a boolean (use true or false)")),
            },
            InputKind::Path => {
                let path = std::path::Path::new(raw);
                if path.as_os_str().is_empty() {
                    return Err("path is empty".to_owned());
                }
                if path.is_absolute() {
                    raw.to_owned()
                } else {
                    let base = match base {
                        Some(base) => base.to_path_buf(),
                        None => std::env::current_dir().map_err(|error| {
                            format!("cannot resolve the current directory: {error}")
                        })?,
                    };
                    base.join(path).display().to_string()
                }
            }
        };

        if !self.choices.is_empty() {
            let mut allowed = Vec::new();
            let mut matched = false;
            for choice in &self.choices {
                let text = value_to_string(self.kind, choice)?;
                if text == normalized {
                    matched = true;
                }
                allowed.push(text);
            }
            if !matched {
                return Err(format!(
                    "`{normalized}` is not one of: {}",
                    allowed.join(", ")
                ));
            }
        }

        Ok(normalized)
    }

    /// Returns the declared default as a canonical string.
    pub fn default_string(&self) -> std::result::Result<Option<String>, String> {
        self.default
            .as_ref()
            .map(|value| value_to_string(self.kind, value))
            .transpose()
    }
}

/// The value type of an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InputKind {
    #[default]
    String,
    Integer,
    Number,
    Boolean,
    Path,
}

impl InputKind {
    pub const ALL: [Self; 5] = [
        Self::String,
        Self::Integer,
        Self::Number,
        Self::Boolean,
        Self::Path,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Integer => "integer",
            Self::Number => "number",
            Self::Boolean => "boolean",
            Self::Path => "path",
        }
    }
}

impl std::fmt::Display for InputKind {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// The command a powerup runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct RunSpec {
    pub command: String,
    /// Extra environment variables, rendered with the declared inputs.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    /// Kill the command after this many seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u64>,
    /// Working directory for the command. The default keeps the caller's cwd.
    #[serde(default, skip_serializing_if = "WorkingDirectory::is_inherit")]
    pub cwd: WorkingDirectory,
}

/// Where a powerup command runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkingDirectory {
    /// Inherit the caller's working directory.
    #[default]
    Inherit,
    /// Run from the powerup's own directory.
    Powerup,
}

impl WorkingDirectory {
    pub const fn is_inherit(&self) -> bool {
        matches!(self, Self::Inherit)
    }
}

/// A multi-step workflow declared by `kind: flow`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct FlowSpec {
    #[serde(default)]
    pub steps: Vec<FlowStep>,
    /// Optional final output template, rendered after the last step.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub output: String,
}

/// One step in a flow.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct FlowStep {
    pub id: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Name or path of another powerup to run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub powerup: Option<String>,
    /// Command template to run directly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Inputs passed to a child powerup, rendered from flow state.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub inputs: BTreeMap<String, String>,
    /// Environment variables for a command step.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<u64>,
    #[serde(default, skip_serializing_if = "WorkingDirectory::is_inherit")]
    pub cwd: WorkingDirectory,
    /// Run this step only when the condition is truthy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// IDs of earlier steps that must finish first.
    ///
    /// When omitted, a step depends on the step before it, preserving the
    /// sequential default. `needs: []` starts a step independently, so it can
    /// run concurrently with its siblings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs: Option<Vec<String>>,
    /// Retry a failed step with exponential backoff.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry: Option<RetrySpec>,
    /// Continue after a failed step. The flow still reports failure.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub continue_on_error: bool,
}

/// Retry policy for one flow step.
///
/// `attempts` is the total number of tries, including the first one. The delay
/// before retry `n` is `delay_ms * backoff^(n-1)`, capped at 60 seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RetrySpec {
    #[serde(default = "default_retry_attempts")]
    pub attempts: u32,
    #[serde(default = "default_retry_delay_ms")]
    pub delay_ms: u64,
    #[serde(default = "default_retry_backoff")]
    pub backoff: f64,
}

impl Default for RetrySpec {
    fn default() -> Self {
        Self {
            attempts: default_retry_attempts(),
            delay_ms: default_retry_delay_ms(),
            backoff: default_retry_backoff(),
        }
    }
}

impl RetrySpec {
    /// Delay before the retry after `failed_attempt` (1-based), capped at 60s.
    pub fn delay_after(&self, failed_attempt: u32) -> u64 {
        let exponent = failed_attempt.saturating_sub(1) as i32;
        let delay = self.delay_ms as f64 * self.backoff.powi(exponent);
        if !delay.is_finite() || delay >= 60_000.0 {
            60_000
        } else {
            delay.round() as u64
        }
    }
}

const fn default_retry_attempts() -> u32 {
    3
}

const fn default_retry_delay_ms() -> u64 {
    250
}

const fn default_retry_backoff() -> f64 {
    2.0
}

/// Converts a YAML scalar into the canonical string form used for substitution.
pub fn value_to_string(kind: InputKind, value: &Value) -> std::result::Result<String, String> {
    match kind {
        InputKind::String => match value {
            Value::String(text) => Ok(text.clone()),
            other => Err(format!(
                "expected a string default, found `{}`",
                scalar_label(other)
            )),
        },
        InputKind::Integer => match value {
            Value::Number(number) => number
                .as_i64()
                .map(|value| value.to_string())
                .ok_or_else(|| "expected an integer default".to_owned()),
            other => Err(format!(
                "expected an integer default, found `{}`",
                scalar_label(other)
            )),
        },
        InputKind::Number => match value {
            Value::Number(number) => number
                .as_f64()
                .filter(|value| value.is_finite())
                .map(|value| value.to_string())
                .ok_or_else(|| "expected a finite number default".to_owned()),
            other => Err(format!(
                "expected a number default, found `{}`",
                scalar_label(other)
            )),
        },
        InputKind::Boolean => match value {
            Value::Bool(value) => Ok(value.to_string()),
            other => Err(format!(
                "expected a boolean default, found `{}`",
                scalar_label(other)
            )),
        },
        InputKind::Path => match value {
            Value::String(text) if !text.is_empty() => Ok(text.clone()),
            other => Err(format!(
                "expected a path string, found `{}`",
                scalar_label(other)
            )),
        },
    }
}

fn scalar_label(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Sequence(_) => "list",
        Value::Mapping(_) => "mapping",
        Value::Tagged(_) => "tagged value",
    }
}

/// Capabilities a sandboxed powerup asks for.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Permissions {
    /// Allow outbound and listening sockets.
    #[serde(default)]
    pub network: bool,
    /// Filesystem access, resolved relative to the powerup directory when not absolute.
    #[serde(default, skip_serializing_if = "FilePermissions::is_empty")]
    pub files: FilePermissions,
    /// Executables the child may start. Empty means only the declared command;
    /// `*` means any executable readable in the sandbox.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<String>,
}

impl Permissions {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilePermissions {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub read: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub write: Vec<PathBuf>,
}

impl FilePermissions {
    pub fn is_empty(&self) -> bool {
        self.read.is_empty() && self.write.is_empty()
    }
}
