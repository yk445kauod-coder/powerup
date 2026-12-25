# Security policy

## Supported versions

| Version | Supported |
| --- | --- |
| 0.6.x | Yes |

## Reporting a vulnerability

Use GitHub's private vulnerability reporting:

<https://github.com/yk445kauod-coder/powerup/security/advisories/new>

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

Powerup runs commands that the user installs or writes. That is the product, not a
vulnerability. The security boundary is:

- a powerup is trusted code, like a shell script or a Makefile;
- input values must be passed as data, never reinterpreted as extra shell syntax;
- `powerup install` must copy a validated directory without following symbolic links;
- packs carry a SHA-256 sidecar and installs must reject a mismatched digest;
- remote installs must never run without a checksum, and signed registry entries
  must be rejected when the signature or trusted key does not match;
- private signing keys must be created with restrictive permissions and never be
  uploaded or included in a pack;
- `sandbox: true` must fail closed when the platform backend is unavailable, and
  must deny undeclared network, filesystem and command access;
- `run.timeout_seconds` must terminate a runaway command;
- the MCP server must keep protocol traffic on stdout and logs on stderr;
- a malformed manifest, missing file or closed pipe must produce an error, not a
  panic.

Only install powerups from sources you trust. Review `powerup.yaml` and `POWERUP.md`
before running a powerup, especially when it came from an agent.

## Sandbox limitations

The sandbox is defence in depth, not a replacement for reviewing code. It uses
Landlock ABI v4 and seccomp on Linux. It requires a kernel with the relevant
features; when they are unavailable the run fails instead of running unrestricted.
It does not hide data that the process can already read through inherited file
descriptors, and it does not protect against kernel vulnerabilities. Network denial
uses a seccomp syscall filter for the common socket calls; a kernel feature policy
is applied through Landlock for TCP bind and connect. On macOS and Windows there is
no backend yet, so sandboxed powerups cannot run there. Do not treat a sandboxed
powerup as safe merely because it is sandboxed. Checksums prove integrity; Ed25519
signatures prove who signed a pack only when you pin a key you trust.
