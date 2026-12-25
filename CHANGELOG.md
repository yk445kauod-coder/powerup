# Changelog

All notable changes to Tricks are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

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

[Unreleased]: https://github.com/yk445kauod-coder/tricks/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/yk445kauod-coder/tricks/releases/tag/v0.1.0
