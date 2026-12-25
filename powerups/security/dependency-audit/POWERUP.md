---
name: dependency-audit
description: Assess third-party dependencies for known vulnerabilities, maintenance risk, and supply-chain
  exposure. Use when a lockfile changes or a package is added; a scanner reports critical advisories;
  you need to decide whether a dependency is safe to adopt.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: security
  tags: security, dependencies, supply-chain
---
# dependency-audit

Assess third-party dependencies for known vulnerabilities, maintenance risk, and supply-chain exposure.

## When to use

- A lockfile changes or a package is added
- A scanner reports critical advisories
- You need to decide whether a dependency is safe to adopt

## Workflow

1. Inventory direct and transitive dependencies, versions, licenses, and maintainers.
2. Run the ecosystem audit tool and verify whether each advisory affects reachable code.
3. Check pinning, signatures, install scripts, registry sources, and update policy.
4. Prioritize fixes by exploitability and blast radius; define an update and rollback path.

## Quality bar

- Findings distinguish vulnerable, reachable, and merely outdated.
- Every fix names the version or replacement and a test plan.
- Unknown or unmaintained packages are called out explicitly.

## Output

A dependency report with evidence, severity, and concrete upgrade actions.

## Safety

Do not run untrusted install scripts on a developer host or production network.

## Use it

```sh
powerup show dependency-audit
powerup export skill dependency-audit --output ./skills/dependency-audit
```

## Related

- [`security-review`](../security-review/POWERUP.md) — Review a change for real security boundaries, exploit paths, and missing controls.
- [`threat-model`](../threat-model/POWERUP.md) — Model a feature or system with assets, actors, trust boundaries, threats, and concrete mitigations.
- [`secrets-hygiene`](../secrets-hygiene/POWERUP.md) — Find secret handling risks and replace them with scoped, rotated, auditable access.
