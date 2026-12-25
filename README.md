<p align="center">
  <img src="assets/logo.jpg" width="420" alt="Powerup logo: a black four-point sparkle inside an orange circle on a white rounded square">
</p>

<h1 align="center">Powerup</h1>

<p align="center">
  <a href="https://github.com/yk445kauod-coder/powerup/actions/workflows/ci.yml"><img src="https://github.com/yk445kauod-coder/powerup/actions/workflows/ci.yml/badge.svg" alt="CI status"></a>
  <a href="https://github.com/yk445kauod-coder/powerup/releases/latest"><img src="https://img.shields.io/github/v/release/yk445kauod-coder/powerup?color=F46623&label=release" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-F46623.svg" alt="License: MIT"></a>
  <a href="https://github.com/yk445kauod-coder/powerup/releases/latest"><img src="https://img.shields.io/badge/platforms-Linux%20%7C%20macOS%20%7C%20Windows-F46623.svg" alt="Prebuilt binaries for Linux, macOS and Windows"></a>
  <a href="https://modelcontextprotocol.io"><img src="https://img.shields.io/badge/MCP-stdio-F46623.svg" alt="MCP over stdio"></a>
</p>

<p align="center"><strong>Reusable powerups for people and agents: runnable commands and instruction-only skills, in one open format.</strong></p>

Powerup is a Rust workspace and a command line tool for creating reusable **powerups**.
A powerup is two files: `POWERUP.md` explains it in plain language, and `powerup.yaml`
describes it in a way machines can validate and execute. One format, two audiences,
no build step and no server required.

Powerups come in three kinds:

- **Executable** powerups declare a command template and run through `powerup run`.
- **Flow** powerups run ordered command or powerup steps, pass each step's output to the
  next, and skip steps with a condition. A flow is the composition layer: small
  capabilities become a repeatable pipeline without a separate workflow server.
- **Skill** powerups carry instructions, references and scripts for an agent. They use
  the same YAML frontmatter as an Agent Skills `SKILL.md`, so existing skills can be
  imported and exported without rewrites.

```sh
powerup run examples/hello-powerup --input who=Rust
# Hello, Rust!

powerup run examples/greeting-flow --input who=Rust --input signature=Powerup
# Hello, Rust!
# -- Powerup
```

## Why Powerup?

- **Small** — a powerup is one command plus declared inputs. There is no plugin runtime.
- **Composable** — a flow chains commands and powerups, captures stdout as
  `{{steps.<id>.stdout}}`, skips steps with `when`, and returns one output. Composition
  stays declarative; there is no hidden scheduler.
- **Honest** — `powerup validate` checks the manifest, the documentation and every
  placeholder before anything runs.
- **For agents** — the MCP server exposes a management tool, one tool per powerup,
  every `POWERUP.md` as a resource, and every powerup as a prompt. An agent can
  discover, read and run a powerup without guessing its inputs.
- **Agent Skills compatible** — `POWERUP.md` accepts the same `name`, `description`,
  `license`, `compatibility`, `metadata` and `allowed-tools` frontmatter as `SKILL.md`.
  `powerup import skill` and `powerup export skill` move a powerup between the two layouts.
- **Portable and verifiable** — packs are single `.powerup.tar.gz` archives with a
  `sha256sum`-compatible `.sha256` sidecar, verified again on install.
- **Signed** — `powerup sign` writes a detached Ed25519 `.sig` sidecar; `powerup verify`
  can pin the expected public key, and registry installs verify the key published in
  the index.
- **Permissioned** — executable powerups can opt into a Linux Landlock + seccomp
  sandbox that grants only the network, files and commands they declare.
- **Discoverable** — `powerup search` and `powerup install <name> --registry <url>`
  read a plain JSON registry, so teams can share a catalog from a static file or CDN.
- **Bounded runtime** — a powerup can declare `run.env`, `run.timeout_seconds` and
  `run.cwd: powerup`, so agents get the variables they expect, scripts find their
  fixtures, and no command can hang forever.
- **Testable** — executable and flow powerups ship declarative `tests/*.yaml`;
  `powerup new` scaffolds a passing test and `powerup test` runs the suite offline.
- **Project ready** — `powerup integrate` adds a local `./powerups` catalog and a
  `powerup` entry to `.mcp.json` without touching unrelated servers.
- **Integrated example** — `examples/wowdgits` packages the live wowdgits widget
  library and design kits as a skill powerup with a runnable MCP helper.
- **For people** — the CLI is friendly, streams output live and returns the exit code
  you expect.
- **Rust native** — annotate a function with `#[powerup]` and it appears in the Rust
  registry with its name, docs and parameters derived automatically.

## Install

No Rust toolchain is needed. Powerup ships a prebuilt binary for Linux x86_64,
macOS (Intel and Apple silicon), and Windows x86_64.

Linux and macOS:

```sh
curl -fsSL https://raw.githubusercontent.com/yk445kauod-coder/powerup/main/scripts/install.sh | sh
```

Windows PowerShell:

```powershell
irm https://raw.githubusercontent.com/yk445kauod-coder/powerup/main/scripts/install.ps1 | iex
```

The installer downloads the matching archive, verifies its SHA-256 checksum and
installs `powerup` for the current user. It needs `curl` or `wget` on Linux/macOS;
Windows uses the built-in PowerShell downloader.

Pin a release or choose another directory:

```sh
POWERUP_VERSION=v0.8.0 POWERUP_INSTALL_DIR="$HOME/bin" sh scripts/install.sh
```

You can also download an archive from the
[releases page](https://github.com/yk445kauod-coder/powerup/releases) and put the
single `powerup` binary anywhere on your `PATH`. The Linux build is statically
linked; the macOS and Windows builds use only the operating system runtime.

### Build from source

Contributors need Rust **1.88+** (edition 2024):

```sh
cargo install --path crates/powerup-cli
```

Or build a local binary without installing:

```sh
cargo build --release
./target/release/powerup --help
```

## Quick start

```sh
# 1. create a powerup in ./hello-powerup
powerup new hello-powerup

# 2. validate it
cd hello-powerup
powerup validate .

# 3. run it
powerup run .

# 4. make it available from every project
powerup install .
powerup run hello-powerup

# 5. share it as a verified, signed portable archive
powerup pack .
powerup key generate
powerup sign ./hello-powerup-0.1.0.powerup.tar.gz
powerup verify ./hello-powerup-0.1.0.powerup.tar.gz --require-signature

# 6. wire a project up for agents
cd ..
powerup integrate .

# 7. search and install from a team registry
powerup search greeting --registry https://example.com/powerups.json
powerup install hello-powerup --registry https://example.com/powerups.json
```

Try the checked-in examples from the repository root:

```sh
powerup validate examples/hello-powerup
powerup run examples/hello-powerup
powerup run examples/hello-powerup --input who=agent
powerup run examples/greeting-flow --input who=Rust --input signature=Powerup
powerup test examples/greeting-flow
powerup show examples/code-review
powerup show examples/wowdgits
powerup run examples/sandboxed-hello  # Linux sandbox backend
powerup --json list
```

Scaffold an instruction-only skill, then export it for an Agent Skills tool:

```sh
powerup new review-helper --skill
powerup export skill review-helper --output ./review-helper-skill
```

Scaffold a flow with two passing steps:

```sh
powerup new release-flow --flow
powerup test release-flow
powerup show release-flow
```

Import an existing Agent Skills directory, or export a powerup as one:

```sh
powerup import skill ./path/to/skill --output ./code-review
powerup export skill code-review --output ./code-review-skill
```

## Powerup Library

The repository ships a large, validated catalog under `powerups/`: **77 reusable
powerups across 19 categories**, including engineering, security, AI, data, design,
writing, product, operations, mobile, a self-contained PDF table extractor and four
executable automation powerups.
Browse [`powerups/README.md`](powerups/README.md) and the generated
[`powerups/CATALOG.md`](powerups/CATALOG.md).

```sh
# Scan and validate the whole catalog
powerup catalog powerups

# Discover without a remote registry
powerup search security
powerup search review --category engineering
powerup list --category ai --kind skill

# Use any entry by name; nested categories are discovered recursively
powerup show code-review
powerup export skill code-review --output ./skills/code-review
powerup install powerups/engineering/code-review

# Executable automation entries
powerup run git-changelog --input count=10
powerup run repo-todos --input limit=25
```

Every catalog entry is a normal Powerup directory, so it can be validated, packed,
signed, installed, exported as a skill, or exposed through MCP. Collections in
`powerups/collections/` group entries for common workflows.

## How a powerup works

```text
hello-powerup/
├── POWERUP.md     # human + agent documentation, H1 = powerup name
└── powerup.yaml   # machine-readable manifest
```

An executable powerup also has a `run.command`. A skill powerup sets `kind: skill`
and may keep `scripts/`, `references/`, `assets/`, `tests/` and `fixtures/` next to the two required files.

`powerup list` reads `./powerups` in the current project and `~/.powerup/powerups` for
installed powerups. `powerup new` creates `./<name>`; a freshly created powerup can be run
by name too.

Powerup resolution order for `show` and `run`:

1. a path, when the argument looks like a path (`./demo`, `/tmp/demo`, `..\demo`)
2. `./powerups/<name>` (the project copy wins)
3. `~/.powerup/powerups/<name>` (the installed copy)
4. `./<name>` (the folder `powerup new` just created)

## Powerup format

### `powerup.yaml`

```yaml
name: hello-powerup
version: 0.1.0
description: Says hello to someone
author: ""
tags:
  - example
  - greeting
inputs:
  - name: who
    type: string
    required: false
    default: world
    description: The person, agent or thing to greet
run:
  command: "echo Hello, {{who}}!"
  env:
    GREETING: "Hello, {{who}}"
  timeout_seconds: 30
  cwd: inherit
```

| Field | Required | Rules |
| --- | --- | --- |
| `name` | yes | lowercase letters, digits and single hyphens; max 64 chars |
| `version` | yes | semantic version, for example `0.1.0` |
| `description` | yes | one clear sentence |
| `author` | no | free text; may be empty |
| `tags` | no | unique, no whitespace, max 32 chars each |
| `category` | no | catalog category; lowercase name, used by list/catalog/search |
| `inputs` | no | list of input declarations |
| `kind` | no | `executable` (default), `flow` or `skill` |
| `run.command` | for executable | command template, non-empty; forbidden for `kind: flow` and `kind: skill` |
| `flow.steps` | for flow | ordered steps; each declares one `command` or `powerup` |
| `flow.output` | no | output template rendered from inputs and `steps.<id>.*`; defaults to the last step's stdout |
| `run.env` | no | extra environment variables rendered from inputs; keys must be valid and cannot start with `POWERUP_` |
| `run.timeout_seconds` | no | integer from 1 to 86400; the process is killed when it expires |
| `run.cwd` | no | `inherit` (default) or `powerup`; use `powerup` for commands that ship relative scripts and fixtures |
| `sandbox` | no | `true` enforces `permissions` with Landlock + seccomp on Linux |
| `permissions.network` | no | allow sockets; default `false` |
| `permissions.files.read` | no | paths readable by the command; relative paths resolve from the powerup directory |
| `permissions.files.write` | no | paths writable by the command; relative paths resolve from the powerup directory |
| `permissions.commands` | no | executable allowlist; empty means only `run.command`, `*` allows any executable |

Unknown fields are rejected so a typo is an error instead of a silent surprise.

### Inputs

| Field | Required | Rules |
| --- | --- | --- |
| `name` | yes | letter or `_`, then letters, digits, `_` or `-` |
| `type` | no | `string` (default), `integer`, `number` or `boolean` |
| `required` | no | defaults to `false`; required inputs cannot have a default |
| `default` | no | must match `type` and be a member of `choices` when choices exist |
| `choices` | no | allowed values; useful for constrained inputs |
| `description` | no | shown by `powerup show` and the MCP `show` action |

Optional inputs without a default are passed as an empty string.

### Permissions and sandbox

Set `sandbox: true` to opt into capability-gated execution. On Linux, Powerup applies
Landlock filesystem and executable rules, then a seccomp filter. The defaults are
deliberately small: no network, no writes, read access to the powerup directory and the
system runtime, and execution of only `run.command`.

```yaml
sandbox: true
permissions:
  network: false
  commands:
    - sh
    - jq
  files:
    read:
      - ./data
    write:
      - ./out
run:
  command: "sh -c 'jq . ./data/input.json > ./out/report.json'"
```

Rules and failure modes:

- `permissions` is ignored with a validation warning unless `sandbox: true`.
- Relative paths are resolved from the powerup directory; `..` is rejected. Use an
  absolute path when a powerup intentionally needs access outside its directory.
- A write path that does not exist yet grants write access to its nearest existing
  parent, so the command can create it. Create the directory before the run when you
  want the narrower rule.
- `permissions.commands` values are executable names, not command lines. `*` allows
  any executable readable in the sandbox.
- `run.command` must be in the command allowlist when the list is not empty.
- On platforms without a sandbox backend, `powerup run` exits with an error rather than
  silently running unrestricted. `powerup validate` still works everywhere.
- `powerup run --sandbox` requests enforcement even when the manifest does not.

Try `examples/sandboxed-hello` on Linux for a minimal policy.

### Command templates

Use `{{name}}` or `{{ name }}` inside `run.command`. Placeholders must refer to a
declared input; `powerup validate` reports unknown or unterminated placeholders.

Commands are executed **directly**, without a shell:

- arguments are split with shell-like quoting (`'`, `"`, `\`),
- values are substituted after tokenization, so `--input who="big world"` stays
  one argument even though it contains a space,
- pipes, redirects and globs need an explicit shell, for example
  `sh -c "echo {{who}} | tr a-z A-Z"` (Unix) or `cmd /C echo {{who}}` (Windows).

On Windows, if an executable is not found, Powerup retries through `cmd /C` so
built-ins such as `echo` still work.

The powerup process receives:

| Variable | Value |
| --- | --- |
| `POWERUP_NAME` | manifest name |
| `POWERUP_VERSION` | manifest version |
| `POWERUP_DIR` | powerup directory |
| `POWERUP_MANIFEST` | path to `powerup.yaml` |
| `POWERUP_INPUT_<NAME>` | each resolved input, uppercased with `-` → `_` |
| `run.env` keys | each value rendered from the declared inputs |

`powerup run` streams stdout and stderr directly and exits with the command's exit code.
A command killed by a signal is reported and exits with code 1. A powerup that declares
`run.timeout_seconds` is killed after that many seconds and `powerup run` reports the
timeout as an error.

### Flows

A flow is an ordered list of steps. A step runs a child powerup or a command, and
later steps can read earlier output through `{{steps.<id>.stdout}}`,
`{{steps.<id>.stderr}}`, `{{steps.<id>.output}}`, `{{steps.<id>.exit_code}}` and
`{{steps.<id>.success}}`.

```yaml
name: greeting-flow
version: 0.1.0
description: Compose a greeting and add an optional signature
kind: flow
inputs:
  - name: who
    default: world
  - name: signature
    default: ""
flow:
  steps:
    - id: greet
      powerup: hello
      inputs:
        who: "{{who}}"
    - id: sign
      when: "{{signature}}"
      command: "echo -- {{signature}}"
  output: "{{steps.greet.stdout}}{{steps.sign.stdout}}"
```

| Step field | Required | Rules |
| --- | --- | --- |
| `id` | yes | unique within the flow; letter or `_`, then letters, digits, `_` or `-` |
| `description` | no | shown by `powerup show` and in run results |
| `powerup` | one of | child powerup name or path, resolved next to the flow first and then through the catalog |
| `command` | one of | command template; same quoting, env and timeout rules as `run.command` |
| `inputs` | for `powerup` | child input map rendered from flow state |
| `env` | for `command` | environment map rendered from flow state; `POWERUP_*` is reserved |
| `timeout_seconds` | no | 1 to 86400; applies to a command step |
| `cwd` | no | `inherit` or `powerup`; applies to a command step |
| `when` | no | skip the step when the condition is false |
| `continue_on_error` | no | run later steps after a failure; the flow still reports failure |

`when` supports a truthy rendered value and these operators:

```yaml
when: "{{format}} == csv"
when: "{{format}} != json"
when: "{{steps.extract.stdout}} contains Name"
when: "{{path}} starts_with reports/"
when: "{{path}} ends_with .md"
```

An empty string, `0`, `false`, `no` and `off` are false. A condition is evaluated
before the step, using declared inputs and earlier steps only.

Flow execution is sequential and visible:

- each step captures stdout and stderr;
- a non-zero step stops the flow unless `continue_on_error: true`;
- the flow's exit code is the last non-zero step code, or `1` for a setup error;
- `flow.output` is rendered after the last step; when omitted, the last step's
  stdout is returned;
- nested flows are allowed up to 32 levels, which stops accidental cycles.

`powerup test` runs flows with the same assertions as commands.

### `POWERUP.md`

`POWERUP.md` is required. It may start with Agent Skills compatible frontmatter:

```markdown
---
name: code-review
description: Review a diff and report concrete, actionable defects.
license: MIT
allowed-tools: Read Bash(git:*)
metadata:
  version: "0.1.0"
  tags: coding, review
---
# code-review

Read the diff, then report blocking and non-blocking findings.
```

Frontmatter is optional for older powerups. When present, `name` must match
`powerup.yaml`, and `description` must be non-empty. After the frontmatter, start the
body with an H1 equal to the powerup name, then explain what the powerup does, its
inputs, its workflow and an output contract.

`powerup show` prints the file verbatim; MCP resources and prompts return it to agents.
A mismatched or missing H1 is a **warning** so existing powerups keep working; missing
files, invalid YAML and invalid frontmatter are **errors**.

Skill powerups also keep supporting material in predictable folders:

```text
code-review/
├── POWERUP.md
├── powerup.yaml
├── scripts/          # runnable helpers the agent may call
├── references/       # checklists and reference material
└── assets/           # templates and other files
```

### Validation

`powerup validate [path]` (default `.`) checks:

- `powerup.yaml` exists, is valid YAML and has no unknown fields,
- name, version, description, category and tags follow the rules,
- input names are unique and defaults/choices match their types,
- required inputs do not declare defaults,
- `run.command` is present for executable powerups, non-empty, tokenizes correctly and
  uses only declared inputs; flow and skill powerups must not define it,
- `flow.steps` is present for flow powerups, has unique ids, and every step declares
  exactly one of `command` or `powerup`; templates may reference inputs and previous
  step outputs only,
- `flow.output` is a valid template over declared inputs and step outputs,
- flow step commands obey `permissions.commands` when an allowlist is declared,
- `run.env` keys are valid, do not use the reserved `POWERUP_` prefix, and their
  templates use only declared inputs,
- `run.timeout_seconds`, when present, is between 1 and 86400,
- `run.cwd`, when present, is `inherit` or `powerup`,
- `sandbox` permissions are coherent: no `..` in relative paths, command entries are
  executables rather than command lines, and `run.command` is in the command allowlist,
- `POWERUP.md` exists and has a matching H1 heading,
- optional frontmatter is valid, matches the manifest name and has a non-empty
  description no longer than 1024 characters.

Errors exit with code 1. Warnings are printed but exit with code 0.

### Declarative tests

An executable or flow powerup can ship `tests/*.yaml`. Each file runs the powerup
with declared inputs and checks its result. This is how an agent verifies a
capability before installing or trusting it.

```yaml
name: extracts the header and first row
inputs:
  pdf: fixtures/simple-table.pdf
  format: csv
expect:
  exit_code: 0
  stdout_contains:
    - "Name,Role,Team"
    - "Ada,Engineer,Core"
```

- `name` is optional; the file stem is used otherwise.
- `inputs` is a string map passed through normal input validation.
- `expect.exit_code` defaults to `0`.
- `stdout_contains` and `stderr_contains` are substring assertions.

Run every test with:

```sh
powerup test ./my-powerup
powerup --json test ./my-powerup
```

The command exits `1` if any test fails and prints the failing assertion plus a
short output excerpt. A missing `tests/` directory is an error, not a silent pass.

## CLI reference

Global options: `-v`/`--verbose` (repeat for debug and trace), `--no-color`, and
`--json` (see below). The `NO_COLOR` environment variable also disables ANSI colors.

| Command | What it does |
| --- | --- |
| `powerup new <name> [--skill\|--flow] [--category <category>]` | create `./<name>/POWERUP.md`, `powerup.yaml`, and a passing `tests/hello.yaml` for executable and flow powerups |
| `powerup list [--category <c>] [--tag <t>] [--kind <k>]` | list local and installed powerups with health warnings |
| `powerup show <name>` | show metadata, inputs, command or flow steps, and `POWERUP.md` |
| `powerup catalog [path] [--output <file>] [--markdown]` | validate and index a catalog tree, detecting duplicate names |
| `powerup validate [path]` | validate a powerup directory or `powerup.yaml` |
| `powerup test [path\|name]` | run declarative `tests/*.yaml` scenarios with input/output assertions |
| `powerup run <name> [--input key=value] [--sandbox]` | run a command or flow, optionally enforcing its permissions, and propagate its exit code |
| `powerup pack <name> [--output <file>] [--force]` | create a portable `.powerup.tar.gz` archive and `.sha256` sidecar |
| `powerup verify <pack> [--sha256 <hex>] [--public-key <hex>] [--require-signature]` | verify a checksum and optionally an Ed25519 signature |
| `powerup search [query] [--category <c>] [--tag <t>] [--kind <k>] [--registry <url>]` | search the local catalog, or a remote registry |
| `powerup install <path\|pack\|url\|name> [--registry <url>] [--version <v>] [--sha256 <hex>] [--force]` | install a local powerup, remote pack, or signed registry entry |
| `powerup key generate [--output <file>] [--force]` | generate an Ed25519 signing key |
| `powerup key show [--key <file>]` | print the public key for a private key |
| `powerup sign <pack> [--key <file>] [--output <file>] [--force]` | write a detached `.sig` sidecar |
| `powerup integrate [path] [--force]` | add a `./powerups` catalog and `.mcp.json` entry to a project |
| `powerup import skill <path> [--output <dir>] [--force]` | import `SKILL.md` as a skill powerup |
| `powerup export skill <name> [--output <dir>] [--force]` | export a powerup as a `SKILL.md` directory |
| `powerup doctor` | check environment, folders and settings |
| `powerup mcp` | run the MCP server over stdio |

### `powerup new`

Creates a complete, valid executable powerup with a greeting command, a README-style
`POWERUP.md`, a passing `tests/hello.yaml`, and no placeholders or TODOs. Pass `--skill`
to create an instruction-only skill with Agent Skills frontmatter and no `run` command.
Pass `--flow` to create a two-step flow with a passing test and no `run` command.
Pass `--category engineering` to write the catalog category. `--skill` and `--flow`
are mutually exclusive. Refuses to overwrite an existing folder.

### `powerup list`

Prints `NAME`, `VERSION`, `CATEGORY`, `SOURCE` (`local` or `installed`), `KIND`
(`executable`, `flow` or `skill`) and `DESCRIPTION`. Scans `./powerups` recursively, so
category folders are discovered. Filter with `--category`, `--tag` and `--kind`.
Invalid powerups are reported as warnings on stderr and do not hide valid ones.

```sh
powerup list
powerup list --category security
powerup list --kind executable --tag automation
powerup --json list --tag testing
```

### `powerup catalog`

Scans a catalog tree, validates every entry, and detects duplicate names. The default
root is `./powerups`.

```sh
powerup catalog powerups
powerup --json catalog powerups
powerup catalog powerups --markdown
powerup catalog powerups --output powerups/CATALOG.md
powerup catalog powerups --output powerups/catalog.json
```

`--output` chooses Markdown for `.md` and JSON for any other extension. Problems are
reported and make the command exit non-zero, which is what CI uses to protect the
library.

### `powerup show`

Accepts a name or a path. Shows the source, author, tags, inputs (with defaults and
choices), the command or flow steps, and the full documentation.

### `powerup validate`

```sh
powerup validate
powerup validate examples/hello-powerup
powerup validate examples/hello-powerup/powerup.yaml
```

### `powerup test`

Runs the declarative tests in `tests/` against an executable or flow powerup. This is
the verification step an agent should run after creating or updating a capability.

```sh
powerup test ./my-powerup
powerup test pdf-table
powerup --json test ./my-powerup
```

### `powerup run`

```sh
powerup run hello-powerup
powerup run hello-powerup --input who=Rust
powerup run hello-powerup -i who=Rust -i loud=true
```

`--input` is repeatable. Values may contain `=`; a duplicate key is an error.
Unknown or missing inputs produce a clear error before the command starts.
For a flow, `powerup run` prints one line per step and the final `flow.output`; JSON
output includes `kind: "flow"`, `output` and the full `steps` array.

### `powerup pack`

Creates a gzip-compressed tar archive containing `powerup.yaml`, `POWERUP.md` and every
supporting file, including `scripts/`, `references/`, `assets/`, `tests/`, `fixtures/`
and child powerup directories used by a flow. The default output is
`./<name>-<version>.powerup.tar.gz`.

```sh
powerup pack code-review
powerup pack code-review --output ./dist/code-review.powerup.tar.gz
```

Packing validates the powerup and refuses symlinks. The archive is written to a
temporary file and renamed, so a failed pack never leaves a partial archive. A
`<archive>.sha256` sidecar is written next to it in `sha256sum` format.

### `powerup verify`

```sh
powerup verify ./dist/code-review.powerup.tar.gz
powerup verify ./dist/code-review.powerup.tar.gz --sha256 <expected-hex>
```

Without `--sha256`, the command reads the `.sha256` sidecar. It prints the verified
digest and exits with 1 on a missing sidecar, malformed checksum or mismatch.

When a `<pack>.sig` sidecar exists, `verify` also checks its Ed25519 signature. Pass
`--public-key <hex>` to pin the signer, or `--require-signature` to fail when no
signature is present:

```sh
powerup verify ./dist/code-review.powerup.tar.gz --public-key "$(powerup --json key show | jq -r .publicKey)"
powerup verify ./dist/code-review.powerup.tar.gz --require-signature
```

### `powerup search`

Without a registry, searches the local catalog recursively and matches names,
descriptions, tags and categories. With `--registry` (or `POWERUP_REGISTRY`), searches
a remote JSON index. `--category`, `--tag` and `--kind` filter local results; `--limit`
caps output.

```sh
powerup search security
powerup search review --category engineering --kind skill
powerup --json search testing
powerup search pricing --registry https://example.com/powerups.json
powerup --json search design --registry ./registry.json
```

### `powerup key`

Keys are 32-byte Ed25519 private keys stored as lowercase hex. The default key lives at
`~/.powerup/keys/default.key` and is created with mode `0600` on Unix.

```sh
powerup key generate
powerup key generate --output ./release.key --force
powerup --json key show
```

Only the public key is printed by `key show` and `--json`; never publish the key file.

### `powerup sign`

Signs the exact archive bytes and writes `<pack>.sig` as JSON:

```sh
powerup sign ./dist/code-review.powerup.tar.gz
powerup sign ./dist/code-review.powerup.tar.gz --key ./release.key --output ./dist/review.sig
```

The sidecar includes the algorithm, public key and signature in hex. It does not include
a timestamp or trust decision; verify with `--public-key` when the signer matters.

### Registry format

A registry is a static JSON document:

```json
{
  "schemaVersion": 1,
  "name": "Team powerups",
  "updated": "2026-12-25",
  "powerups": [
    {
      "name": "pricing-page",
      "version": "1.2.0",
      "description": "Build a responsive pricing page",
      "tags": ["ui", "design"],
      "download": "pricing-page-1.2.0.powerup.tar.gz",
      "sha256": "64 lowercase hex characters",
      "signature": "pricing-page-1.2.0.powerup.tar.gz.sig",
      "publicKey": "ed25519:64 lowercase hex characters"
    }
  ]
}
```

`download`, `signature` and `publicKey` may be omitted as noted; `download` may be
relative to the index URL. Unknown fields are rejected, so typos fail loudly.

### `powerup integrate`

Sets a project up for agent use:

```sh
powerup integrate .
powerup integrate ../my-project --force
```

It creates `./powerups`, then adds `powerup` to the `mcpServers` object in `.mcp.json`:

```json
{
  "mcpServers": {
    "powerup": {
      "command": "powerup",
      "args": ["mcp"]
    }
  }
}
```

Existing unrelated servers are preserved. Replacing an existing `powerup` entry requires
`--force`. A malformed `.mcp.json` is reported instead of being overwritten.

### Machine-readable JSON

`--json` turns the outputs agents need into stable JSON on stdout. It works with `new`,
`list`, `show`, `run`, `validate`, `test`, `pack`, `install`, `verify`, `search`, `key`,
`sign`, `integrate` and `doctor`; the process exit code keeps its usual meaning.

```sh
powerup --json new review-helper --skill
powerup --json validate examples/hello-powerup
powerup --json run examples/hello-powerup --input who=agent
powerup --json pack examples/hello-powerup --output ./dist/hello.powerup.tar.gz
powerup --json install ./dist/hello.powerup.tar.gz
powerup --json verify ./dist/hello.powerup.tar.gz
powerup --json search hello --registry ./registry.json
powerup --json key show
powerup --json integrate .
powerup --json doctor
```

A JSON `run` captures the child process instead of streaming it (flows return
`kind: "flow"`, `output` and `steps` instead of a single command):

```json
{
  "name": "hello-powerup",
  "version": "0.1.0",
  "command": ["echo", "Hello, agent!"],
  "success": true,
  "exitCode": 0,
  "signal": null,
  "stdout": "Hello, agent!\n",
  "stderr": ""
}
```

This is the supported integration surface for shell scripts, CI jobs and AI agents that
need to inspect results without parsing human tables or ANSI colors.

### `powerup install`

Validates the source, copies it to `~/.powerup/powerups/<name>`, and refuses to replace
an existing install unless `--force` is passed. The copy is staged and renamed, so a
failed install does not leave a half-written powerup behind.

`install` also accepts a `.powerup.tar.gz`, `.tar.gz`, `.tgz` or `.powerup` archive,
an `http(s)://` or `file://` URL, or a registry name:

```sh
powerup install ./dist/code-review.powerup.tar.gz
powerup install https://example.com/code-review.powerup.tar.gz
powerup install code-review --registry https://example.com/powerups.json
powerup install code-review --registry https://example.com/powerups.json --version 1.2.0
```

When the archive has a `.sha256` sidecar, `install` verifies it before extraction.
Remote URLs require a checksum: pass `--sha256` or publish a `<url>.sha256` sidecar.
A registry entry carries its own checksum; if it also publishes `publicKey` and
`signature`, `install` verifies the Ed25519 signature before extraction. Extraction
rejects absolute paths, `..`, symlinks, hard links, duplicate entries and archives with
more than 4096 entries or 128 MiB of uncompressed content. The extracted powerup is
validated before it is moved into place. A missing local sidecar produces a warning; a
mismatched checksum aborts the install.

Remote downloads never run without a checksum. A registry index is a trust anchor:
publish it over HTTPS, pin `--sha256`, and use `publicKey` plus `signature` when you
need authenticity as well as integrity.

### `powerup import skill`

Accepts a `SKILL.md` file or a directory containing one. The original Markdown, including
frontmatter, becomes `POWERUP.md`; `scripts/`, `references/` and `assets/` are copied.
Powerup generates `powerup.yaml` with `kind: skill`, reads `metadata.version`,
`metadata.author` and `metadata.tags`, then validates the result.

```sh
powerup import skill ./incoming/code-review
powerup import skill ./SKILL.md --output ./code-review --force
```

### `powerup export skill`

Copies `POWERUP.md` to `SKILL.md`, preserves existing frontmatter, and generates
frontmatter from `powerup.yaml` when an older powerup has none. Supporting `scripts/`,
`references/` and `assets/` directories travel with it.

```sh
powerup export skill code-review
powerup export skill hello-powerup --output ./hello-skill
```

### `powerup doctor`

Checks the OS, architecture, home directory, current directory, `PATH`, shell,
storage base, install folder, local folder, catalog health, duplicate/shadowed names,
`POWERUP_HOME`, `NO_COLOR`, `RUST_LOG`, the sandbox backend, `POWERUP_REGISTRY` and
the MCP transport. Failures exit with 1; warnings do not.

## MCP server

`powerup mcp` speaks **JSON-RPC 2.0 over stdio**, one JSON message per line.

It exposes four concrete surfaces:

| Surface | What it provides |
| --- | --- |
| `tools/list` | `powerup` management tool plus one tool per powerup |
| `tools/call` | management actions `list`, `show`, `run`, `test`, `validate`, `verify`, or a direct per-powerup call |
| `resources/list`, `resources/read` | every `POWERUP.md` as `powerup://<name>/POWERUP.md` |
| `prompts/list`, `prompts/get` | every powerup as a prompt, with an optional `task` argument |

Per-powerup tool schemas are generated from `powerup.yaml`: input names, types, defaults,
choices and `required` all become JSON Schema. An executable powerup's tool runs its
command, a flow's tool runs its steps, and a skill powerup's tool returns its
instructions; the same instructions are available as a prompt and a resource.

The management tool still accepts the original shape:

| Action | Arguments | Result |
| --- | --- | --- |
| `list` | none | `powerups` array and `problems` array |
| `show` | `name` | manifest fields, inputs, command or flow, docs, paths, scope, sandbox backend and permissions |
| `run` | `name`, optional `inputs` | command result, or flow steps and output; sandboxed manifests are enforced |
| `test` | `name` | passed/failed counts and per-test output |
| `validate` | `name` (a directory or `powerup.yaml`) | valid flag, error/warning counts and structured issues |
| `verify` | `name` (an archive), optional `checksum` | verified flag, digest and sidecar path |

Example MCP client configuration:

```json
{
  "mcpServers": {
    "powerup": {
      "command": "powerup",
      "args": ["mcp"]
    }
  }
}
```

Example management request:

```json
{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"powerup","arguments":{"action":"run","name":"hello-powerup","inputs":{"who":"Rust"}}}}
```

Example direct request for the same powerup:

```json
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"hello-powerup","arguments":{"who":"Rust"}}}
```

The result is a normal MCP tool result whose text is pretty-printed JSON. Execution
failures (missing powerup, invalid input, non-zero exit) set `isError: true` and keep
the structured details in the text payload.

stdout carries protocol messages only; logs go to stderr. Use `-v` or `RUST_LOG` for
diagnostics.

## Rust macro

Add the core and macro crates to your project:

```toml
[dependencies]
powerup-core = { path = "../powerup/crates/powerup-core" }
powerup-macros = { path = "../powerup/crates/powerup-macros" }
serde_json = "1"
```

```rust
use powerup_macros::powerup;

/// Adds two numbers.
#[powerup]
fn add(a: i64, b: i64) -> i64 {
    a + b
}

/// Greets someone.
#[powerup]
async fn greet(name: String) -> Result<String, String> {
    if name.is_empty() {
        return Err("name is empty".to_owned());
    }
    Ok(format!("Hello {name}"))
}
```

The function name becomes the powerup name in kebab-case (`search_docs` →
`search-docs`), and the doc comment becomes the description. The function is kept,
so you can still call it normally.

```rust
use serde_json::json;
use powerup_core::registry;

let args = json!({ "a": 2, "b": 3 });
let args = args.as_object().cloned().unwrap_or_default();
let value = registry::call("add", args).await?;
assert_eq!(value, json!(5));
```

- Parameters must be owned types implementing `DeserializeOwned`.
- Return values must implement `Serialize`; `Result<T, E>` is supported when
  `E: Display`.
- Sync and async functions are supported.
- Override metadata with `#[powerup(name = "my-powerup", description = "...")]`.
- The macro rejects generic functions, `self` receivers, patterns, references and
  `impl Trait` parameters with a clear compile error.

See `crates/powerup-macros/tests/registry.rs` for a working example of every supported
return and argument shape.

## Project layout

```text
powerup/
├── Cargo.toml
├── crates/
│   ├── powerup-core/      # parse, validate, pack, store, execute, flows, registry
│   ├── powerup-cli/       # the `powerup` binary
│   ├── powerup-macros/    # the #[powerup] attribute macro
│   └── powerup-mcp/       # stdio MCP server with tools, resources and prompts
├── powerups/               # validated 77-entry library, 19 categories
│   ├── CATALOG.md
│   ├── catalog.json
│   ├── collections/
│   └── <category>/<name>/
├── examples/
│   ├── hello-powerup/      # executable
│   ├── greeting-flow/      # flow with a child powerup
│   ├── code-review/        # skill with scripts and references
│   ├── writing-review/     # skill
│   ├── design-review/      # skill
│   └── video-shotlist/     # skill
├── assets/
│   ├── logo.svg
│   └── logo.jpg
├── scripts/
│   ├── install.sh       # Linux/macOS binary installer
│   └── install.ps1      # Windows binary installer
└── README.md
```

## Development

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

The workspace has no `unsafe` code and denies `unwrap`, `expect`, `panic`, `todo`,
`unimplemented` and `dbg!` in library and binary targets. Tests opt out of the
`unwrap`/`expect` lints where a panic is the correct test failure.

## Identity

The Powerup mark is a black four-point sparkle centered inside an irregular orange
circle on a white rounded square, presented on a soft lavender field. The accent is
**`#F46623`**, used for the logo, terminal headings and the `✦` that starts friendly
output. The voice is playful but technical: say what the powerup does, then show the
command.

## Contributing

Issues and pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md)
before changing the format, the CLI contract or the MCP schema. Security reports
belong in [SECURITY.md](SECURITY.md), not in a public issue.

## License

MIT — see [LICENSE](LICENSE).
