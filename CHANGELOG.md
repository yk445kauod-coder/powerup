# Changelog

All notable changes to Tricks are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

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

- `trick-core`: `trick.yaml` parsing, validation, safe command templating,
  local and installed stores, atomic installation and a Rust function registry.
- `trick` CLI: `new`, `list`, `show`, `validate`, `run`, `install`, `doctor`
  and `mcp`.
- `#[trick]` attribute macro with automatic name, doc-comment description and
  typed parameter metadata.
- `trick-mcp`: a newline-delimited JSON-RPC 2.0 server exposing one `trick` tool
  with `list`, `show` and `run` actions over stdio.
- Working `examples/hello-trick`.
- Documentation for the format, CLI, MCP server, macro and security model.

[Unreleased]: https://github.com/yk445kauod-coder/tricks/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/yk445kauod-coder/tricks/releases/tag/v0.1.1
[0.1.0]: https://github.com/yk445kauod-coder/tricks/releases/tag/v0.1.0
