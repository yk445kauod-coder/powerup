# Security policy

## Supported versions

| Version | Supported |
| --- | --- |
| 0.1.x | Yes |

## Reporting a vulnerability

Use GitHub's private vulnerability reporting:

<https://github.com/yk445kauod-coder/tricks/security/advisories/new>

Do not open a public issue, discussion or pull request for a vulnerability, and do
not include tokens, credentials, private repository contents or personal data in a
report.

Please include:

- the affected version or commit,
- the platform and Rust version,
- a minimal reproduction using a harmless command,
- the impact and any known workaround.

You can expect an acknowledgement within a few days. This is a volunteer project,
so timelines are best effort. Credit is given in the advisory unless you ask to
remain anonymous.

## Threat model

Tricks runs commands that the user installs or writes. That is the product, not a
vulnerability. The security boundary is:

- a trick is trusted code, like a shell script or a Makefile;
- input values must be passed as data, never reinterpreted as extra shell syntax;
- `trick install` must copy a validated directory without following symbolic links;
- the MCP server must keep protocol traffic on stdout and logs on stderr;
- a malformed manifest, missing file or closed pipe must produce an error, not a
  panic.

Only install tricks from sources you trust. Review `trick.yaml` and `TRICK.md`
before running a trick, especially when it came from an agent.
