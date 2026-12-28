# Powerup Library

A curated, validated catalog of **77 reusable powerups** across **19 categories**, built for
people and AI agents. Every entry has a `powerup.yaml`, a detailed `POWERUP.md`, and a
stable name. Executable entries run through `powerup run`; skill entries can be installed,
exported as `SKILL.md`, or served through MCP.

This is the largest part of the Powerup repository: a working library, not a link list.
Every file is checked by `powerup catalog powerups` and by the test suite.

## Quick start

From the repository root:

```sh
# Browse the library
powerup catalog powerups

# Search without a remote registry
powerup search security
powerup search review --category engineering
powerup list --tag testing

# Inspect and use one
powerup show code-review
powerup export skill code-review --output ./skills/code-review

# Or install it into your personal store
powerup install powerups/engineering/code-review
powerup run automation/git-changelog --input count=10
```

`powerup catalog` also produces machine-readable output and committed indexes:

```sh
powerup --json catalog powerups
powerup catalog powerups --output powerups/catalog.json
powerup catalog powerups --output powerups/CATALOG.md
```

## Categories

| Category | Powerups | Focus |
| --- | ---: | --- |
| `engineering` | 4 | code review, debugging, refactoring, testing |
| `frontend` | 4 | UI, accessibility, design systems, motion |
| `architecture` | 4 | system design, ADRs, APIs, scalability |
| `devops` | 4 | CI, containers, Kubernetes, incidents |
| `security` | 4 | security review, threat modeling, secrets, dependencies |
| `data` | 5 | SQL, quality, analytics, visualization, PDF tables |
| `ai` | 4 | prompts, RAG, agents, evals |
| `product` | 4 | PRDs, research, prioritization, launch |
| `writing` | 4 | technical writing, docs, release notes, editing |
| `design` | 4 | critique, UX flows, voice, content design |
| `research` | 4 | briefs, competition, fact-checking, literature |
| `operations` | 4 | notes, decisions, runbooks, onboarding |
| `creator` | 4 | video, thumbnails, scripts, repurposing |
| `personal` | 4 | learning, career, negotiation, focus |
| `startup` | 4 | validation, pricing, fundraising, GTM |
| `community` | 4 | contribution, triage, moderation, releases |
| `quality` | 4 | tests, performance, observability, postmortems |
| `mobile` | 4 | mobile UX, listings, notifications, offline |
| `automation` | 4 | executable Git/repo utilities |

The complete generated table is in [`CATALOG.md`](CATALOG.md).

The four `automation` entries use POSIX `sh`, `git`, `find`, and `grep`; on Windows,
run them under WSL or Git Bash. `data/pdf-table` is a self-contained executable that
extracts positioned tables from text, encrypted, vector-ruled, and image-only
scanned PDFs with a Rust guest compiled to WebAssembly and an embedded OCR engine.

## Featured collections

Collections are opinionated starting points. They are plain YAML so a team can edit
them, review them, and pass them to an agent or install script.

- [`ship-it`](collections/ship-it.yaml) — review, test, release, and learn from a change.
- [`full-stack`](collections/full-stack.yaml) — product surface from UI to data.
- [`ai-team`](collections/ai-team.yaml) — prompts, retrieval, agents, evals, and safety.
- [`startup`](collections/startup.yaml) — validate, price, raise, and launch.
- [`content-studio`](collections/content-studio.yaml) — write, edit, film, and repurpose.
- [`security-program`](collections/security-program.yaml) — model, review, audit, respond.
- [`maintainer`](collections/maintainer.yaml) — run a healthy open-source project.
- [`engineering-manager`](collections/engineering-manager.yaml) — plan, decide, onboard, and grow.

Use one by reading its `powerups` list and installing each name, or hand the
collection file to an agent as context.

## How a catalog entry is structured

```text
powerups/<category>/<name>/
  powerup.yaml    # identity, tags, category, inputs, optional run command
  POWERUP.md      # agent instructions, frontmatter, workflow, safety
  scripts/        # optional helper scripts (copied by export/pack)
  references/     # optional checklists and durable notes
  tests/          # optional declarative tests/*.yaml for executable entries
  fixtures/       # optional offline inputs used by tests
```

An entry is valid only when the H1 matches the name, the manifest and documentation
agree, tags are clean, and any `run.command` parses. `powerup catalog` enforces unique
names across the whole tree.

## Use with agents

Start the MCP server in a project and point it at this catalog:

```sh
cd /path/to/project
powerup integrate .
powerup mcp
```

The MCP server exposes the `powerup` tool plus one tool per executable entry discovered
under `./powerups`. Skill entries are resources and prompts, so an agent can read the
workflow before it acts.

## Quality bar

- Skills state when to use them, a concrete workflow, a quality bar, an output shape,
  and safety limits.
- Executable entries are bounded by default, print a clear command in their docs,
  and ship `tests/*.yaml` that `powerup test` can run offline.
- No entry contains live credentials, customer data, or hidden network dependencies in
  its instructions.
- The catalog is validated in CI; broken entries fail the build.

## Contributing a powerup

```sh
powerup new my-powerup --category engineering
# edit powerup.yaml and POWERUP.md
powerup validate my-powerup
cp -r my-powerup powerups/engineering/my-powerup
powerup catalog powerups
```
