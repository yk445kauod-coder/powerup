---
name: secrets-hygiene
description: Find secret handling risks and replace them with scoped, rotated, auditable access. Use when
  a repository, CI job, or service may contain credentials; a secret may have leaked or is shared across
  environments; a team needs a rotation and storage policy.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: security
  tags: security, secrets, credentials
---
# secrets-hygiene

Find secret handling risks and replace them with scoped, rotated, auditable access.

## When to use

- A repository, ci job, or service may contain credentials
- A secret may have leaked or is shared across environments
- A team needs a rotation and storage policy

## Workflow

1. Inventory secret types, locations, consumers, scopes, and expiry without printing values.
2. Check source, history, logs, build artifacts, environment files, and third-party integrations.
3. Move secrets to a managed store, scope them per environment, and define rotation and revocation.
4. Add scanning, least-privilege access, and an incident path for future exposure.

## Quality bar

- No secret value is copied into the report.
- Every remaining secret has an owner, scope, and rotation path.
- Revocation is possible without redeploying unrelated systems.

## Output

A secret inventory, risk ranking, remediation plan, and rotation checklist.

## Safety

Never print, commit, or transmit a live credential. Coordinate revocation before deleting the only copy.

## Use it

```sh
powerup show secrets-hygiene
powerup export skill secrets-hygiene --output ./skills/secrets-hygiene
```

## Related

- [`security-review`](../security-review/POWERUP.md) — Review a change for real security boundaries, exploit paths, and missing controls.
- [`threat-model`](../threat-model/POWERUP.md) — Model a feature or system with assets, actors, trust boundaries, threats, and concrete mitigations.
- [`dependency-audit`](../dependency-audit/POWERUP.md) — Assess third-party dependencies for known vulnerabilities, maintenance risk, and supply-chain exposure.
