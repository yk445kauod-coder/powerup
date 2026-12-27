<p align="center">
  <img src="assets/logo.jpg" width="360" alt="Powerup: a black four-point sparkle inside an orange circle on a white rounded square over a soft lavender field">
</p>

<h1 align="center">Powerup</h1>

<p align="center">
  <strong>Reusable capabilities for people and agents.</strong><br>
  <sub>One two-file format. Three kinds. Zero daemon.</sub>
</p>

<p align="center">
  <a href="https://github.com/yk445kauod-coder/powerup/actions/workflows/ci.yml"><img src="https://github.com/yk445kauod-coder/powerup/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI status"></a>
  <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-0.14.0-F46623?style=flat-square" alt="Version 0.14.0"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-F46623?style=flat-square" alt="License: MIT"></a>
  <a href="#install"><img src="https://img.shields.io/badge/platforms-Linux%20%7C%20macOS%20%7C%20Windows-F46623?style=flat-square" alt="Prebuilt binaries for Linux, macOS and Windows"></a>
  <a href="#mcp-server"><img src="https://img.shields.io/badge/MCP-stdio-F46623?style=flat-square" alt="MCP over stdio"></a>
  <a href="https://github.com/yk445kauod-coder/powerup/stargazers"><img src="https://img.shields.io/github/stars/yk445kauod-coder/powerup?style=flat-square&color=F46623" alt="GitHub stars"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#demo">Demo</a> ·
  <a href="#the-three-kinds">Kinds</a> ·
  <a href="#format">Format</a> ·
  <a href="#cli-reference">CLI</a> ·
  <a href="#mcp-server">MCP</a> ·
  <a href="#library">Library</a> ·
  <a href="#faq">FAQ</a>
</p>

> **Powerup is a single Rust binary and a two-file format for reusable capabilities.**
> Write `POWERUP.md` for humans and agents. Write `powerup.yaml` for machines.
> Validate it, plan it, run it, compose it, sign it, and serve it over MCP.

> [!TIP]
> **New in 0.14.0:** Rust powerups can now run as sandboxed WebAssembly guests. `powerup build` compiles the guest, `powerup run` executes it with no host imports, and `pdf-table` ships as Rust instead of Python. [See the PDF powerup →](powerups/data/pdf-table)

## Contents

| Start here | Go deeper |
| --- | --- |
| [Install](#install) · [Quick start](#quick-start) · [Demo](#demo) · [The three kinds](#the-three-kinds) · [How it works](#how-it-works) · [Examples](#examples) | [Format](#format) · [CLI reference](#cli-reference) · [MCP server](#mcp-server) · [Library](#library) · [Security](#security-and-trust) · [Troubleshooting](#troubleshooting) · [FAQ](#faq) · [Development](#development) |

---

## Why Powerup?

Most teams already have the capability. What they lack is a **contract**: what it does,
what it needs, how to verify it, and how an agent can call it without guessing.

Powerup adds that contract without adding a platform. A powerup is a folder with a
human-readable document and a machine-readable manifest. The same folder works as a
CLI command, an agent tool, a reviewable source file, and a signed distributable.

| Without a contract | With Powerup |
| --- | --- |
| A shell snippet in a wiki, with undocumented arguments | Typed inputs, defaults, choices and validation |
| An agent prompt that hopes the right tool exists | MCP tools, resources and prompts generated from the manifest |
| A zip of scripts with no checksum | A portable pack with SHA-256 and optional Ed25519 signature |
| A pipeline that lives in someone's head | A declarative flow with captured state and conditions |
| A skill copied between agent products | `POWERUP.md` ↔ `SKILL.md` import and export |

### Who it is for

| You are | Powerup gives you |
| --- | --- |
| A developer | A repeatable home for the commands you keep rewriting |
| A team lead | A reviewable catalog with validation and tests in CI |
| An agent builder | A discoverable tool surface over MCP, with schemas and docs |
| A platform engineer | Signed packs, checksum verification and an opt-in sandbox |

### How it compares

| | Plain script | Agent Skill | MCP server | **Powerup** |
| --- | --- | --- | --- | --- |
| Typed inputs | manual | — | JSON Schema | ✅ |
| Validation before use | — | — | — | ✅ |
| Composition | shell | — | — | ✅ flows |
| Agent discovery | — | manual | protocol | ✅ tools, resources, prompts |
| Portable and signed | — | folder | deploy | ✅ pack + SHA-256 + Ed25519 |
| Runtime | shell | none | server | one binary, no daemon |

### At a glance

| | |
| --- | --- |
| **Format** | `POWERUP.md` + `powerup.yaml` |
| **Kinds** | executable · flow · skill |
| **Binary** | one Rust executable; no daemon, no plugin runtime |
| **Agents** | MCP over stdio: tools, resources and prompts |
| **Distribution** | `.powerup.tar.gz` + `.sha256` + optional `.sig` |
| **Sandbox** | opt-in Linux Landlock + seccomp |
| **Catalog** | 77 reusable powerups across 19 categories |
| **Workspace** | 0.14.0 · 300 tests passing · Rust 2024 · MIT |

### See it work

```console
$ powerup run examples/greeting-flow --input who=Rust --input signature=Powerup
✓ greet  Run the child greeting powerup.
✓ sign   Add a signature only when one was supplied.

Hello, Rust!
-- Powerup
```

No server. No build step. The flow read the child powerup's captured stdout, skipped
the signature step when it was empty, and rendered one final output.

<p align="center">
  <a href="assets/demo/screenshot-run.png"><img src="assets/demo/screenshot-run.png" width="900" alt="Real terminal screenshot: powerup run executes the greeting flow, then powerup test reports two passing tests"></a>
</p>

---

## Demo

<p align="center">
  <a href="assets/demo/powerup-demo.mp4"><img src="assets/demo/demo.gif" width="900" alt="Animated real Powerup CLI session: plan, run, test and graph commands with their actual output"></a>
</p>

<p align="center">
  <sub><b>19-second real CLI session with sound.</b> <a href="assets/demo/powerup-demo.mp4">Watch the MP4 with audio</a> · <a href="demo/README.md">capture notes</a></sub>
</p>

Every frame comes from the checked-in examples and the actual `powerup` binary.
The capture runs `plan`, `run`, `test` and `graph`; it does not use a mock terminal,
a 3D render or a hand-written output card.

### Screenshots

<p align="center">
  <a href="assets/demo/screenshot-plan.png"><img src="assets/demo/screenshot-plan.png" width="32%" alt="Screenshot: powerup plan shows the resolved child powerup, command and condition"></a>
  <a href="assets/demo/screenshot-run.png"><img src="assets/demo/screenshot-run.png" width="32%" alt="Screenshot: powerup run prints the greeting and powerup test reports two passes"></a>
  <a href="assets/demo/screenshot-graph.png"><img src="assets/demo/screenshot-graph.png" width="32%" alt="Screenshot: powerup graph shows the greeting flow edge to the hello child powerup"></a>
</p>

<p align="center">
  <sub><b>Plan</b> before execution · <b>Run + test</b> the real contract · <b>Graph</b> the composition.</sub>
</p>

The checked-in capture shows the real CLI output. See
[`demo/README.md`](demo/README.md) for the commands used and the asset list.

---

## Install

> **No Rust toolchain is required for prebuilt binaries.** The release workflow builds
> a single executable for Linux x86_64, macOS (universal) and Windows x86_64.

### Linux and macOS

```sh
curl -fsSL https://raw.githubusercontent.com/yk445kauod-coder/powerup/main/scripts/install.sh | sh
```

### Windows PowerShell

```powershell
irm https://raw.githubusercontent.com/yk445kauod-coder/powerup/main/scripts/install.ps1 | iex
```

The installer resolves the latest tagged release, verifies the archive's SHA-256
checksum, installs `powerup` for the current user, and prints the installed version.

| Platform | Prebuilt | Installer destination |
| --- | :---: | --- |
| Linux x86_64 | ✅ | `~/.local/bin/powerup` |
| macOS Intel + Apple silicon | ✅ | `~/.local/bin/powerup` |
| Windows x86_64 | ✅ | `%LOCALAPPDATA%\Programs\Powerup\powerup.exe` |
| Linux arm64 | — | build from source |
| Other targets | — | build from source |

> [!NOTE]
> Prebuilt archives are attached to tagged releases. `main` can be ahead of the latest
> binary; use the source build when you need an unreleased change.

### Choose a version or install directory

| Variable | Effect |
| --- | --- |
| `POWERUP_VERSION` | Install a specific published tag instead of the latest |
| `POWERUP_INSTALL_DIR` | Choose the destination directory |
| `POWERUP_REPO` | Override the GitHub repository used by the installer |

```sh
POWERUP_INSTALL_DIR="$HOME/bin" sh scripts/install.sh
```

### Verify the install

```sh
powerup --version
powerup doctor
```

`doctor` checks the OS, architecture, home directory, `PATH`, storage folders, catalog
health, sandbox backend and MCP setup. It exits non-zero only for failures.

### Update

Re-run the installer. It replaces the binary in place and keeps your powerups and keys.

### Uninstall

```sh
rm -f "$HOME/.local/bin/powerup"
rm -rf "$HOME/.powerup"      # removes installed powerups and signing keys
```

On Windows:

```powershell
Remove-Item "$env:LOCALAPPDATA\Programs\Powerup" -Recurse -Force
Remove-Item "$env:USERPROFILE\.powerup" -Recurse -Force
```

### Build from source

Contributors need Rust **1.88+** (edition 2024):

```sh
git clone https://github.com/yk445kauod-coder/powerup.git
cd powerup
cargo install --path crates/powerup-cli
```

Or build without installing:

```sh
cargo build --release
./target/release/powerup --version
```

---

## Quick start

### From a clone: run the checked-in examples

```sh
powerup validate examples/hello-powerup
powerup plan examples/hello-powerup --input who=Rust
powerup run examples/hello-powerup --input who=Rust
powerup run examples/greeting-flow --input who=Rust --input signature=Powerup
powerup test examples/greeting-flow
```

```console
$ powerup run examples/hello-powerup --input who=Rust
Hello, Rust!

$ powerup test examples/greeting-flow
✦ 2 test(s) for greeting-flow: 2 passed, 0 failed
  ✓ default greeting
  ✓ signed greeting
```

### From scratch: create and run your own

```sh
powerup new hello-powerup
cd hello-powerup
powerup validate .
powerup run .
powerup test .
powerup install .
```

```console
$ powerup run .
Hello from hello-powerup!

$ powerup test .
✦ 1 test(s) for hello-powerup: 1 passed, 0 failed
  ✓ generated greeting
```

`powerup install .` copies the powerup into `~/.powerup/powerups`, so it is available
from any directory as `powerup run hello-powerup`.

### Create a flow

```sh
powerup new release-flow --flow
cd release-flow
powerup test .
powerup run .
```

```console
$ powerup run .
✓ greet  Print the first line.
✓ finish  Print the closing line.

Hello from release-flow!
Flow complete.
```

### Give it to an agent

```sh
cd your-project
powerup integrate .
powerup mcp
```

`integrate` creates a local `./powerups` catalog and adds the server to `.mcp.json`:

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

Any MCP client that can start a stdio server can now discover every powerup as a tool,
read every `POWERUP.md` as a resource, and load every powerup as a prompt.

---

## The three kinds

| Kind | What you write | What it does | Best for |
| --- | --- | --- | --- |
| **Executable** | `run.command` or `wasm.artifact` + `wasm.source` | Runs one command template or a Rust/WebAssembly guest with typed inputs | Wrappers, scripts, portable Rust logic, automation |
| **Flow** | `flow.steps` | Runs ordered commands and powerups, captures state, evaluates conditions | Pipelines, orchestration, multi-step recipes |
| **Skill** | `POWERUP.md` + optional `scripts/`, `references/`, `assets/` | Returns instructions to an agent; executes nothing by itself | Playbooks, reviews, writing workflows, domain knowledge |

### Choose a kind

- Need to run a process? Use **executable**.
- Need portable Rust logic with no shell or Python? Use an **executable** with a Wasm guest; see [Rust and WebAssembly](#rust-and-webassembly).
- Need to run several things in order, pass output forward, or skip a step? Use **flow**.
- Need to teach an agent a workflow, with no command to execute? Use **skill**.

A skill can still ship scripts. The difference is that `powerup run` does not execute a
skill; MCP returns its instructions so the agent can decide what to do.

---

## How it works

```text
my-powerup/
├── POWERUP.md       # required: human + agent documentation, H1 = powerup name
├── powerup.yaml     # required: machine-readable manifest
├── Cargo.toml       # optional: Rust guest for a Wasm executable
├── src/lib.rs       # optional: Wasm guest source
├── guest.wasm       # optional: checked-in Wasm artifact
├── scripts/         # optional: helpers a skill may call
├── references/      # optional: checklists and durable notes
├── assets/          # optional: templates and fixtures
├── tests/           # optional: declarative tests/*.yaml
└── fixtures/        # optional: offline inputs used by tests
```

The same contract drives all three paths: validate the manifest and docs, route by
`kind`, then execute locally or expose the result to agents over MCP. `powerup graph`
shows the composition edges before a flow runs.

### Resolution order

`powerup show` and `powerup run` resolve a target in this order:

1. A path, when the argument looks like one (`./demo`, `/tmp/demo`, `..\demo`).
2. `./powerups/<name>` — the project copy wins.
3. `~/.powerup/powerups/<name>` — the installed copy.
4. `./<name>` — the folder `powerup new` just created.

`powerup list` scans `./powerups` and `~/.powerup/powerups`. `powerup install` writes to
the user store; `powerup integrate` creates the project catalog.

### Inspect before you run

`powerup plan <name> [--input key=value]` resolves inputs and prints what would run
without spawning a process. For flows it shows every step, child powerup and output
template. Values that depend on an earlier step stay as templates and are marked
`dynamic`, so an agent can inspect the shape of a pipeline before trusting it.

### Runtime environment

Every executed powerup receives:

| Variable | Value |
| --- | --- |
| `POWERUP_NAME` | Manifest name |
| `POWERUP_VERSION` | Manifest version |
| `POWERUP_DIR` | Powerup directory |
| `POWERUP_MANIFEST` | Absolute path to `powerup.yaml` |
| `POWERUP_INPUT_<NAME>` | Each resolved input, uppercased with `-` → `_` |
| `run.env` keys | Each value rendered from declared inputs |

`POWERUP_*` names are reserved. `run.env` cannot override them. A Wasm guest
does not receive environment variables or a filesystem; it receives the manifest
name, resolved inputs and path file contents in the JSON request instead.

---

## Format

A powerup is two required files. Everything else is optional supporting material.

### `powerup.yaml`

```yaml
name: hello-powerup
version: 0.1.0
description: Says hello to someone
author: ""
tags: [example, greeting]
inputs:
  - name: who
    type: string
    required: false
    default: world
    description: The person or agent to greet
run:
  command: "echo Hello, {{who}}!"
  env:
    GREETING: "Hello, {{who}}"
  timeout_seconds: 30
  cwd: inherit
```

| Field | Required | Rules |
| --- | :---: | --- |
| `name` | ✅ | Lowercase letters, digits and single hyphens; max 64 characters |
| `version` | ✅ | Semantic version, for example `0.1.0` |
| `description` | ✅ | One clear sentence |
| `author` | — | Free text; may be empty |
| `tags` | — | Unique, no whitespace, max 32 characters each |
| `category` | — | Catalog category; used by list, search and catalog |
| `inputs` | — | Typed input declarations |
| `kind` | — | `executable` (default), `flow` or `skill` |
| `run` | executable | Command template plus optional env, timeout and cwd |
| `wasm` | executable | `artifact`, optional `source`, and optional `timeout_seconds` |
| `flow` | flow | Ordered steps and an optional output template |
| `sandbox` | — | `true` enforces `permissions` on supported platforms |
| `permissions` | sandbox | Network, file and executable allowlists |

Unknown fields are rejected. A typo is an error, not a silent surprise.

### Inputs

| Field | Required | Rules |
| --- | :---: | --- |
| `name` | ✅ | Letter or `_`, then letters, digits, `_` or `-` |
| `type` | — | `string` (default), `integer`, `number`, `boolean` or `path` |
| `required` | — | Defaults to `false`; required inputs cannot declare a default |
| `default` | — | Must match `type` and be in `choices` when choices exist |
| `choices` | — | Allowed values; useful for constrained inputs |
| `description` | — | Shown by `powerup show` and MCP |

Optional inputs without a default are passed as an empty string. A `path` input
is resolved against the caller's working directory before the command starts, so
`powerup run pdf-table --input pdf=report.pdf` works from any directory, not just
the powerup's own directory.

### Commands and templates

Use `{{name}}` or `{{ name }}` inside `run.command` and flow step commands. Every
placeholder must refer to a declared input or an earlier flow step; validation catches
unknown and unterminated placeholders.

Commands are executed **directly**, without a shell:

- arguments are split with shell-like quoting (`'`, `"`, `\`);
- values are substituted after tokenization, so `--input who="big world"` stays one
  argument even though it contains a space;
- pipes, redirects and globs need an explicit shell, for example
  `sh -c "echo {{who}} | tr a-z A-Z"` on Unix or `cmd /C echo {{who}}` on Windows.

On Windows, if an executable is not found, Powerup retries through `cmd /C` so built-ins
such as `echo` still work.

### Run options

| Field | Rules |
| --- | --- |
| `run.command` | Required for executable powerups; non-empty command template |
| `run.env` | Extra environment variables; keys cannot start with `POWERUP_` |
| `run.timeout_seconds` | Integer from 1 to 86400; the process is killed when it expires |
| `run.cwd` | `inherit` (default) or `powerup`; use `powerup` for bundled scripts and fixtures |

`powerup run` streams stdout and stderr, returns the child's exit code, and reports a
signal or timeout as an error.

### Rust and WebAssembly

An executable powerup can be a Rust guest instead of a shell command. The guest is
compiled to `wasm32-unknown-unknown` and executed by the built-in `wasmi` runtime.
It imports no host functions, so it cannot open files, use the network, or spawn
processes. Declare a `path` input and the host reads that file for the guest.

```yaml
name: pdf-table
version: 0.4.0
description: Extract a table from a PDF
inputs:
  - name: pdf
    type: path
    required: true
wasm:
  artifact: pdf_table.wasm
  source: src/lib.rs
  timeout_seconds: 60
kind: executable
```

| Field | Required | Rules |
| --- | :---: | --- |
| `wasm.artifact` | ✅ | Relative `.wasm` path inside the powerup |
| `wasm.source` | — | Relative `.rs` path that produced the artifact |
| `wasm.timeout_seconds` | — | Integer from 1 to 86400; default is no timeout |

`powerup new <name> --wasm` scaffolds `Cargo.toml`, `src/lib.rs`, a manifest and
a passing test, then builds the artifact for you. `powerup build <path|name>` runs
Cargo for `wasm.source` and copies the result to `wasm.artifact`. Users who
install a powerup do not need a Rust toolchain; the checked-in `.wasm` is enough.

Guest ABI:

```text
powerup_alloc(len) -> ptr
powerup_run(ptr, len) -> exit_code
powerup_output_ptr() -> ptr
powerup_output_len() -> len
```

The host writes a JSON request to guest memory. Path inputs appear as base64 in
`files`, with failures in `file_errors`. The guest writes a JSON response with
`stdout`, `stderr`, and `exit_code`. A non-zero exit code is propagated.

`pdf-table` is the reference implementation: `src/pdf.rs` parses PDFs and
decrypts standard-security dictionaries, `src/security.rs` handles RC4 and AES,
`src/table.rs` reconstructs positioned and vector-ruled tables, and `src/lib.rs`
owns the ABI.

### Flows

A flow is an ordered list of steps. A step runs a child powerup or a command. Later
steps can read earlier output through `steps.<id>.*`.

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
| --- | :---: | --- |
| `id` | ✅ | Unique within the flow; letter or `_`, then letters, digits, `_` or `-` |
| `description` | — | Shown by `powerup show` and in run results |
| `powerup` | one of | Child name or path; resolved next to the flow first, then through the catalog |
| `command` | one of | Command template; same quoting, env and timeout rules as `run.command` |
| `inputs` | powerup | Child input map rendered from flow state |
| `env` | command | Environment map rendered from flow state; `POWERUP_*` is reserved |
| `timeout_seconds` | — | 1 to 86400; applies to a command step |
| `cwd` | — | `inherit` or `powerup`; applies to a command step |
| `when` | — | Skip the step when the condition is false |
| `retry` | — | Retry a failed command or child powerup; see below |
| `continue_on_error` | — | Run later steps after a failure; the flow still reports failure |

Available state keys:

| Key | Value |
| --- | --- |
| `steps.<id>.stdout` | Captured standard output |
| `steps.<id>.stderr` | Captured standard error |
| `steps.<id>.output` | Captured output; for a child flow, its final output |
| `steps.<id>.exit_code` | Exit code, or empty when skipped |
| `steps.<id>.success` | `true` or `false` |
| `steps.<id>.attempts` | Number of attempts made; `0` when skipped |

`when` supports a truthy rendered value and these operators:

```yaml
when: "{{format}} == csv"
when: "{{format}} != json"
when: "{{steps.extract.stdout}} contains Name"
when: "{{path}} starts_with reports/"
when: "{{path}} ends_with .md"
```

An empty string, `0`, `false`, `no` and `off` are false. Conditions run before the step
and can use declared inputs and earlier steps only.

A failed step can retry with exponential backoff. `attempts` counts the first try,
so `attempts: 3` means one initial attempt and at most two retries:

```yaml
flow:
  steps:
    - id: fetch
      retry:
        attempts: 3
        delay_ms: 250
        backoff: 2.0
      command: "curl --fail --silent {{url}}"
```

The delay before a retry is `delay_ms * backoff^(n-1)`, capped at 60 seconds.
Retries apply to command and child powerup steps, and the final attempt is what
`powerup run` reports. The attempt count is available as `steps.<id>.attempts`
and in `--json` / MCP results as `attempts`.

Flow execution is sequential and visible:

- each step captures stdout and stderr;
- a non-zero step is retried according to `retry`, then stops the flow unless
  `continue_on_error: true`;
- the flow's exit code is the last non-zero step code, or `1` for a setup error;
- `flow.output` is rendered after the last step; when omitted, the last step's stdout
  is returned;
- nested flows are allowed up to 32 levels, which stops accidental cycles;
- `powerup test` runs flows with the same assertions as commands.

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
inputs, its workflow and its output contract.

`powerup show` prints the file verbatim. MCP resources and prompts return it to agents.
A mismatched or missing H1 is a **warning** so existing powerups keep working; missing
files, invalid YAML and invalid frontmatter are **errors**.

### Validation

`powerup validate [path]` (default `.`) checks:

- `powerup.yaml` exists, is valid YAML and has no unknown fields;
- name, version, description, category and tags follow the rules;
- input names are unique and defaults/choices match their types;
- required inputs do not declare defaults;
- an executable declares exactly one of `run.command` or `wasm.artifact`;
- `wasm.artifact` is a relative `.wasm` file that exists and starts with the Wasm magic;
- `wasm.source` is a relative `.rs` file when declared;
- flow and skill powerups do not define `run.command` or `wasm`;
- `flow.steps` is present for flow powerups, has unique ids, and every step declares
  exactly one of `command` or `powerup`;
- flow templates reference only inputs and previous step outputs;
- flow step commands obey `permissions.commands` when an allowlist is declared;
- `run.env` keys are valid, do not use `POWERUP_*`, and render only declared inputs;
- timeouts, working directories and sandbox permissions are coherent;
- `POWERUP.md` exists and has a matching H1 heading.

Errors exit with code `1`. Warnings are printed but exit with code `0`.

### Declarative tests

Executable and flow powerups can ship `tests/*.yaml`. Each file runs the powerup with
declared inputs and checks its result. This is how a person or agent verifies a
capability before installing or trusting it.

```yaml
name: greets Rust
inputs:
  who: Rust
expect:
  exit_code: 0
  stdout_contains:
    - "Hello, Rust!"
```

- `name` is optional; the file stem is used otherwise.
- `inputs` is a string map passed through normal input validation.
- `expect.exit_code` defaults to `0`.
- `stdout_contains` and `stderr_contains` are required substrings.
- `stdout_not_contains` and `stderr_not_contains` reject output that should not appear,
  such as page headers or leaked secrets.

```sh
powerup test ./my-powerup
powerup test --all
powerup --json test --all
```

`powerup test --all` is the catalog quality gate: it runs every executable and
flow suite, skips instruction-only skills, and fails when an executable has no
`tests/` directory.

The command exits `1` if any test fails and prints the failing assertion plus a short
output excerpt. A missing `tests/` directory is an error, not a silent pass.

---

## CLI reference

Global options: `-v`/`--verbose` (repeat for debug and trace), `--no-color`, and
`--json` (stable machine-readable output). `NO_COLOR` also disables ANSI colors.

### Author and inspect

| Command | What it does |
| --- | --- |
| `powerup new <name> [--skill\|--flow\|--wasm] [--category <category>]` | Create `./<name>` with a manifest, `POWERUP.md`, and a passing test; `--wasm` also writes and builds a Rust guest |
| `powerup list [--category <c>] [--tag <t>] [--kind <k>]` | List local and installed powerups with health warnings |
| `powerup catalog [path] [--output <file>] [--markdown]` | Validate and index a catalog tree, detecting duplicate names |
| `powerup show <name>` | Show metadata, inputs, command or flow steps, and `POWERUP.md` |
| `powerup validate [path]` | Validate a powerup directory or `powerup.yaml` |
| `powerup build <path\|name>` | Compile `wasm.source` to `wasm.artifact` with Cargo |
| `powerup test [path\|name]` | Run declarative `tests/*.yaml` scenarios |
| `powerup test --all [catalog]` | Run every executable suite and fail when an executable has no tests |

### Execute

| Command | What it does |
| --- | --- |
| `powerup plan <name> [--input key=value]` | Render the command or flow steps without executing anything |
| `powerup graph [path] [--dot] [--check]` | Resolve flow child references, report cycles and missing children, and optionally emit Graphviz DOT |
| `powerup run <name> [--input key=value] [--sandbox]` | Run a command or flow, stream output, and propagate the exit code |

`--input` is repeatable. Values may contain `=`. Duplicate keys, unknown inputs and
missing required inputs produce a clear error before the command starts.

For a flow, human output shows one line per step and the final `flow.output`; JSON output
includes `kind: "flow"`, `output` and the complete `steps` array.

`powerup graph` scans a catalog root (defaults to `./powerups`), resolves each flow's
`powerup` child by path first and by name second, and reports missing children, cycles and
invalid catalog entries. `--check` exits `1` when any of those are present, so the same
command works in CI. `--dot` emits Graphviz; `--json` returns the graph object.

### Share and trust

| Command | What it does |
| --- | --- |
| `powerup pack <name> [--output <file>] [--force]` | Create a portable `.powerup.tar.gz` and `.sha256` sidecar |
| `powerup verify <pack> [--sha256 <hex>] [--public-key <hex>] [--require-signature]` | Verify a checksum and optionally an Ed25519 signature |
| `powerup key generate [--output <file>] [--force]` | Generate an Ed25519 signing key |
| `powerup key show [--key <file>]` | Print the public key for a private key |
| `powerup sign <pack> [--key <file>] [--output <file>] [--force]` | Write a detached `.sig` sidecar |
| `powerup search [query] [--category <c>] [--tag <t>] [--kind <k>] [--registry <url>]` | Search the local catalog or a remote registry |
| `powerup install <path\|pack\|url\|name> [--registry <url>] [--version <v>] [--sha256 <hex>] [--force]` | Install a local powerup, remote pack, or signed registry entry |

### Integrate

| Command | What it does |
| --- | --- |
| `powerup mcp` | Run the MCP server over stdio |
| `powerup integrate [path] [--force]` | Add a `./powerups` catalog and `.mcp.json` entry to a project |
| `powerup import skill <path> [--output <dir>] [--force]` | Import an Agent Skills `SKILL.md` as a skill powerup |
| `powerup export skill <name> [--output <dir>] [--force]` | Export a powerup as a `SKILL.md` directory |
| `powerup doctor` | Check environment, folders, catalog health, sandbox and MCP settings |

### JSON output

`--json` works with `new`, `list`, `show`, `plan`, `graph`, `run`, `validate`, `build`,
`test`, `pack`, `install`, `verify`, `search`, `key`, `sign`, `integrate` and `doctor`. Exit codes keep
their usual meaning.

```json
{
  "name": "hello-powerup",
  "version": "0.1.0",
  "kind": "executable",
  "success": true,
  "exitCode": 0,
  "stdout": "Hello, Rust!\n",
  "stderr": ""
}
```

### Exit codes

| Code | Meaning |
| :---: | --- |
| `0` | Success, including validation with warnings |
| `1` | Validation, runtime, install, verify or test failure |
| `2` | Invalid CLI usage (unknown command or flag) |
| child code | `powerup run` propagates the command's exit code (0–255) |

### Environment variables

| Variable | Purpose |
| --- | --- |
| `POWERUP_HOME` | Override the storage base; default `~/.powerup` |
| `POWERUP_REGISTRY` | Default registry index for search and install |
| `NO_COLOR` | Disable ANSI colors |
| `RUST_LOG` | Tracing filter; `-v` also raises the level |
| `POWERUP_VERSION` | Installer: choose a published tag |
| `POWERUP_INSTALL_DIR` | Installer: choose the destination directory |
| `POWERUP_REPO` | Installer: override the GitHub repository |

---

## MCP server

`powerup mcp` speaks **JSON-RPC 2.0 over stdio**, one JSON message per line. It is the
bridge between a powerup catalog and an agent.

| Surface | What it provides |
| --- | --- |
| `tools/list` | The `powerup` management tool plus one tool per powerup |
| `tools/call` | Management actions `list`, `show`, `plan`, `run`, `test`, `validate`, `verify`, or a direct per-powerup call |
| `resources/list`, `resources/read` | Every `POWERUP.md` as `powerup://<name>/POWERUP.md` |
| `prompts/list`, `prompts/get` | Every powerup as a prompt, with an optional `task` argument |

Per-powerup tool schemas are generated from `powerup.yaml`: input names, types, defaults,
choices and `required` all become JSON Schema. An executable powerup's tool runs its
command; a flow's tool runs its steps; a skill powerup's tool returns its instructions.

### Client configuration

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

`powerup integrate .` writes this entry for you, creates `./powerups`, and preserves
unrelated servers in `.mcp.json`. Replacing an existing `powerup` entry requires
`--force`.

### Example requests

```json
{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"powerup","arguments":{"action":"plan","name":"hello-powerup","inputs":{"who":"Rust"}}}}
```

```json
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"powerup","arguments":{"action":"run","name":"hello-powerup","inputs":{"who":"Rust"}}}}
```

```json
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"hello-powerup","arguments":{"who":"Rust"}}}
```

The result is a normal MCP tool result whose text is pretty-printed JSON. Execution
failures (missing powerup, invalid input, non-zero exit) set `isError: true` and keep the
structured details in the text payload.

stdout carries protocol messages only; logs go to stderr. Use `-v` or `RUST_LOG` for
diagnostics.

---

## Library

The repository ships a validated catalog under `powerups/`: **77 powerups across 19
categories**, including engineering, security, AI, data, design, writing, product,
operations, mobile, a self-contained PDF table extractor and four executable automation
powerups.

| Category | Count | Focus |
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
| `automation` | 4 | executable Git and repository utilities |

Browse [`powerups/README.md`](powerups/README.md) and the generated
[`powerups/CATALOG.md`](powerups/CATALOG.md).

```sh
# Scan and validate the whole catalog
powerup catalog powerups

# Discover without a remote registry
powerup search security
powerup search review --category engineering
powerup list --category ai --kind skill

# Inspect and use an entry
powerup show code-review
powerup export skill code-review --output ./skills/code-review
powerup install powerups/engineering/code-review

# Executable automation entries
powerup run git-changelog --input count=10
powerup run repo-todos --input limit=25
```

### Featured collections

Collections are opinionated starting points. They are plain YAML so a team can review,
edit and hand them to an agent or install script.

- [`ship-it`](powerups/collections/ship-it.yaml) — review, test, release, learn.
- [`full-stack`](powerups/collections/full-stack.yaml) — product surface from UI to data.
- [`ai-team`](powerups/collections/ai-team.yaml) — prompts, retrieval, agents, evals, safety.
- [`startup`](powerups/collections/startup.yaml) — validate, price, raise, launch.
- [`content-studio`](powerups/collections/content-studio.yaml) — write, edit, film, repurpose.
- [`security-program`](powerups/collections/security-program.yaml) — model, review, audit, respond.
- [`maintainer`](powerups/collections/maintainer.yaml) — run a healthy open-source project.
- [`engineering-manager`](powerups/collections/engineering-manager.yaml) — plan, decide, onboard, grow.

---

## Examples

Every directory under [`examples/`](examples/) is a complete, validated powerup.

| Example | Kind | What it shows | Try it |
| --- | --- | --- | --- |
| [`hello-powerup`](examples/hello-powerup) | executable | One input, one command template, live output | `powerup run examples/hello-powerup --input who=Rust` |
| [`greeting-flow`](examples/greeting-flow) | flow | Child powerup, captured state, conditional step, combined output | `powerup run examples/greeting-flow --input who=Rust --input signature=Powerup` |
| [`sandboxed-hello`](examples/sandboxed-hello) | executable | Landlock + seccomp permissions | `powerup run examples/sandboxed-hello` |
| [`code-review`](examples/code-review) | skill | Instructions, `scripts/` and `references/` | `powerup show examples/code-review` |
| [`writing-review`](examples/writing-review) | skill | Editing workflow with an output contract | `powerup show examples/writing-review` |
| [`design-review`](examples/design-review) | skill | Interface critique and accessibility checks | `powerup show examples/design-review` |
| [`video-shotlist`](examples/video-shotlist) | skill | Production planning with a shot table | `powerup show examples/video-shotlist` |
| [`wowdgits`](examples/wowdgits) | skill | Widget and design-kit library over MCP | `powerup show examples/wowdgits` |
| [`pdf-table`](powerups/data/pdf-table) | executable | Offline fixtures and declarative tests | `powerup test powerups/data/pdf-table` |

Skills do not run a command. Load them through an MCP prompt or resource, or export them
into an Agent Skills directory:

```sh
powerup export skill examples/code-review --output ./code-review-skill
```

---

## Security and trust

Powerup is designed so you can inspect a capability before you run it, and verify a
package before you install it.

| Layer | Guarantee |
| --- | --- |
| Validation and plans | Manifests, docs, inputs, templates, flows, timeouts and permissions are checked before execution; `plan` renders the result without spawning a process |
| Packs | `.powerup.tar.gz` plus a `sha256sum`-compatible `.sha256` sidecar |
| Signatures | Detached Ed25519 `.sig` sidecars; `verify` can pin a public key or require a signature |
| Extraction | Rejects absolute paths, `..`, symlinks, hard links, duplicate entries, and archives over 4096 entries or 128 MiB uncompressed |
| Remote installs | Require a checksum; registry entries can also publish a signature and public key |
| Sandbox | Opt-in Linux Landlock ABI v4 plus seccomp; no network or writes unless granted |
| MCP | stdout carries protocol messages only; logs go to stderr |

> [!IMPORTANT]
> **A powerup runs with your user permissions unless you enable the sandbox.** Powerup
> validates what a manifest declares; it cannot make an untrusted command safe. Read
> `POWERUP.md`, inspect `powerup.yaml`, run `powerup test`, and use `--sandbox` or signed
> packs when the source is not fully trusted.

The sandbox is Linux-only. On other platforms, `powerup run --sandbox` fails closed
instead of silently running unrestricted. `powerup validate` works everywhere.

The workspace denies `unsafe` code by default. The sandbox has one documented
`#[allow(unsafe_code)]` block for the `pre_exec` setup required by Landlock and seccomp.

---

## Troubleshooting

| Symptom | Fix |
| --- | --- |
| `powerup: command not found` | Add the install directory to `PATH` and open a new shell |
| `unknown input` | Run `powerup show <name>` to see accepted inputs and defaults |
| `unknown field` during validation | Remove the typo; unknown manifest fields are rejected on purpose |
| Pipes or redirects do not work | Use an explicit shell: `sh -c "..."` or `cmd /C ...` |
| Sandbox backend unsupported | The sandbox is Linux-only; run without `--sandbox` or use Linux |
| MCP client sees no tools | Run from a project with `./powerups`, or run `powerup integrate .` |
| Checksum mismatch | Re-download the pack and its `.sha256`; do not install on a mismatch |
| Linux arm64 installer stops | No prebuilt Linux arm64 binary yet; build from source |
| Windows automation powerup fails | The four `automation` entries use POSIX `sh`, `git`, `find` and `grep`; use WSL or Git Bash |

---

## FAQ

<details>
<summary><strong>Is Powerup an agent framework?</strong></summary>

No. Powerup does not run an agent loop, choose tools or manage conversations. It gives
agents a discoverable, validated capability surface over MCP. Your agent stays in charge.

</details>

<details>
<summary><strong>Do I need Rust?</strong></summary>

No, for prebuilt binaries. You need Rust 1.88+ only to build from source or contribute.

</details>

<details>
<summary><strong>Does Powerup replace MCP?</strong></summary>

No. Powerup serves MCP. The same catalog is also a CLI, a portable pack format and a
human-readable folder, so the capability is useful with or without an agent.

</details>

<details>
<summary><strong>Can I use my existing Agent Skills?</strong></summary>

Yes. `powerup import skill` turns a `SKILL.md` directory into a skill powerup, and
`powerup export skill` writes one back. The frontmatter fields are compatible.

</details>

<details>
<summary><strong>Does it run commands in a shell?</strong></summary>

No. Commands run directly with shell-like argument quoting, which keeps values as single
arguments. If you need pipes or redirects, invoke `sh -c` or `cmd /C` explicitly.

</details>

<details>
<summary><strong>Can I use it in CI?</strong></summary>

Yes. `--json` produces stable machine-readable output, exit codes are meaningful, and
`powerup test`, `powerup validate` and `powerup catalog` are designed for CI gates.

</details>

<details>
<summary><strong>Where are powerups stored?</strong></summary>

Project powerups live in `./powerups`. Installed powerups live in
`~/.powerup/powerups`. Keys live in `~/.powerup/keys`. Set `POWERUP_HOME` to move the
user store.

</details>

<details>
<summary><strong>How do I share a powerup with my team?</strong></summary>

Run `powerup pack`, publish the archive and its `.sha256` sidecar, optionally sign it with
`powerup sign`, then let teammates run `powerup install <url> --sha256 <hex>` or install
by name from a registry index.

</details>

<details>
<summary><strong>Can I see what will run before executing it?</strong></summary>

Yes. Run `powerup plan <name> --input key=value`. It resolves inputs, expands static
child powerups, and prints every command or flow step. Values that depend on an earlier
step remain as templates and are marked `dynamic`; use `powerup run` when you are ready
to execute.

</details>

<details>
<summary><strong>Is the format stable?</strong></summary>

Powerup is pre-1.0. The format is documented and validated, but changes are recorded in
[`CHANGELOG.md`](CHANGELOG.md). Pin a release and run `powerup validate` in CI when you
depend on it.

</details>

---

## Development

```sh
git clone https://github.com/yk445kauod-coder/powerup.git
cd powerup
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

The current suite passes **296 tests**. CI also validates the 77-entry
catalog and runs the checked-in examples.

### Project layout

```text
powerup/
├── Cargo.toml
├── crates/
│   ├── powerup-core/      # model, validation, storage, execution, flows, plans, packs, registry
│   ├── powerup-cli/       # the `powerup` binary
│   ├── powerup-macros/    # the #[powerup] attribute macro
│   └── powerup-mcp/       # stdio MCP server with tools, resources and prompts
├── powerups/              # validated 77-entry library, 19 categories
│   ├── CATALOG.md
│   ├── catalog.json
│   ├── collections/
│   └── <category>/<name>/
├── examples/
│   ├── hello-powerup/     # executable
│   ├── greeting-flow/     # flow with a child powerup
│   ├── sandboxed-hello/   # Linux sandbox example
│   └── ...                # skills and integrations
├── assets/
│   ├── logo.jpg
│   ├── logo.svg
│   └── demo/              # real CLI screenshots, GIF and MP4
├── demo/                  # capture notes and checked-in media assets
├── scripts/
│   ├── install.sh         # Linux/macOS binary installer
│   └── install.ps1        # Windows binary installer
├── CHANGELOG.md
├── CONTRIBUTING.md
├── SECURITY.md
└── README.md
```

### Rust macro

Annotate a function with `#[powerup]` and it appears in the Rust registry with its name,
docs and parameters derived automatically:

```rust
use powerup_macros::powerup;

/// Adds two numbers.
#[powerup]
fn add(a: i64, b: i64) -> i64 {
    a + b
}
```

```rust
use serde_json::json;
use powerup_core::registry;

let args = json!({ "a": 2, "b": 3 });
let args = args.as_object().cloned().unwrap_or_default();
let value = registry::call("add", args).await?;
assert_eq!(value, json!(5));
```

The function name becomes the powerup name in kebab-case (`search_docs` →
`search-docs`), and the doc comment becomes the description. Sync and async functions
are supported; `Result<T, E>` is supported when `E: Display`. See
[`crates/powerup-macros/tests/registry.rs`](crates/powerup-macros/tests/registry.rs)
for every supported shape.

### Release

Pushing a `v*` tag runs [`.github/workflows/release.yml`](.github/workflows/release.yml),
which builds Linux x86_64, macOS universal and Windows x86_64 binaries, attaches SHA-256
checksums, and publishes a GitHub release.

### Brand

The primary mark is the original `assets/logo.jpg` artwork: a black four-point sparkle
inside an irregular orange circle on a white rounded square over a soft lavender field.
The accent is **`#F46623`**. Assets live in [`assets/`](assets/).
The voice is playful but technical: say what it does, then show the command.

---

## Contributing

Issues and pull requests are welcome. Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before
changing the format, the CLI contract or the MCP schema. Security reports belong in
[`SECURITY.md`](SECURITY.md), not in a public issue.

- [Contributing guide](CONTRIBUTING.md)
- [Code of conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)
- [Changelog](CHANGELOG.md)

## License

MIT — see [`LICENSE`](LICENSE).

<p align="center">
  <sub>Built in Rust. Designed for people and agents. Accent <code>#F46623</code>.</sub>
</p>

<p align="center">
  <a href="https://github.com/yk445kauod-coder/powerup">GitHub</a> ·
  <a href="https://github.com/yk445kauod-coder/powerup/issues">Issues</a> ·
  <a href="https://github.com/yk445kauod-coder/powerup/releases">Releases</a> ·
  <a href="https://github.com/yk445kauod-coder/powerup/stargazers">Star the repo</a>
</p>
