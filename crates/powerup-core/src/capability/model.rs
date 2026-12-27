use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::InputSpec;

pub const CAPABILITY_MANIFEST_FILE: &str = "capability.yaml";
pub const CAPABILITY_DOC_FILE: &str = "CAPABILITY.md";
pub const CAPABILITY_SCHEMA: u32 = 1;

/// One domain of the capability catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CapabilityDomain {
    ProductEngineering,
    EngineeringFoundations,
    DataAi,
    Security,
    Design,
    MotionVideo,
}

impl CapabilityDomain {
    pub const ALL: [Self; 6] = [
        Self::ProductEngineering,
        Self::EngineeringFoundations,
        Self::DataAi,
        Self::Security,
        Self::Design,
        Self::MotionVideo,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ProductEngineering => "product-engineering",
            Self::EngineeringFoundations => "engineering-foundations",
            Self::DataAi => "data-ai",
            Self::Security => "security",
            Self::Design => "design",
            Self::MotionVideo => "motion-video",
        }
    }
}

/// How much trust a capability has earned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Maturity {
    #[default]
    Experimental,
    Verified,
}

impl Maturity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Experimental => "experimental",
            Self::Verified => "verified",
        }
    }
}

/// Filesystem scope a capability permits for its tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum FilesystemScope {
    #[default]
    Workspace,
    ReadOnly,
}

/// The permission ceiling for every tool owned by a capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct CapabilityPermissions {
    #[serde(default)]
    pub network: bool,
    #[serde(default)]
    pub filesystem: FilesystemScope,
    #[serde(default)]
    pub commands: Vec<String>,
}

/// The type of a declared capability output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputKind {
    Artifact,
    Json,
    Text,
}

/// One declared output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputSpec {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: OutputKind,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub required: bool,
}

/// The evidence rules for a capability run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QualityGate {
    pub rubric: String,
    pub min_score: u8,
    #[serde(default)]
    pub required_evidence: Vec<String>,
}

/// What a step expects the caller to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum StepMode {
    #[default]
    Tool,
    Agent,
    Human,
}

/// One step in a capability workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityStep {
    pub id: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub mode: StepMode,
    #[serde(default)]
    pub tool: Option<String>,
    #[serde(default)]
    pub handoff: Option<String>,
    #[serde(default)]
    pub inputs: BTreeMap<String, String>,
    #[serde(default)]
    pub needs: Option<Vec<String>>,
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowSpec {
    pub steps: Vec<CapabilityStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaybookSpec {
    #[serde(default)]
    pub evidence: Vec<String>,
}

/// Expected result of one evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum EvalExpectation {
    #[default]
    Passed,
    Failed,
    AwaitingAgent,
    AwaitingHuman,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityEval {
    pub id: String,
    pub workspace: String,
    #[serde(default)]
    pub expect: EvalExpectation,
    #[serde(default)]
    pub required_checks: Vec<String>,
    #[serde(default)]
    pub required_artifacts: Vec<String>,
}

/// A complete `capability.yaml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityManifest {
    pub schema: u32,
    pub id: String,
    pub version: String,
    pub domain: CapabilityDomain,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub maturity: Maturity,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub inputs: Vec<InputSpec>,
    #[serde(default)]
    pub outputs: Vec<OutputSpec>,
    #[serde(default)]
    pub environment: Vec<String>,
    #[serde(default)]
    pub permissions: CapabilityPermissions,
    pub quality: QualityGate,
    #[serde(default)]
    pub workflow: Option<WorkflowSpec>,
    #[serde(default)]
    pub playbook: Option<PlaybookSpec>,
    #[serde(default)]
    pub evals: Vec<CapabilityEval>,
}

impl CapabilityManifest {
    pub fn from_yaml_str(text: &str) -> std::result::Result<Self, serde_yaml::Error> {
        let manifest: Self = serde_yaml::from_str(text)?;
        manifest.check_invariants()?;
        Ok(manifest)
    }

    pub fn to_yaml_string(&self) -> std::result::Result<String, serde_yaml::Error> {
        serde_yaml::to_string(self)
    }

    pub fn input(&self, name: &str) -> Option<&InputSpec> {
        self.inputs.iter().find(|input| input.name == name)
    }

    fn check_invariants(&self) -> std::result::Result<(), serde_yaml::Error> {
        if self.schema != CAPABILITY_SCHEMA {
            return Err(serde::de::Error::custom(format!(
                "unsupported capability schema {}; expected {}",
                self.schema, CAPABILITY_SCHEMA
            )));
        }
        match (&self.workflow, &self.playbook) {
            (Some(_), Some(_)) => {
                return Err(serde::de::Error::custom(
                    "a capability must declare either workflow or playbook, not both",
                ));
            }
            (None, None) => {
                return Err(serde::de::Error::custom(
                    "a capability must declare a workflow or a playbook",
                ));
            }
            _ => {}
        }
        if let Some(workflow) = &self.workflow {
            if workflow.steps.is_empty() {
                return Err(serde::de::Error::custom(
                    "a capability workflow must contain at least one step",
                ));
            }
            let mut seen = BTreeSet::new();
            for step in &workflow.steps {
                if step.id.trim().is_empty() {
                    return Err(serde::de::Error::custom("workflow step id cannot be empty"));
                }
                if !seen.insert(step.id.as_str()) {
                    return Err(serde::de::Error::custom(format!(
                        "duplicate workflow step `{}`",
                        step.id
                    )));
                }
                match step.mode {
                    StepMode::Tool => {
                        if step.tool.as_deref().is_none_or(str::is_empty) {
                            return Err(serde::de::Error::custom(format!(
                                "tool step `{}` must name a tool",
                                step.id
                            )));
                        }
                        if step.handoff.is_some() {
                            return Err(serde::de::Error::custom(format!(
                                "tool step `{}` cannot declare a handoff",
                                step.id
                            )));
                        }
                    }
                    StepMode::Agent | StepMode::Human => {
                        if step.handoff.as_deref().is_none_or(str::is_empty) {
                            return Err(serde::de::Error::custom(format!(
                                "{} step `{}` must name a handoff",
                                step.mode_label(),
                                step.id
                            )));
                        }
                        if step.tool.is_some() {
                            return Err(serde::de::Error::custom(format!(
                                "{} step `{}` cannot name a tool",
                                step.mode_label(),
                                step.id
                            )));
                        }
                    }
                }
                if let Some(needs) = &step.needs {
                    for need in needs {
                        if !seen.contains(need.as_str()) {
                            return Err(serde::de::Error::custom(format!(
                                "step `{}` needs unknown or later step `{need}`",
                                step.id
                            )));
                        }
                    }
                }
            }
        }
        if self.evals.is_empty() {
            return Err(serde::de::Error::custom(
                "a capability must declare at least one evaluation",
            ));
        }
        Ok(())
    }
}

impl CapabilityStep {
    pub const fn mode_label(&self) -> &'static str {
        match self.mode {
            StepMode::Tool => "tool",
            StepMode::Agent => "agent",
            StepMode::Human => "human",
        }
    }
}

/// Returns true when `value` can be used as a single path component.
pub fn is_safe_component(value: &str) -> bool {
    !value.is_empty()
        && value != "."
        && value != ".."
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.')
        })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
schema: 1
id: demo-change
version: 0.1.0
domain: product-engineering
title: Demo Change
description: Prove the runtime.
maturity: experimental
tags: [demo]
inputs:
  - name: task
    type: string
    required: true
outputs:
  - name: change
    type: artifact
    required: true
environment: [git]
permissions:
  filesystem: workspace
  network: false
  commands: [git, echo]
quality:
  rubric: rubric.md
  min_score: 80
  required_evidence: [record]
workflow:
  steps:
    - id: record
      tool: record
      inputs:
        note: "{{task}}"
    - id: verify
      mode: agent
      handoff: implementation
      needs: [record]
evals:
  - id: happy-path
    workspace: evals/happy-path
    expect: awaiting-agent
"#;

    #[test]
    fn parses_a_valid_capability_manifest() {
        let manifest = CapabilityManifest::from_yaml_str(MANIFEST).unwrap();
        assert_eq!(manifest.id, "demo-change");
        assert_eq!(manifest.domain, CapabilityDomain::ProductEngineering);
        assert_eq!(manifest.inputs[0].name, "task");
        assert_eq!(
            manifest.workflow.as_ref().unwrap().steps[0].tool.as_deref(),
            Some("record")
        );
    }

    #[test]
    fn rejects_unknown_fields_and_wrong_schema() {
        assert!(CapabilityManifest::from_yaml_str("schema: 1\nid: x\nnope: true\n").is_err());
        let wrong = MANIFEST.replace("schema: 1", "schema: 2");
        assert!(CapabilityManifest::from_yaml_str(&wrong).is_err());
    }

    #[test]
    fn rejects_both_workflow_and_playbook() {
        let both = MANIFEST.replace("evals:", "playbook:\n  evidence: [notes]\nevals:");
        assert!(CapabilityManifest::from_yaml_str(&both).is_err());
    }

    #[test]
    fn rejects_inconsistent_step_shapes() {
        let tool_without_tool = MANIFEST.replace("      tool: record\n", "");
        assert!(CapabilityManifest::from_yaml_str(&tool_without_tool).is_err());
        let agent_without_handoff = MANIFEST.replace("      handoff: implementation\n", "");
        assert!(CapabilityManifest::from_yaml_str(&agent_without_handoff).is_err());
    }
}
