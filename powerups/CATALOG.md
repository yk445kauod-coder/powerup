# Powerup Library

77 powerups across 19 categories.

## ai (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`agent-design`](ai/agent-design/POWERUP.md) | 0.1.0 | skill | Design an agent with explicit tools, state, permissions, stop conditions, and human checkpoints. |
| [`eval-plan`](ai/eval-plan/POWERUP.md) | 0.1.0 | skill | Build an evaluation that measures whether an AI feature is correct, safe, and useful for its real users. |
| [`prompt-engineering`](ai/prompt-engineering/POWERUP.md) | 0.1.0 | skill | Write prompts that specify role, task, context, constraints, evidence, and output shape without brittle shortcuts. |
| [`rag-design`](ai/rag-design/POWERUP.md) | 0.1.0 | skill | Design retrieval-augmented generation that cites sources, handles missing evidence, and stays fresh. |

## architecture (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`adr-writer`](architecture/adr-writer/POWERUP.md) | 0.1.0 | skill | Record a durable architecture decision with context, alternatives, consequences, and review date. |
| [`api-design`](architecture/api-design/POWERUP.md) | 0.1.0 | skill | Design an HTTP, RPC, or library API that is predictable, versionable, and hard to misuse. |
| [`scalability-review`](architecture/scalability-review/POWERUP.md) | 0.1.0 | skill | Find the real bottleneck in a system and propose measured, reversible scaling work. |
| [`system-design`](architecture/system-design/POWERUP.md) | 0.1.0 | skill | Turn a product requirement into a small, operable system design with explicit trade-offs. |

## automation (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`dependency-report`](automation/dependency-report/POWERUP.md) | 0.1.0 | executable | Summarize the direct dependency tree for Cargo or npm projects. |
| [`file-inventory`](automation/file-inventory/POWERUP.md) | 0.1.0 | executable | Print a bounded inventory of files up to two directories deep for a quick repository overview. |
| [`git-changelog`](automation/git-changelog/POWERUP.md) | 0.1.0 | executable | Draft a changelog from recent Git history with a configurable commit count. |
| [`repo-todos`](automation/repo-todos/POWERUP.md) | 0.1.0 | executable | Scan a repository for TODO, FIXME, HACK, and XXX markers with a bounded output. |

## community (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`contribution-guide`](community/contribution-guide/POWERUP.md) | 0.1.0 | skill | Make it easy for a new contributor to find work, follow standards, and get a review. |
| [`issue-triage`](community/issue-triage/POWERUP.md) | 0.1.0 | skill | Turn incoming issues into clear, prioritized, reproducible work without burning out maintainers. |
| [`moderation`](community/moderation/POWERUP.md) | 0.1.0 | skill | Set and apply community rules that protect safety, include context, and survive disagreement. |
| [`release-community`](community/release-community/POWERUP.md) | 0.1.0 | skill | Prepare a community release that credits contributors, explains changes, and channels feedback. |

## creator (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`content-repurposing`](creator/content-repurposing/POWERUP.md) | 0.1.0 | skill | Turn one strong idea into multiple channel-native pieces without duplicating the same post everywhere. |
| [`scriptwriting`](creator/scriptwriting/POWERUP.md) | 0.1.0 | skill | Write a script with a strong opening, clear beats, natural spoken language, and a satisfying close. |
| [`thumbnail-brief`](creator/thumbnail-brief/POWERUP.md) | 0.1.0 | skill | Design a thumbnail concept that is legible, honest, and clickable at small sizes. |
| [`video-shotlist`](creator/video-shotlist/POWERUP.md) | 0.1.0 | skill | Plan a video with a hook, a shot list, b-roll, captions, and a clear call to action. |

## data (5)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`analytics-plan`](data/analytics-plan/POWERUP.md) | 0.1.0 | skill | Turn a product question into a measurable analysis plan with definitions, segments, and decision rules. |
| [`data-quality`](data/data-quality/POWERUP.md) | 0.1.0 | skill | Define and test the freshness, completeness, uniqueness, and validity rules that make a dataset trustworthy. |
| [`pdf-table`](data/pdf-table/POWERUP.md) | 0.3.0 | executable | Extract a positioned text table from compressed or object-stream PDF pages using Rust compiled to WebAssembly. |
| [`sql-review`](data/sql-review/POWERUP.md) | 0.1.0 | skill | Review SQL for correctness, performance, transaction safety, and data exposure before it reaches production. |
| [`visualization-review`](data/visualization-review/POWERUP.md) | 0.1.0 | skill | Review a chart or dashboard for truthful encoding, readable hierarchy, and the decision it supports. |

## design (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`brand-voice`](design/brand-voice/POWERUP.md) | 0.1.0 | skill | Define a brand voice that is recognizable, usable across contexts, and grounded in real examples. |
| [`content-design`](design/content-design/POWERUP.md) | 0.1.0 | skill | Write interface copy that helps users understand, decide, and recover without ambiguity. |
| [`design-critique`](design/design-critique/POWERUP.md) | 0.1.0 | skill | Critique visual and interaction design against the task, hierarchy, and user context rather than personal taste. |
| [`ux-flow`](design/ux-flow/POWERUP.md) | 0.1.0 | skill | Map a user journey end to end and remove friction, ambiguity, and unnecessary steps. |

## devops (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`ci-debugging`](devops/ci-debugging/POWERUP.md) | 0.1.0 | skill | Diagnose a failing CI job from logs and environment differences, then produce a reproducible fix. |
| [`dockerfile-review`](devops/dockerfile-review/POWERUP.md) | 0.1.0 | skill | Review a container image for correctness, size, security, and reproducible builds. |
| [`incident-response`](devops/incident-response/POWERUP.md) | 0.1.0 | skill | Run a calm incident response that restores service first and preserves evidence for learning. |
| [`kubernetes-review`](devops/kubernetes-review/POWERUP.md) | 0.1.0 | skill | Review Kubernetes manifests for safe rollout, resource limits, probes, security, and operability. |

## engineering (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`code-review`](engineering/code-review/POWERUP.md) | 0.2.0 | skill | Review a diff, a single file, or pasted text with evidence and a clear merge verdict. |
| [`debugging`](engineering/debugging/POWERUP.md) | 0.1.0 | skill | Find the root cause of a bug before proposing a fix, using a reproducible failure and a short hypothesis loop. |
| [`refactoring`](engineering/refactoring/POWERUP.md) | 0.1.0 | skill | Improve structure without changing behavior, with a safety net and reviewable steps. |
| [`testing-strategy`](engineering/testing-strategy/POWERUP.md) | 0.1.0 | skill | Design a test pyramid that catches real failures without turning the suite into a maintenance burden. |

## frontend (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`accessibility-audit`](frontend/accessibility-audit/POWERUP.md) | 0.1.0 | skill | Audit a web interface for WCAG-aligned access, keyboard paths, semantics, and assistive-technology behavior. |
| [`design-system`](frontend/design-system/POWERUP.md) | 0.1.0 | skill | Extend or review a design system with tokens, components, states, and adoption guidance. |
| [`motion-review`](frontend/motion-review/POWERUP.md) | 0.1.0 | skill | Make interface motion purposeful, quick, interruptible, and safe for reduced-motion users. |
| [`ui-review`](frontend/ui-review/POWERUP.md) | 0.1.0 | skill | Critique an interface against the user job, hierarchy, states, and accessibility instead of taste. |

## mobile (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`app-store-listing`](mobile/app-store-listing/POWERUP.md) | 0.1.0 | skill | Write a store listing that is accurate, searchable, and honest about what the app does. |
| [`mobile-review`](mobile/mobile-review/POWERUP.md) | 0.1.0 | skill | Review a mobile flow for touch, layout, performance, offline behavior, and platform expectations. |
| [`offline-first`](mobile/offline-first/POWERUP.md) | 0.1.0 | skill | Design a mobile experience that remains useful when the network is slow or absent. |
| [`push-notifications`](mobile/push-notifications/POWERUP.md) | 0.1.0 | skill | Design notifications that are timely, relevant, permission-respectful, and easy to control. |

## operations (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`decision-log`](operations/decision-log/POWERUP.md) | 0.1.0 | skill | Keep a lightweight log of decisions, context, alternatives, and review dates so teams stop relitigating. |
| [`meeting-notes`](operations/meeting-notes/POWERUP.md) | 0.1.0 | skill | Capture decisions, owners, deadlines, and open questions so a meeting produces action instead of a transcript. |
| [`onboarding`](operations/onboarding/POWERUP.md) | 0.1.0 | skill | Create a first-week onboarding path that gets a new teammate to a meaningful contribution quickly. |
| [`runbook`](operations/runbook/POWERUP.md) | 0.1.0 | skill | Write an operational runbook that lets an on-call engineer diagnose and recover a service safely. |

## personal (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`career-story`](personal/career-story/POWERUP.md) | 0.1.0 | skill | Shape a truthful career narrative that connects past work to the role you want next. |
| [`focus-plan`](personal/focus-plan/POWERUP.md) | 0.1.0 | skill | Design a workday that protects deep work, handles shallow tasks, and ends with a clear stopping point. |
| [`learning-plan`](personal/learning-plan/POWERUP.md) | 0.1.0 | skill | Turn a skill gap into a realistic practice plan with feedback loops and evidence of progress. |
| [`negotiation`](personal/negotiation/POWERUP.md) | 0.1.0 | skill | Prepare a negotiation around interests, constraints, alternatives, and a clear walk-away point. |

## product (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`launch-plan`](product/launch-plan/POWERUP.md) | 0.1.0 | skill | Coordinate a launch across product, engineering, support, marketing, and risk with a rollback path. |
| [`prd-writer`](product/prd-writer/POWERUP.md) | 0.1.0 | skill | Write a product requirements document that makes the problem, users, scope, and success measurable. |
| [`prioritization`](product/prioritization/POWERUP.md) | 0.1.0 | skill | Prioritize a backlog with explicit impact, confidence, effort, risk, and opportunity cost. |
| [`user-research`](product/user-research/POWERUP.md) | 0.1.0 | skill | Plan and synthesize user research that answers a decision, not a curiosity. |

## quality (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`observability-review`](quality/observability-review/POWERUP.md) | 0.1.0 | skill | Review logs, metrics, traces, and alerts for the questions an operator will ask during an incident. |
| [`performance-review`](quality/performance-review/POWERUP.md) | 0.1.0 | skill | Measure user-facing performance, locate the bottleneck, and improve it without guessing. |
| [`postmortem`](quality/postmortem/POWERUP.md) | 0.1.0 | skill | Write a blameless postmortem that explains impact, causes, detection, response, and durable follow-ups. |
| [`test-review`](quality/test-review/POWERUP.md) | 0.1.0 | skill | Review tests for whether they would catch the failure they claim to prevent. |

## research (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`competitive-analysis`](research/competitive-analysis/POWERUP.md) | 0.1.0 | skill | Compare alternatives on the dimensions that matter to a real buyer or user decision. |
| [`fact-check`](research/fact-check/POWERUP.md) | 0.1.0 | skill | Verify factual claims in a draft against primary sources and label uncertainty precisely. |
| [`literature-review`](research/literature-review/POWERUP.md) | 0.1.0 | skill | Survey a technical or academic topic with a reproducible search, synthesis, and gap analysis. |
| [`research-brief`](research/research-brief/POWERUP.md) | 0.1.0 | skill | Turn an open question into a focused brief with sources, scope, and a decision-ready synthesis. |

## security (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`dependency-audit`](security/dependency-audit/POWERUP.md) | 0.1.0 | skill | Assess third-party dependencies for known vulnerabilities, maintenance risk, and supply-chain exposure. |
| [`secrets-hygiene`](security/secrets-hygiene/POWERUP.md) | 0.1.0 | skill | Find secret handling risks and replace them with scoped, rotated, auditable access. |
| [`security-review`](security/security-review/POWERUP.md) | 0.1.0 | skill | Review a change for real security boundaries, exploit paths, and missing controls. |
| [`threat-model`](security/threat-model/POWERUP.md) | 0.1.0 | skill | Model a feature or system with assets, actors, trust boundaries, threats, and concrete mitigations. |

## startup (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`fundraising`](startup/fundraising/POWERUP.md) | 0.1.0 | skill | Build a fundraising narrative and process around evidence, milestones, and realistic use of funds. |
| [`go-to-market`](startup/go-to-market/POWERUP.md) | 0.1.0 | skill | Choose a first market, channel, message, and sales motion that fit the product and buyer. |
| [`pricing`](startup/pricing/POWERUP.md) | 0.1.0 | skill | Design pricing around value, segment willingness to pay, costs, and a testable packaging model. |
| [`startup-validation`](startup/startup-validation/POWERUP.md) | 0.1.0 | skill | Test whether a real customer will change behavior before you build a large product. |

## writing (4)

| Powerup | Version | Kind | Description |
| --- | --- | --- | --- |
| [`documentation`](writing/documentation/POWERUP.md) | 0.1.0 | skill | Build documentation that is easy to find, easy to trust, and easy to keep current. |
| [`editing`](writing/editing/POWERUP.md) | 0.1.0 | skill | Edit a draft for clarity, structure, tone, and correctness without erasing the author voice. |
| [`release-notes`](writing/release-notes/POWERUP.md) | 0.1.0 | skill | Write release notes that tell users what changed, why it matters, and what they must do. |
| [`technical-writing`](writing/technical-writing/POWERUP.md) | 0.1.0 | skill | Turn complex technical work into clear prose that a specific reader can act on. |

