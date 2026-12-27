//! The built-in blueprint catalog.

use super::{Blueprint, BlueprintFile, BlueprintInput, BlueprintLevel, BlueprintShape};

macro_rules! files {
    ($dir:literal; $($path:literal),+ $(,)?) => {
        &[
            $(BlueprintFile::new($path, include_str!(concat!("../../blueprints/", $dir, "/", $path)))),+
        ]
    };
}

const RESEARCH_FILES: &[BlueprintFile] = files!(
    "research-desk";
    "powerup.yaml",
    "POWERUP.md",
    "references/research-protocol.md",
    "references/evidence-ledger.md",
    "tools/scout/powerup.yaml",
    "tools/scout/POWERUP.md",
    "tools/scout/tests/scout.yaml",
    "tools/ledger/powerup.yaml",
    "tools/ledger/POWERUP.md",
    "tools/ledger/tests/ledger.yaml",
    "tools/brief/powerup.yaml",
    "tools/brief/POWERUP.md",
    "tools/brief/tests/brief.yaml",
);

const CODE_REVIEW_FILES: &[BlueprintFile] = files!(
    "code-review-command";
    "powerup.yaml",
    "POWERUP.md",
    "references/review-checklist.md",
    "tools/diff-digest/powerup.yaml",
    "tools/diff-digest/POWERUP.md",
    "tools/diff-digest/tests/diff-digest.yaml",
    "tools/risk-matrix/powerup.yaml",
    "tools/risk-matrix/POWERUP.md",
    "tools/risk-matrix/tests/risk-matrix.yaml",
    "tools/review-gate/powerup.yaml",
    "tools/review-gate/POWERUP.md",
    "tools/review-gate/tests/review-gate.yaml",
);

const TOOLSMITH_FILES: &[BlueprintFile] = files!(
    "agent-toolsmith";
    "powerup.yaml",
    "POWERUP.md",
    "references/tool-contract.md",
    "tools/capability-gap/powerup.yaml",
    "tools/capability-gap/POWERUP.md",
    "tools/capability-gap/tests/capability-gap.yaml",
    "tools/contract-check/powerup.yaml",
    "tools/contract-check/POWERUP.md",
    "tools/contract-check/tests/contract-check.yaml",
    "tools/tool-spec/powerup.yaml",
    "tools/tool-spec/POWERUP.md",
    "tools/tool-spec/tests/tool-spec.yaml",
);

const CONTENT_FILES: &[BlueprintFile] = files!(
    "content-foundry";
    "powerup.yaml",
    "POWERUP.md",
    "references/voice-guide.md",
    "tools/brief/powerup.yaml",
    "tools/brief/POWERUP.md",
    "tools/brief/tests/brief.yaml",
    "tools/outline/powerup.yaml",
    "tools/outline/POWERUP.md",
    "tools/outline/tests/outline.yaml",
    "tools/polish/powerup.yaml",
    "tools/polish/POWERUP.md",
    "tools/polish/tests/polish.yaml",
);

const SECURITY_FILES: &[BlueprintFile] = files!(
    "security-sweep";
    "powerup.yaml",
    "POWERUP.md",
    "references/threat-model.md",
    "tools/surface-map/powerup.yaml",
    "tools/surface-map/POWERUP.md",
    "tools/surface-map/tests/surface-map.yaml",
    "tools/finding/powerup.yaml",
    "tools/finding/POWERUP.md",
    "tools/finding/tests/finding.yaml",
    "tools/gate/powerup.yaml",
    "tools/gate/POWERUP.md",
    "tools/gate/tests/gate.yaml",
);

const RELEASE_FILES: &[BlueprintFile] = files!(
    "release-conductor";
    "README.md",
    ".mcp.json",
    "powerups/release-conductor/powerup.yaml",
    "powerups/release-conductor/POWERUP.md",
    "powerups/release-conductor/references/release-protocol.md",
    "powerups/release-conductor/tools/changelog/powerup.yaml",
    "powerups/release-conductor/tools/changelog/POWERUP.md",
    "powerups/release-conductor/tools/changelog/tests/changelog.yaml",
    "powerups/release-conductor/tools/checklist/powerup.yaml",
    "powerups/release-conductor/tools/checklist/POWERUP.md",
    "powerups/release-conductor/tools/checklist/tests/checklist.yaml",
    "powerups/release-gate/powerup.yaml",
    "powerups/release-gate/POWERUP.md",
    "powerups/release-gate/tests/release-gate.yaml",
);

const RESEARCH_DESK: Blueprint = Blueprint {
    id: "research-desk",
    title: "Research Desk",
    tagline: "Multi-pass research with source ledger and confidence rubric.",
    description: "A deep research skill that scopes a decision question, keeps an evidence ledger, and produces a brief with explicit confidence and unresolved contradictions.",
    category: "research",
    tags: &["research", "evidence", "analysis", "skill"],
    level: BlueprintLevel::Expert,
    shape: BlueprintShape::Skill,
    default_description: "A multi-pass research desk that scopes questions, records evidence, and produces decision briefs with explicit confidence.",
    inputs: &[
        BlueprintInput {
            name: "depth",
            label: "Depth",
            description: "How much evidence work the workflow should schedule.",
            default: Some("deep"),
            choices: &["quick", "deep", "exhaustive"],
        },
        BlueprintInput {
            name: "audience",
            label: "Audience",
            description: "Who will consume the final brief.",
            default: Some("technical decision makers"),
            choices: &[],
        },
    ],
    files: RESEARCH_FILES,
    next: &[
        "powerup validate <<name>>",
        "powerup tool list <<name>>",
        "powerup tool run <<name>> scout --input question=Who-should-use-this",
        "powerup test <<name>>/tools/scout",
    ],
};

const CODE_REVIEW: Blueprint = Blueprint {
    id: "code-review-command",
    title: "Code Review Command",
    tagline: "A review workflow that separates correctness, risk and merge gates.",
    description: "A skill for high-stakes code review: frame intent, rank risk surfaces, walk a failure-mode checklist, and gate the merge decision with evidence.",
    category: "engineering",
    tags: &["review", "code", "quality", "skill"],
    level: BlueprintLevel::Advanced,
    shape: BlueprintShape::Skill,
    default_description: "A disciplined code-review command with diff framing, risk ranking, and an evidence-based merge gate.",
    inputs: &[
        BlueprintInput {
            name: "stance",
            label: "Review stance",
            description: "How strict the default review should be.",
            default: Some("balanced"),
            choices: &["fast", "balanced", "strict"],
        },
        BlueprintInput {
            name: "audience",
            label: "Audience",
            description: "Who receives the review output.",
            default: Some("engineering team"),
            choices: &[],
        },
    ],
    files: CODE_REVIEW_FILES,
    next: &[
        "powerup validate <<name>>",
        "powerup tool list <<name>>",
        "powerup tool run <<name>> risk-matrix --input surface=auth",
        "powerup test <<name>>/tools/review-gate",
    ],
};

const TOOLSMITH: Blueprint = Blueprint {
    id: "agent-toolsmith",
    title: "Agent Toolsmith",
    tagline: "Turn repeated agent improvisation into tested internal tools.",
    description: "A builder skill for agents: detect a repeated capability gap, write a tool contract, create a skill tool, test it, and register the lesson.",
    category: "agent-engineering",
    tags: &["agent", "tools", "builder", "skill"],
    level: BlueprintLevel::Expert,
    shape: BlueprintShape::Skill,
    default_description: "A toolsmith skill that turns repeated agent gaps into contracted, tested internal tools.",
    inputs: &[
        BlueprintInput {
            name: "policy",
            label: "Creation policy",
            description: "How eagerly the agent may create a new tool.",
            default: Some("require-a-repeat"),
            choices: &["never", "require-a-repeat", "eager"],
        },
        BlueprintInput {
            name: "owner",
            label: "Tool owner",
            description: "Who reviews newly created tools.",
            default: Some("toolsmith"),
            choices: &[],
        },
    ],
    files: TOOLSMITH_FILES,
    next: &[
        "powerup validate <<name>>",
        "powerup tool list <<name>>",
        "powerup tool run <<name>> capability-gap --input request=normalize-ids",
        "powerup tool new <<name>> lookup --command \"echo {{query}}\" --input query:string:required",
    ],
};

const CONTENT_FOUNDRY: Blueprint = Blueprint {
    id: "content-foundry",
    title: "Content Foundry",
    tagline: "Editorial workflow from promise to outline to polished draft.",
    description: "A writing skill that protects the reader promise, builds an argument, and runs a disciplined editorial pass with evidence notes.",
    category: "writing",
    tags: &["writing", "content", "editorial", "skill"],
    level: BlueprintLevel::Advanced,
    shape: BlueprintShape::Skill,
    default_description: "A content foundry that turns a topic into an editorial brief, argument outline, and polished draft.",
    inputs: &[
        BlueprintInput {
            name: "format",
            label: "Format",
            description: "Default piece format.",
            default: Some("explainer"),
            choices: &["note", "explainer", "essay", "launch"],
        },
        BlueprintInput {
            name: "audience",
            label: "Audience",
            description: "Default reader for the content.",
            default: Some("technical decision makers"),
            choices: &[],
        },
    ],
    files: CONTENT_FILES,
    next: &[
        "powerup validate <<name>>",
        "powerup tool list <<name>>",
        "powerup tool run <<name>> brief --input topic=agent-tools",
        "powerup test <<name>>/tools/polish",
    ],
};

const SECURITY_SWEEP: Blueprint = Blueprint {
    id: "security-sweep",
    title: "Security Sweep",
    tagline: "Attack-surface mapping, evidenced findings, and release exit criteria.",
    description: "A security review skill for a concrete system or release: map trust boundaries, record root causes, verify reachability, and gate shipping.",
    category: "security",
    tags: &["security", "threat-model", "review", "skill"],
    level: BlueprintLevel::Expert,
    shape: BlueprintShape::Skill,
    default_description: "A security sweep that maps attack surface, records evidenced findings, and gates release on clear exit criteria.",
    inputs: &[
        BlueprintInput {
            name: "scope",
            label: "Default scope",
            description: "What the sweep starts from.",
            default: Some("changed-system"),
            choices: &["changed-system", "service", "release", "whole-product"],
        },
        BlueprintInput {
            name: "owner",
            label: "Security owner",
            description: "Who accepts residual risk.",
            default: Some("security owner"),
            choices: &[],
        },
    ],
    files: SECURITY_FILES,
    next: &[
        "powerup validate <<name>>",
        "powerup tool list <<name>>",
        "powerup tool run <<name>> surface-map --input system=checkout",
        "powerup test <<name>>/tools/gate",
    ],
};

const RELEASE_CONDUCTOR: Blueprint = Blueprint {
    id: "release-conductor",
    title: "Release Conductor",
    tagline: "A ship-with-evidence suite: conductor skill, tools and release gate.",
    description: "A multi-powerup suite for versioned releases: a conductor skill with internal changelog and checklist tools, plus a standalone release gate flow.",
    category: "engineering",
    tags: &["release", "delivery", "suite", "operations"],
    level: BlueprintLevel::Advanced,
    shape: BlueprintShape::Suite,
    default_description: "A release conductor suite that turns versioned shipping into a repeatable evidence gate.",
    inputs: &[
        BlueprintInput {
            name: "window",
            label: "Observation window",
            description: "How long to watch a release before closing it.",
            default: Some("60m"),
            choices: &["15m", "60m", "24h"],
        },
        BlueprintInput {
            name: "owner",
            label: "Release owner",
            description: "Who owns the release decision.",
            default: Some("release owner"),
            choices: &[],
        },
    ],
    files: RELEASE_FILES,
    next: &[
        "powerup validate <<name>>/powerups/release-conductor",
        "powerup tool list <<name>>/powerups/release-conductor",
        "powerup run <<name>>/powerups/release-gate --input version=0.1.0",
        "powerup test <<name>>/powerups/release-gate",
    ],
};

const BUILTINS: &[Blueprint] = &[
    RESEARCH_DESK,
    CODE_REVIEW,
    TOOLSMITH,
    CONTENT_FOUNDRY,
    SECURITY_SWEEP,
    RELEASE_CONDUCTOR,
];

/// Returns every built-in blueprint.
pub fn blueprints() -> &'static [Blueprint] {
    BUILTINS
}

/// Finds a blueprint by exact id.
pub fn find_blueprint(id: &str) -> Option<&'static Blueprint> {
    blueprints().iter().find(|blueprint| blueprint.id == id)
}

/// Returns the available ids in catalog order.
pub fn blueprint_ids() -> Vec<&'static str> {
    blueprints().iter().map(|blueprint| blueprint.id).collect()
}
