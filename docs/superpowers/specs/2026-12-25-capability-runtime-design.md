# Capability Runtime Design

Date: 2026-12-25
Status: proposed
Owner: Powerup maintainers

## Intent

Powerup is used by developers who build products with code-first AI agents. The
agent can already generate plausible code. The hard part is finishing long,
ambiguous, multi-file work with evidence that the result is correct.

The product must move an agent from "wrote code" to "delivered a verified
outcome". It does this with **capability packs**: executable, evaluated,
domain-specific units that combine instructions, tools, context, and an
evidence gate.

This is not a prompt library. A capability that cannot be executed and evaluated
does not count.

## Why now: the measured gap

The design targets limitations that appear independently in recent research and
developer surveys:

- METR found that agents succeed on almost 100% of tasks shorter than four
  minutes, but on less than 10% of tasks longer than about four hours. The
  bottleneck is composing long sequences of actions, not isolated knowledge.
  <https://metr.org/blog/2025-03-19-measuring-ai-ability-to-complete-long-tasks/>
- SWE-bench Pro reports that top models fall from over 70% on SWE-bench Verified
  to about 23% on realistic, previously unseen repositories. Navigation of large
  codebases, precise multi-file edits, and JavaScript/TypeScript ecosystems are
  named failure modes.
  <https://scale.com/blog/swe-bench-pro>
- Stack Overflow's 2025 survey reports that 66% of developers are most
  frustrated by AI output that is "almost right, but not quite"; 45% say
  debugging AI-generated code takes longer, and 76% do not plan to use AI for
  deployment and monitoring.
  <https://survey.stackoverflow.co/2025/ai>
- Anthropic documents "context rot": recall degrades as context grows, and
  long-horizon tasks require coherence across more tokens than the context
  window holds.
  <https://www.anthropic.com/engineering/effective-context-engineering-for-ai-agents>

The shared pain is not code generation. It is **reliable completion and
verification of long-horizon product work**.

## Goals

1. Give an agent a catalog of capabilities that each have a typed contract,
   executable tools, negative and positive evaluations, a quality rubric, and an
   evidence artifact.
2. Make long-horizon work resumable: explicit steps, persisted state,
   checkpoints, and a clear handoff when human input is required.
3. Make results reviewable: every run produces a diff, test results, checks,
   known risks, and the definition of done that was used.
4. Cover six domains at release 1, then grow through a capability compiler:
   - product engineering
   - engineering foundations
   - data and AI
   - security
   - design
   - motion and video
5. Expose the same catalog through the CLI, MCP, and the Rust library.
6. Reuse the existing Powerup execution and validation engine. Capabilities
   compose powerups; they do not fork the format.

## Non-goals

- Replacing the coding agent's model or IDE.
- Shipping every skill in every computer-science field at release 1.
- Generating production code without tests, review, and explicit deployment
  approval.
- Auto-merging or auto-deploying with no human gate.
- Claiming quality from prose alone.
- Running untrusted capability code without a permission model.
- Beating benchmark scores through dataset memorisation or hidden test leakage.

## Anti-goals

These outcomes mean the feature has failed even if the code compiles:

- A capability whose only output is a long markdown answer.
- A capability with no failing evaluation that it must reject.
- A tool that silently requires network or secrets.
- A "verified" capability whose evidence can be fabricated by the agent.
- A compiler that promotes generated capabilities without running evaluations.
- A catalog that grows faster than its regression suite.

## Approaches considered

### A. Large static skill encyclopedia

Generate hundreds or thousands of `SKILL.md` files covering every topic.

Trade-offs: fast to produce, easy to browse, but shallow. It reproduces the
current weakness: documents that an agent can read but cannot execute or verify.
Rejected as the primary architecture.

### B. Curated executable capability packs

Hand-build a smaller number of capabilities. Every capability owns tools,
tests, a rubric, and evidence.

Trade-offs: slower coverage, but each capability has a real quality bar and can
be trusted in production. Accepted as the quality foundation.

### C. Capability compiler

The agent detects a missing capability, authors a candidate from a schema, writes
tools and evaluations, runs the gate, and only then promotes it to the local
catalog.

Trade-offs: can create low-quality slop if unconstrained. Must be paired with
the gates from approach B, hidden evaluations, and explicit promotion. Accepted
as the scaling mechanism.

### Decision

Build B as the core and C as the growth path. A capability exists only when it
passes the same gate whether it was written by a human or compiled by an agent.

## System model

```text
capability.yaml       contract, permissions, workflow, quality gates
CAPABILITY.md         when to use it, decisions, failure modes, examples
tools/<name>/         executable powerups owned by the capability
evals/                positive and negative evaluation workspaces
rubric.md             human-readable quality criteria and scoring anchors
evidence/             generated at run time; not source-controlled
```

A capability is a directory. It can be built in, installed under
`~/.powerup/capabilities`, or kept in a project catalog.

### Relationship to powerups

Capabilities do not replace the three powerup kinds. They orchestrate them:

- A capability's tools are ordinary powerups, usually executables or flows.
- Powerup validation, packing, signing, and MCP exposure still apply to tools.
- A capability adds domain instructions, quality bars, evaluation, and evidence.

This keeps the format small and avoids a second execution engine.

## Capability manifest

```yaml
schema: 1
id: production-change
version: 0.1.0
domain: product-engineering
title: Production Change
description: Deliver a product change with tests and reviewable evidence.
maturity: verified
tags: [full-stack, delivery]
inputs:
  - name: task
    type: string
    required: true
  - name: repository
    type: path
    required: false
    default: .
outputs:
  - name: change
    type: artifact
    description: Patch or commit range with tests and evidence.
environment: [git, cargo, npm]
permissions:
  filesystem: workspace
  network: false
  commands: [git, cargo, npm]
quality:
  rubric: rubric.md
  min_score: 80
  required_evidence: [tests, diff, risks]
workflow:
  steps:
    - id: map
      tool: repo-map
    - id: contract
      tool: acceptance-contract
      needs: [map]
    - id: implement
      mode: agent
      handoff: implementation
      needs: [contract]
    - id: verify
      tool: evidence-gate
      needs: [implement]
evals:
  - id: happy-path
    workspace: evals/happy-path
  - id: ambiguous-request
    workspace: evals/ambiguous-request
    expect: human-question
```

Required fields:

- `id`: kebab-case, unique across built-in and local catalogs.
- `version`: semantic version.
- `domain`: one of the six domains.
- `title`, `description`: human-facing.
- At least one typed input and one typed output.
- `environment`: required executables or runtimes, checked before any mutation.
- `permissions`: filesystem scope, network boolean, command allowlist.
- `quality`: rubric path, minimum score, required evidence kinds.
- `workflow` or `playbook`: executable steps or agent instructions.
- At least two evaluations, including one negative or ambiguity case.

A workflow step is either `tool: <name>` for deterministic execution or
`mode: agent` with a named handoff. An agent step pauses the run with
`awaiting-agent`; the external agent performs the work, then submits artifacts
with `capability resume`. A playbook has no executable workflow but must declare
the same evidence and evaluations.

`maturity: verified` is a manifest claim; the runtime honours it only when a
trusted catalog attestation matches the capability and evaluation digests.
Experimental capabilities can be listed and run, but MCP marks them as
experimental.

### Tool contract

Every tool referenced by a workflow is a powerup under `tools/`. It must:

- validate with the existing `powerup validate` rules;
- declare typed inputs and a JSON or text output;
- have at least one declarative test;
- return a non-zero exit on failure;
- write artifacts under the run workspace, never outside it.

A capability can also have a `playbook` instead of a workflow when the work is
primarily judgment. A playbook must still declare required evidence and
evaluations; the agent produces the evidence through tools.

## Runtime

The runtime executes a capability against a repository:

```text
powerup capability run production-change --input task="Add passkeys" --workspace .
powerup capability resume <run-id> --answer answers.json
powerup capability apply <run-id>
```

Responsibilities:

1. **Intake**: validate inputs, environment, permissions, workspace, and tool
   availability before changing anything.
2. **Plan**: build an execution graph from workflow steps and `needs`.
3. **Execute**: run each deterministic step, capture stdout/stderr/exit code, and
   persist state after every step.
4. **Handoff**: pause at `mode: agent` or ambiguity steps with a precise request
   and the context the agent needs.
5. **Checkpoint**: store a resumable run record with the capability version,
   inputs, resolved tool versions, artifacts, and hashes.
6. **Verify**: run the evidence gate and rubric checks.
7. **Report**: emit human output and a stable JSON payload.

### Isolation and state

- By default the run creates a git worktree at
  `.powerup/runs/<run-id>/workspace`, based on the target repository's `HEAD`.
  The original branch is not modified.
- `--in-place` is an explicit opt-in for interactive work; it records the
  starting `HEAD` and refuses to continue if the live worktree changed outside
  the run.
- A run requires a git repository. A non-git directory produces a clear error
  instead of a partial write.
- The run record lives in `.powerup/runs/<run-id>/run.json`; the worktree and
  record are ignored by git by default.
- A successful run emits `change.patch`; `capability apply` applies it only
  after review. `--json` returns the worktree, patch, state and evidence paths.

The runner never calls an LLM itself. The calling agent supplies judgment; the
runner supplies isolation, deterministic execution and state. This keeps
provider choice outside the capability and makes evidence reproducible.

### Run states and resume

States are `created`, `running`, `awaiting-agent`, `awaiting-human`, `passed`,
`failed`, and `cancelled`.

- Crash recovery reloads the last checkpoint with `capability resume <run-id>`.
- An agent handoff records the requested artifact, acceptance criteria, and the
  step input. The agent submits it with
  `capability resume <run-id> --artifacts <dir>`.
- A human handoff writes `questions.json`. A human answers with
  `capability resume <run-id> --answer answers.json`.
- The same operations are available through MCP as `resume-capability`; a
  handoff result is a normal tool result with `status: awaiting-agent` or
  `status: awaiting-human`.
- Resume never silently skips a failed step. It requires an explicit `--retry`
  for steps whose failure policy allows retry.

### Long-horizon controls

- Each step has a timeout and an explicit failure policy.
- The runner pauses for a human question instead of guessing when the capability
  or the evidence gate declares ambiguity.
- Retries are bounded and only allowed for declared transient failures.
- Context is assembled per step from the capability docs, selected repository
  files, and prior step artifacts, not the entire repository.
- A step resumes from its last successful checkpoint.

### Evidence gate

Every successful run produces `evidence.json`:

```json
{
  "capability": "production-change",
  "version": "0.1.0",
  "run_id": "01J...",
  "status": "passed",
  "definition_of_done": ["tests pass", "diff reviewed", "risks listed"],
  "checks": [
    {"name": "unit-tests", "status": "passed", "command": "cargo test"},
    {"name": "diff-scope", "status": "passed", "files": 4}
  ],
  "artifacts": [{"path": "patch.diff", "sha256": "..."}],
  "risks": ["No staging deployment was performed."],
  "human_questions": []
}
```

The evidence gate rejects a run when:

- a required check is missing;
- an artifact hash does not match;
- tests failed but were reported as skipped;
- the diff touches files outside the declared permissions;
- the rubric score is below `min_score`;
- a negative evaluation produced a success status.

Evidence is a record, not a claim. The model cannot mark its own unchecked work
as passed; the runner computes status from tool outcomes.

### Root of trust

`maturity` in a capability directory is descriptive, not authoritative. A
capability is treated as verified only when the runtime finds it in a trusted
catalog record.

- Built-in capabilities are verified at compile time by a constant in the binary.
- Local capabilities are promoted by `powerup capability promote`, which writes
  a signed attestation with the existing Ed25519 signing support. The
  attestation binds the capability digest, evaluation results digest, reviewer
  identity, and promotion time.
- `powerup capability run` verifies the attestation and digests before honouring
  `verified`. A modified manifest or rubric invalidates the attestation.
- Evidence artifacts are written by the harness, not by the agent. Agent-supplied
  files are stored as untrusted inputs and hashed separately.
- Promotion is a separate command with an explicit reviewer; an agent cannot
  promote its own candidate without the signing key.

This protects against accidental self-promotion and stale manifests. It does not
claim protection against an attacker who already controls the user's signing key
and filesystem.

## Evaluation

`powerup capability eval <id>` runs every evaluation in a fresh temporary copy of
its workspace.

Evaluation kinds:

- **executable**: runs deterministic tools and the evidence gate. It must pass or
  fail deterministically and runs in CI.
- **judgment**: uses a recorded agent trace or a scripted fixture and asserts the
  required decisions, artifacts and evidence. It does not require a live model
  in CI. The trace format records model input messages, tool calls, tool
  results and final artifacts with hashes.
- **negative**: asserts that the capability refuses unsafe, ambiguous or
  incomplete input, or produces `awaiting-human`.

Each evaluation declares:

- setup inputs and required environment;
- expected status (`passed`, `failed`, `awaiting-human`);
- required checks and artifacts;
- maximum score regression;
- optional hidden checks not shown in the capability directory.

CI runs executable and recorded-trace evals. A live-agent benchmark is a
separate, scheduled measurement, not a merge gate. A capability with a flaky
evaluation cannot be verified.

Hidden checks live outside the capability directory, in the evaluator/CI
repository. They are authored independently of the capability's own examples so
that self-authored tests cannot define "verified" alone.

### Quality rubric

A rubric is not a vibe. It names criteria and anchors:

```text
Correctness     0-40  tests, type checks, acceptance criteria
Scope           0-20  changed only allowed files; no drive-by rewrites
Evidence        0-20  every required check present and reproducible
Risk handling   0-10  rollback, migration, security, unknowns
Clarity         0-10  diff and summary explain the change
```

The runner computes the mechanical portion from tool outcomes. A reviewer
computes the judgment portion and must attach evidence for each score. An
agent-produced score is advisory until a reviewer signs the attestation.

## Capability compiler

`powerup capability author <id> --domain <domain>` creates a candidate:

- manifest with typed inputs and outputs;
- `CAPABILITY.md` with when-to-use, failure modes, examples;
- one or more powerup tools under `tools/`;
- two evaluations, one positive and one negative;
- a rubric;
- a README for local development.

`powerup capability eval <id>` is mandatory. `powerup capability promote <id>`
moves a candidate from experimental to verified only when:

- validation passes;
- every evaluation passes;
- required evidence exists;
- a reviewer signs the rubric;
- the capability has no unresolved placeholders or TODOs.

The MCP action `author-capability` exposes the same compiler to agents. It
returns a candidate path and the failing checks. It never promotes
automatically.

## Domain packs

Release 1 ships one flagship capability per domain, then grows within each pack.
The first flagship set is chosen to exercise different kinds of difficulty, not
to maximise catalog count.

### Product engineering

- `production-change`: a full slice from intake to verified diff.
- Later: `auth-slice`, `database-migration`, `payment-sandbox`,
  `deploy-readiness`, `observability-baseline`.

### Engineering foundations

- `repo-archaeology`: map a repository, identify ownership boundaries, and
  produce a safe change plan.
- Later: `safe-refactor`, `test-gap`, `performance-profile`,
  `root-cause-analysis`.

### Data and AI

- `data-brief`: profile a dataset, state assumptions, and produce a reproducible
  analysis with checks.
- Later: `rag-eval`, `model-eval`, `pipeline-repair`.

### Security

- `threat-model`: map assets, entry points, trust boundaries, and evidence-backed
  risks.
- Later: `security-review`, `secret-scan`, `dependency-risk`.

### Design

- `ui-critique`: evaluate a running interface against a design system,
  accessibility, and responsive states, with screenshots as evidence.
- Later: `design-system-extract`, `responsive-audit`, `copy-review`.

### Motion and video

- `motion-spec`: turn a product interaction into a timed motion specification
  with reduced-motion fallback.
- Later: `storyboard`, `edit-plan`, `subtitle-check`, `render-check`.

## Surfaces

### CLI

```text
powerup capability list [--domain <d>] [--maturity <m>] [--tag <t>]
powerup capability show <id>
powerup capability run <id> [--input key=value] [--workspace <dir>] [--in-place] [--json]
powerup capability resume <run-id> [--answer <file>] [--artifacts <dir>] [--retry]
powerup capability apply <run-id>
powerup capability eval <id>
powerup capability author <id> --domain <d> [--force]
powerup capability promote <id> --reviewer <name> [--key <path>]
powerup capability coverage
```

### MCP

The `powerup` management tool gains:

- `list-capabilities`
- `show-capability`
- `run-capability`
- `resume-capability`
- `apply-capability`
- `eval-capability`
- `author-capability`
- `promote-capability`
- `capability-coverage`

Each capability also gets a direct MCP tool whose schema is generated from its
manifest. The tool result includes the evidence payload, not only text.

### Library

`powerup_core::capability` exposes types for manifests, discovery, runs,
evaluations, and evidence so other frontends can reuse the runtime.

## Permissions and security

- Capability permissions are a ceiling. Every tool's `permissions` must be a
  subset of the capability's permissions; validation fails otherwise.
- Filesystem writes are limited to the run worktree. `workspace` means the
  worktree, never the user's original checkout.
- Network access is off by default and is denied at the run boundary when the
  platform sandbox supports it.
- Command allowlists are exact executable names, not shell fragments. Commands
  outside the intersection of capability and tool allowlists are rejected before
  execution.
- Secrets are referenced by name and injected at run time; evidence never
  contains secret values.
- Evidence artifacts are hashed; the gate fails on mismatch.
- A capability cannot promote itself; promotion is a separate command with a
  reviewer and signing key.
- The existing sandbox and validation rules apply to every tool.
- Verified executable capabilities require the Linux sandbox. On a platform
  where the sandbox cannot enforce `network: false`, `capability run` fails
  closed with an explicit platform error; `capability show` still works.

## Metrics

Release quality is measured by:

- evaluation pass rate per capability;
- percentage of runs that produce complete evidence;
- human review acceptance rate;
- regression rate on previously passed evaluations;
- median time to a verified result;
- safety violations (out-of-scope writes, secret leakage, network without
  permission);
- coverage: domains with at least one verified capability.

Catalog size is not a primary metric.

## Delivery plan

### Milestone 1: runtime and evidence

- Capability manifest types, validation, discovery, and registry.
- Isolated worktree runner with checkpoints, handoffs, resume, and evidence.
- Signed local promotion and built-in verified catalog.
- `capability list/show/run/resume/apply/eval/promote` CLI and MCP actions.
- One exemplary capability: `production-change`, with real tools and two
  evaluations.

### Milestone 2: six-domain proof

- One verified flagship capability per domain.
- Shared evidence schema and rubric format.
- CI runs all capability evaluations.
- README and design docs for authors.

### Milestone 3: compiler

- `capability author` scaffold and validation.
- Agent-facing author/eval/promote loop over MCP.
- Hidden evaluation support and promotion review.

### Milestone 4: coverage

- Expand each pack in priority order: product engineering and engineering
  foundations first, then security and data/AI, then design and motion/video.
- Publish a coverage report generated from real evaluations, not file counts.

## Acceptance criteria

The design is implemented when:

1. A capability directory validates, lists, shows, runs, and evaluates through
   CLI and MCP.
2. A run produces resumable state and a valid `evidence.json`, and can pause at
   `awaiting-agent` or `awaiting-human` and resume with inputs.
3. A failed or missing check makes the capability run fail.
4. An agent can author a candidate capability and cannot promote it without
   passing evaluations.
5. Six flagship capabilities pass their evaluations in CI.
6. Every capability has at least one positive and one negative evaluation.
7. A modified capability cannot retain `verified` without a matching signed
   attestation.
8. All new code passes `cargo test --workspace`, `cargo clippy --workspace
   --all-targets -- -D warnings`, and `cargo fmt --all --check`.

## Risks

- **Scope explosion**: six domains can become a content project. Mitigation: one
  flagship per domain first, coverage measured by evaluations.
- **Evaluation gaming**: agents may optimise for visible checks. Mitigation:
  hidden checks, negative tests, and reviewer promotion.
- **Environment drift**: tools depend on languages and services. Mitigation:
  tool availability checks before mutation, pinned versions in evidence.
- **False confidence**: evidence can look complete while missing the real risk.
  Mitigation: rubric includes unknowns and rollback, not only green tests.
- **Runtime complexity**: a workflow engine can grow into a CI system. Mitigation:
  reuse powerup flows; keep capability runtime focused on state and evidence.

## Decisions after builder review

The builder review raised seven implementation-shaping questions. These are the
calls made here:

1. **No embedded model.** Powerup is the deterministic capability layer an
   external agent calls. Agentic steps are explicit handoffs, not an internal
   agent loop.
2. **Two evaluation tiers.** CI verifies executable tools, evidence and recorded
   traces. Live-agent benchmarks are scheduled, not merge gates.
3. **Harness-owned evidence and signed promotion.** The manifest cannot grant
   itself `verified`; local promotion uses an Ed25519 attestation over capability
   and evaluation digests.
4. **Explicit resume protocol.** `awaiting-agent` and `awaiting-human` are
   first-class states with `capability resume`.
5. **Permissions are an intersection.** The capability is a ceiling over each
   tool; verified executable runs fail closed when the platform cannot enforce
   network denial.
6. **Isolated worktrees by default.** Runs happen in a git worktree; applying a
   patch is a separate reviewed action.
7. **Pinned environment preflight.** Capabilities declare required runtimes;
   the CI image pins the toolchains used by flagship evaluations.

## Open decisions for the implementation plan

- Which flagship capability is built first after `production-change`.
- Whether the compiler lives only in core/CLI or also gets a dedicated crate.
- The exact recorded-trace schema.
