//! Parsing for `POWERUP.md` frontmatter.
//!
//! The frontmatter is deliberately compatible with the Agent Skills
//! `SKILL.md` format. Powerups that do not use frontmatter remain valid.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Agent Skills compatible metadata at the top of `POWERUP.md`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillFrontmatter {
    pub name: String,
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compatibility: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, String>,
    #[serde(
        default,
        rename = "allowed-tools",
        skip_serializing_if = "Option::is_none"
    )]
    pub allowed_tools: Option<String>,
}

impl SkillFrontmatter {
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            license: None,
            compatibility: None,
            metadata: BTreeMap::new(),
            allowed_tools: None,
        }
    }

    pub fn metadata_value(&self, key: &str) -> Option<&str> {
        self.metadata.get(key).map(String::as_str)
    }
}

/// A parsed `POWERUP.md`: optional frontmatter plus the Markdown instructions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PowerupDoc {
    pub frontmatter: Option<SkillFrontmatter>,
    pub body: String,
    pub raw: String,
}

impl PowerupDoc {
    pub fn parse(raw: &str) -> Result<Self, DocError> {
        let normalized = raw.strip_prefix('\u{feff}').unwrap_or(raw);
        let mut lines = normalized.split_inclusive('\n');

        let Some(first) = lines.next() else {
            return Ok(Self {
                frontmatter: None,
                body: String::new(),
                raw: raw.to_owned(),
            });
        };

        if !is_fence(first) {
            return Ok(Self {
                frontmatter: None,
                body: normalized.to_owned(),
                raw: raw.to_owned(),
            });
        }

        let mut yaml = String::new();
        let mut closed = false;
        for line in lines.by_ref() {
            if is_fence(line) {
                closed = true;
                break;
            }
            yaml.push_str(line);
        }

        if !closed {
            return Err(DocError::UnterminatedFrontmatter);
        }

        let frontmatter: SkillFrontmatter = serde_yaml::from_str(&yaml).map_err(DocError::Yaml)?;
        let body = lines.collect::<String>();

        Ok(Self {
            frontmatter: Some(frontmatter),
            body,
            raw: raw.to_owned(),
        })
    }

    /// Returns the frontmatter, synthesizing nothing when it is absent.
    pub fn frontmatter(&self) -> Option<&SkillFrontmatter> {
        self.frontmatter.as_ref()
    }

    /// The Markdown instructions without the frontmatter fence.
    pub fn body(&self) -> &str {
        &self.body
    }
}

fn is_fence(line: &str) -> bool {
    line.trim_end_matches(['\r', '\n']).trim_end() == "---"
}

/// Errors produced while parsing `POWERUP.md` frontmatter.
#[derive(Debug, Error)]
pub enum DocError {
    #[error("frontmatter starts with `---` but has no closing `---`")]
    UnterminatedFrontmatter,

    #[error("invalid YAML frontmatter: {0}")]
    Yaml(#[from] serde_yaml::Error),
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{DocError, PowerupDoc};

    #[test]
    fn parses_agent_skills_frontmatter() {
        let doc = PowerupDoc::parse(
            "---\nname: code-review\ndescription: Review a diff\nallowed-tools: Read Bash(git:*)\nmetadata:\n  version: \"1.2.0\"\n---\n# Code review\n\nRead the diff.\n",
        )
        .unwrap();

        let frontmatter = doc.frontmatter().unwrap();
        assert_eq!(frontmatter.name, "code-review");
        assert_eq!(frontmatter.description, "Review a diff");
        assert_eq!(
            frontmatter.allowed_tools.as_deref(),
            Some("Read Bash(git:*)")
        );
        assert_eq!(frontmatter.metadata_value("version"), Some("1.2.0"));
        assert_eq!(doc.body(), "# Code review\n\nRead the diff.\n");
    }

    #[test]
    fn keeps_documents_without_frontmatter() {
        let doc = PowerupDoc::parse("# hello\n\nNo metadata.\n").unwrap();
        assert!(doc.frontmatter().is_none());
        assert_eq!(doc.body(), "# hello\n\nNo metadata.\n");
    }

    #[test]
    fn accepts_crlf_frontmatter() {
        let doc = PowerupDoc::parse("---\r\nname: x\r\ndescription: y\r\n---\r\n# x\r\n").unwrap();
        assert_eq!(doc.frontmatter().unwrap().name, "x");
        assert_eq!(doc.body(), "# x\r\n");
    }

    #[test]
    fn rejects_unterminated_frontmatter() {
        let error = PowerupDoc::parse("---\nname: x\n# body\n").unwrap_err();
        assert!(matches!(error, DocError::UnterminatedFrontmatter));
    }

    #[test]
    fn rejects_unknown_frontmatter_fields() {
        let error =
            PowerupDoc::parse("---\nname: x\ndescription: y\nunknown: z\n---\n").unwrap_err();
        assert!(error.to_string().contains("unknown field `unknown`"));
    }
}
