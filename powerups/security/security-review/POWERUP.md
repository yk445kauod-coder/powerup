---
name: security-review
description: Review a change for real security boundaries, exploit paths, and missing controls. Use when
  code touches authentication, authorization, payments, files, or untrusted input; a feature crosses a
  trust boundary; a release needs a security-focused pass.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: security
  tags: security, review, appsec
---
# security-review

Review a change for real security boundaries, exploit paths, and missing controls.

## When to use

- Code touches authentication, authorization, payments, files, or untrusted input
- A feature crosses a trust boundary
- A release needs a security-focused pass

## Workflow

1. Map assets, actors, trust boundaries, and entry points before reading implementation details.
2. Check authorization on every object, input validation, output encoding, secrets, and error leakage.
3. Trace abuse cases: injection, traversal, replay, privilege escalation, SSRF, and resource exhaustion.
4. Report only exploitable issues with concrete preconditions and a fix; mark best-practice advice separately.

## Quality bar

- Every finding names an attacker capability and an asset at risk.
- Authorization is enforced server-side, not only in the UI.
- Secrets and sensitive data do not appear in logs or errors.

## Output

A threat-oriented review with severity, evidence, and remediation.

## Safety

Do not test against systems you do not own or lack permission to assess. Never include live secrets in a report.

## Use it

```sh
powerup show security-review
powerup export skill security-review --output ./skills/security-review
```

## Related

- [`threat-model`](../threat-model/POWERUP.md) — Model a feature or system with assets, actors, trust boundaries, threats, and concrete mitigations.
- [`secrets-hygiene`](../secrets-hygiene/POWERUP.md) — Find secret handling risks and replace them with scoped, rotated, auditable access.
- [`dependency-audit`](../dependency-audit/POWERUP.md) — Assess third-party dependencies for known vulnerabilities, maintenance risk, and supply-chain exposure.
