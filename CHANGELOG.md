# Changelog

All notable changes to Powerup are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [0.18.0] - 2026-12-25

### Added

- Capability runtime foundation: `capability.yaml`, recursive tool validation,
  local discovery under `./capabilities` and `~/.powerup/capabilities`, isolated
  git worktrees, agent/human handoffs, resumable `run.json` state, change
  patches and an evidence gate.
- `powerup capability list`, `show`, `validate`, `run` and `resume` with human
  and `--json` output.
- MCP actions `list-capabilities`, `show-capability`, `validate-capability`,
  `run-capability` and `resume-capability`.
- `examples/capability-demo` proves tool execution, handoff, resume and evidence.

### Hardened

- Capability inputs now resolve defaults, reject unknown names and enforce
  required/typed values before any mutation.
- Runs canonicalize their workspace and capability root, guard against manifest
  drift, reject unsafe step ids, require at least one agent artifact, and
  propagate human answers to later step templates.
- Tool steps enforce capability permission limits and per-step timeouts.
- Change patches use a temporary git index, so `--in-place` runs no longer
  stage the user's files.
- `capability resume --retry` re-runs failed steps; resume errors persist a
  failed state instead of leaving a stuck running run.

## [0.17.0] - 2026-12-25

### Added

- Six built-in **deep blueprints** for complete skills and suites:
  `research-desk`, `code-review-command`, `agent-toolsmith`,
  `content-foundry`, `security-sweep` and `release-conductor`.
- `powerup blueprint list`, `powerup blueprint show` and
  `powerup blueprint create` with human and `--json` output. `create` accepts
  typed `--set KEY=VALUE` values, `--output`, `--description`, `--author`,
  `--category` and `--force`.
- The blueprint builder renders into a hidden staging directory, validates every
  generated manifest recursively (including skill tools), rejects unsafe
  template paths, refuses to overwrite without `--force`, and keeps a backup
  while replacing a destination.
- MCP actions `list-blueprints`, `show-blueprint` and `create-blueprint`, with
  generated JSON payloads for blueprint inputs, files and build results.
- `release-conductor` demonstrates a multi-powerup suite: a conductor skill with
  internal changelog and checklist tools, a standalone release gate flow, and a
  ready-made `.mcp.json`.

### Changed

- README documents the blueprint catalog, builder guarantees, suite workflow and
  MCP actions, and the CLI reference includes the new commands.

## [0.16.0] - 2026-12-25

### Added

- Skills can carry executable **internal tools** under their `tools/` directory.
  Each tool is a normal powerup (command, flow, or Wasm) with its own
  `powerup.yaml`, `POWERUP.md`, inputs and tests. Tools are packed, installed and
  exported with their owning skill, and are validated recursively by
  `powerup validate`.
- MCP exposes every skill tool as `<skill>__<tool>`, with a generated JSON Schema.
  `prompts/get` now lists the skill's tools and their inputs, and tool results
  include `skill` and `tool` fields.
- The `powerup` management tool gained `list-tools`, `show-tool`, `run-tool` and `create-tool`
  actions. `create-tool` authors a validated command tool inside a skill and
  `run-tool` calls it immediately, so an agent can extend its own toolbelt without
  restarting the MCP server.
- New CLI commands `powerup tool list`, `powerup tool show`, `powerup tool run` and
  `powerup tool new`, with human and `--json` output.
- New `examples/skill-toolbox` example with a command tool, a flow tool and a
  declarative test, plus README documentation for the internal tool workflow.

### Changed

- `powerup show` includes a skill's internal tools and reports broken tool
  directories without hiding the skill.
- Skill export preserves `tools/` alongside `scripts/`, `references/` and
  `assets/`.

## [0.15.0] - 2026-12-25

### Added

- Flow steps accept an optional `needs` list. Omitted `needs` keeps the previous
  sequential dependency; `needs: []` starts an independent step immediately and
  `needs: [a, b]` waits for named earlier steps. Independent steps now execute
  concurrently, while flow results stay in declaration order.
- A failed dependency blocks its dependents with a clear skipped result and the
  original exit code; `continue_on_error: true` allows dependents to run. The
  new dependency rules are validated for unknown, self, duplicate and forward
  references.
- `powerup plan`, `powerup show`, JSON plan output and the MCP `plan` action
  expose explicit `needs` declarations. A new `examples/parallel-flow` example and
  regression tests cover concurrent execution, transitive dependencies, joins,
  blocked dependents and validation failures.
- `pdf-table` 0.5.0 embeds an offline OCR engine for image-only scans. It
  decodes placed image XObjects, binarizes with Otsu, estimates and corrects
  skew, segments glyphs with connected components, groups lines and words, and
  classifies six DejaVu font families from compact embedded templates. OCR word
  boxes and detected rules feed the same row/column reconstruction as text PDFs.
- Image XObjects now decode JPEG, CCITT Group 3/4 fax, LZW, raw gray/RGB/CMYK,
  indexed, and image-mask samples; unsupported JPX/JBIG2 data fails with a clear
  page-level error.
- `pdf-table` 0.4.0 reads password-protected PDFs with the PDF Standard Security
  Handler: RC4 40/128-bit, AES-128, and AES-256 revisions 5 and 6, with user or
  owner passwords. Strings, object streams, and page streams are decrypted
  before parsing.
- Vector-ruled tables are now first-class: path operators and the current
  transformation matrix are tracked, vertical rules become column boundaries,
  and cell text remains the source of values.
- Searchable scanned PDFs are covered by regression fixtures and tests.
  Image-only RGB, JPEG, and rotated scans are covered by OCR regression fixtures;
  unreadable scans and explicitly disabled OCR still report actionable errors.

### Changed

- `pdf-table` documentation, manifest, catalog metadata, and test matrix now
  describe the expanded PDF scope.

## [0.14.0] - 2026-12-27

### Added

- Rust/WebAssembly executable powerups. A manifest declares `wasm.artifact`,
  optional `wasm.source` and optional `wasm.timeout_seconds`; `powerup run`
  executes the guest with the built-in `wasmi` runtime, and `powerup plan`,
  `powerup validate`, `powerup show`, `powerup pack`, `powerup install` and
  `powerup test` understand the new execution mode.
- `powerup new <name> --wasm` scaffolds a Rust guest and builds it immediately,
  so the generated powerup passes `powerup test` and `powerup run` without a
  second command.
- `powerup build <path|name>` compiles `wasm.source` with Cargo for
  `wasm32-unknown-unknown` and copies the result to `wasm.artifact`. It can build
  from a source checkout even when the artifact has not been checked in yet.
- The guest ABI (`powerup_alloc`, `powerup_run`, `powerup_output_ptr`,
  `powerup_output_len`) and JSON request/response contract are documented in the
  README. Path inputs arrive as base64 `files`; guest output is captured and
  non-zero exit codes are propagated.
- Fuel metering and caller-selected timeouts bound Wasm execution. Guests import
  no host functions, so they cannot read files, use the network or spawn
  processes on their own.
- Wasm integration tests run the checked-in `pdf-table` artifact; manifest tests
  cover round-tripping, conflicting `run`/`wasm` sections, and unsafe artifact
  paths.

### Changed

- `pdf-table` 0.3.0 is a Rust guest compiled to WebAssembly. It follows the page
  tree, expands object streams, decodes Flate/ASCII85/ASCIIHex/RunLength data,
  applies `/ToUnicode` CMaps, removes page titles, footers, repeated headers and
  summary rows, keeps the densest table band and preserves CSV quoting for cells
  that contain commas. The Python implementation is removed.
- `powerup install` and `powerup pack` skip `target/`, `.powerup-target/` and
  `.git/`, so a Rust workspace build directory never lands in the user store or
  a portable archive.
- Removed the contributor-only Python demo generator. The checked-in screenshots,
  GIF and MP4 remain, and `demo/README.md` documents how to reproduce the terminal
  session with the Rust binary.

## [0.13.0] - 2026-12-27

### Added

- `powerup test --all [catalog]` runs every executable and flow suite in a
  catalog, reports suites with no `tests/` directory, and exits non-zero when the
  catalog is not test-covered. It is the catalog quality gate used in CI.
- `path` inputs resolve relative values against the caller's working directory,
  so `powerup run pdf-table --input pdf=report.pdf` works from any directory,
  including after `powerup install`.
- Declarative tests for `dependency-report`, `file-inventory`, `git-changelog`
  and `repo-todos`, bringing every executable catalog entry under test.
- `stdout_not_contains` and `stderr_not_contains` assertions are documented and
  tested in the Rust runner.

### Changed

- `pdf-table` is now a real extractor for compressed PDFs: it follows the page
  tree, expands object streams, decodes Flate/ASCII85/ASCIIHex/RunLength data,
  applies `/ToUnicode` CMaps, removes page titles, footers, repeated headers and
  summary rows, and keeps only the densest table band. It remains dependency-free
  and ships fixtures for compressed and object-stream PDFs.
- `code-review` reviews three scopes explicitly: a diff or pull request, one
  whole file, or pasted text. It no longer assumes a git diff exists and reports
  a scope in its verdict.
- Missing-powerup errors and `powerup search` results now include an actionable
  install hint.

### Fixed

- `powerup run` now resolves relative `path` inputs from the directory the user
  invoked it in, instead of the powerup's own directory.
- PDF page selection follows the page tree rather than counting every stream, so
  metadata and object streams are not mistaken for pages.
- PDF malformed or unsupported input returns a clear exit code 2 message instead
  of a traceback.

## [0.12.0] - 2026-12-25

### Added

- `powerup graph [path] [--dot] [--check]` builds a static dependency graph for a
  catalog. It resolves flow child references by relative path or catalog name,
  loads nested children, reports missing edges and cycles, emits Graphviz DOT and
  returns exit code 1 from `--check` when the graph is unhealthy.
- `--json` output for `powerup graph`, with stable nodes, edges, cycles, missing
  children and catalog problems.
- A real demo pipeline captures `plan`, `run`, `test` and `graph` from the
  binary, renders terminal screenshots, synthesizes a soundtrack and produces a
  1600x900 MP4 and GIF.

### Changed

- The README demo is now a real CLI session with screenshots and an MP4 that has
  audio. The Blender scene and mock terminal cards were removed.

## [0.11.0] - 2026-12-25

### Added

- Flow steps accept a `retry` policy with `attempts`, `delay_ms` and `backoff`.
  Failed commands and child powerups retry with exponential backoff, capped at
  60 seconds; validation limits attempts to 1-10, delay to 60 seconds and
  backoff to 1.0-10.0.
- Flow results expose `attempts` for every step in the Rust API, `--json`
  output, MCP payloads and the `steps.<id>.attempts` template value.
- `powerup plan` includes retry policies so an agent can inspect retry behavior
  before execution.

### Changed

- Flow execution now retries before applying `continue_on_error`, and the final
  attempt is the one reflected in the step output and exit code.

## [0.10.0] - 2026-12-25

### Added

- `powerup plan <name> [--input key=value]` renders the exact command or flow
  steps without spawning a process. Static child powerups expand recursively;
  values that depend on earlier step output remain as templates and are marked
  `dynamic`.
- The MCP management tool exposes the same `plan` action, so agents can inspect
  a capability before running it.
- `powerup plan --json` returns a structured plan with inputs, commands, env,
  timeouts, conditions, child plans and dynamic markers.

### Changed

- The README now documents inspection-before-execution, the plan command, and
  the MCP `plan` action.
- The README ships a Blender-rendered hero, a static flow diagram, a real CLI
  capture and a four-second looping demo. The Mermaid block was replaced so the
  page renders in clients that cannot render rich diagrams.

## [0.9.0] - 2026-12-25

### Added

- `kind: flow` powerups compose ordered command and powerup steps. Each step can
  read earlier output through `steps.<id>.stdout`, `stderr`, `output`,
  `exit_code` and `success`, and can be skipped with a `when` condition.
- Flow steps support child powerups by name or relative path, rendered child
  inputs, `env`, `timeout_seconds`, `cwd`, `continue_on_error`, and nested flows
  with a 32-level guard against cycles.
- `powerup new <name> --flow` scaffolds a two-step flow with a passing test.
- `powerup run` reports flow step results and the final `flow.output`; JSON output
  includes `kind: "flow"`, `output` and the complete `steps` array.
- MCP `run` and per-powerup tools return flow results; `powerup test` and the MCP
  `test` action run flow tests too.
- `examples/greeting-flow` demonstrates child composition, captured state, a
  conditional step and a combined output.

### Changed

- Validation now checks flow step ids, step ambiguity, template references,
  command/env/timeout rules and flow output templates.
- README rebuilt around a scannable install path, 60-second tour, kind comparison,
  format reference, CLI/MCP tables, library map, security model, troubleshooting
  and FAQ, with corrected platform and prebuilt-binary guidance.
- README documents the flow format, conditions, state keys and CLI/MCP behaviour.

## [0.8.0] - 2026-12-25

### Added

- `powerup test [path|name]` runs declarative `tests/*.yaml` scenarios with
  inputs, expected exit code, and stdout/stderr assertions. Failing tests exit
  with code 1 and include a short output excerpt; JSON output is supported.
- `data/pdf-table`, a self-contained executable powerup that extracts positioned
  text tables from PDF pages, with offline CSV/JSON fixtures and passing
  declarative tests.
- `run.cwd: powerup` runs a command from the powerup directory, so portable
  powerups can reference their own scripts and fixtures.
- `powerup new` scaffolds a passing `tests/hello.yaml` for executable powerups,
  and `powerup test` is available through the MCP management tool.
- The hello example and the PDF powerup now ship declarative tests that run in CI.
- The library now contains 77 powerups across 19 categories.

### Changed

- README documents the declarative test format, `run.cwd`, and the `powerup test`
  workflow.


## [0.7.0] - 2026-12-25

### Added

- A validated Powerup Library with 76 reusable powerups across 19 categories,
  including executable Git/repository automation. See `powerups/CATALOG.md`.
- Eight curated collections for shipping, full-stack work, AI teams, startups,
  content, security, maintainers, and engineering managers.
- `powerup catalog [path]` with human, Markdown, and JSON output; duplicate
  detection; and CI-friendly exit codes.
- `--category` on `powerup new`, and the `category` manifest field.
- Recursive discovery under `./powerups/<category>/<name>` for list, show, run,
  search, install, and MCP tools.
- `powerup list --category/--tag/--kind` and local `powerup search` without a
  remote registry.
- A catalog test suite and CI check that fail on invalid, duplicate, or
  collection-referenced-missing powerups.

### Changed

- `powerup list` now shows the catalog category and discovers nested entries.
- `powerup search` searches locally by default and switches to a remote registry
  only when `--registry` or `POWERUP_REGISTRY` is set.
- JSON output for list, search, show, catalog, and MCP includes categories.
- The 76-entry library is validated as part of the release workflow.

## [0.6.0] - 2026-12-25

### Added

- Ed25519 package signing: `powerup key generate`, `powerup key show`,
  `powerup sign`, and `powerup verify --public-key/--require-signature` with
  detached `.sig` sidecars.
- Remote registries: `powerup search`, registry-aware
  `powerup install <name> --registry <url>`, relative download URLs, checksum
  pinning, and signed registry entries with `publicKey` and `signature`.
- `powerup install` accepts `http(s)://` and `file://` URLs and refuses remote
  installs without a checksum.
- Explicit runtime permissions (`network`, `files.read`, `files.write`,
  `commands`) and a Linux Landlock + seccomp sandbox activated by
  `sandbox: true` or `powerup run --sandbox`.
- `examples/sandboxed-hello` demonstrates a minimal capability policy.
- `doctor` reports the sandbox backend and `POWERUP_REGISTRY`.

### Changed

- Manifest validation warns when permissions are declared without a sandbox and
  rejects parent-directory permission paths, command lines in the executable
  allowlist, and commands outside the allowlist.
- `show` exposes sandbox and permission details in human and JSON output; MCP
  `show` returns the same fields.
- Security posture: sandboxing uses Landlock ABI v4 with a hard
  compatibility requirement, plus seccomp network denial when network is not
  granted. Unsupported platforms fail closed.

## [0.5.0] - 2026-12-25

### Added

- SHA-256 sidecars for every `powerup pack`, plus `powerup verify` with either the
  sidecar or an explicit `--sha256` digest.
- `powerup install` verifies a pack sidecar before extraction and records the
  verified digest.
- `powerup integrate` creates a project `./powerups` catalog and safely merges a
  `powerup` server entry into `.mcp.json`.
- `run.env` environment variables rendered from declared inputs, with reserved
  `POWERUP_*` names rejected during validation.
- `run.timeout_seconds` enforcement; timed-out commands are killed and reported as
  an error instead of hanging an agent.
- MCP `verify` action and runtime metadata (`env`, `timeoutSeconds`) in `show`.
- `examples/wowdgits` integrates the wowdgits widget and design-kit library as a
  skill powerup, with a runnable MCP helper and an export round-trip test.

### Changed

- Validation now covers environment names, environment templates and timeout bounds.
- README and SECURITY document checksum verification, runtime bounds and project
  integration.

## [0.4.0] - 2026-12-25

### Added

- `--json` output for `new`, `list`, `show`, `run`, `validate`, `pack`, `install`
  and `doctor`, giving agents stable structured data without ANSI parsing.
- JSON `run` captures stdout, stderr, exit code and signal while preserving the
  child process exit code.
- `validate` action on the MCP `powerup` management tool, returning structured
  validation issues alongside the usual `list`, `show` and `run` actions.

### Changed

- README documents the JSON integration surface, the full automation workflow and
  the MCP `validate` action.

## [0.3.0] - 2026-12-25

### Added

- Portable `.powerup.tar.gz` packs: `powerup pack` bundles the manifest, docs and
  supporting `scripts/`, `references/` and `assets/` trees.
- `powerup install` accepts packs as well as directories.
- Safe extraction with limits: bounded entry count and uncompressed size, plus
  rejection of symlinks, hard links, absolute paths, `..` and duplicate entries.
- `powerup new --skill` scaffolds an instruction-only skill with Agent Skills
  frontmatter and no `run` command.

### Changed

- Pack archives are written atomically and validation runs before publishing.
- README and CLI help document portable distribution and skill scaffolding.

## [0.2.0] - 2026-12-25

### Added

- Skill powerups: `kind: skill` uses the same YAML frontmatter as an Agent Skills
  `SKILL.md`, with optional `license`, `compatibility`, `metadata` and `allowed-tools`.
- `powerup import skill <path>` imports a `SKILL.md` file or directory, copies
  `scripts/`, `references/` and `assets/`, and generates a validated `powerup.yaml`.
- `powerup export skill <name>` exports a powerup as a portable `SKILL.md` directory,
  generating frontmatter for older powerups that do not have it.
- Per-powerup MCP tools with JSON Schema generated from declared inputs.
- MCP resources for every `POWERUP.md` and MCP prompts for every powerup.
- Executable and skill examples for coding, writing, design and video planning.

### Changed

- `run` is now optional in `powerup.yaml` for skill powerups; executable powerups
  still require a non-empty command.
- `powerup list` and `powerup show` display the powerup kind.
- `powerup new` writes frontmatter into the generated `POWERUP.md`.
- The MCP server advertises `resources` and `prompts` capabilities in `initialize`.

## [0.1.1] - 2026-12-25

### Added

- Prebuilt release binaries for Linux x86_64, macOS (universal), and Windows x86_64.
- One-line `install.sh` and `install.ps1` installers that download the matching
  binary and verify its SHA-256 checksum.
- A tag-driven release workflow that builds archives, publishes checksums, and
  attaches them to the GitHub Release.

### Changed

- End-user installation no longer requires a Rust toolchain or a build step.
- The README installation section now leads with the binary installers; source
  builds are documented separately for contributors.

## [0.1.0] - 2026-12-25

### Added

- `powerup-core`: `powerup.yaml` parsing, validation, safe command templating,
  local and installed stores, atomic installation and a Rust function registry.
- `powerup` CLI: `new`, `list`, `show`, `validate`, `run`, `install`, `doctor`
  and `mcp`.
- `#[powerup]` attribute macro with automatic name, doc-comment description and
  typed parameter metadata.
- `powerup-mcp`: a newline-delimited JSON-RPC 2.0 server exposing one `powerup` tool
  with `list`, `show` and `run` actions over stdio.
- Working `examples/hello-powerup`.
- Documentation for the format, CLI, MCP server, macro and security model.

[Unreleased]: https://github.com/yk445kauod-coder/powerup/compare/v0.5.0...HEAD
[0.5.0]: https://github.com/yk445kauod-coder/powerup/releases/tag/v0.5.0
[0.4.0]: https://github.com/yk445kauod-coder/powerup/releases/tag/v0.4.0
[0.3.0]: https://github.com/yk445kauod-coder/powerup/releases/tag/v0.3.0
[0.2.0]: https://github.com/yk445kauod-coder/powerup/releases/tag/v0.2.0
[0.1.1]: https://github.com/yk445kauod-coder/powerup/releases/tag/v0.1.1
[0.1.0]: https://github.com/yk445kauod-coder/powerup/releases/tag/v0.1.0
