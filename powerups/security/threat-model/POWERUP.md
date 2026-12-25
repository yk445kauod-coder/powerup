---
name: threat-model
description: Model a feature or system with assets, actors, trust boundaries, threats, and concrete mitigations.
  Use when a design adds a new trust boundary or data flow; a team needs to prioritize security work before
  implementation; a compliance or incident review needs a threat lens.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: security
  tags: security, threat-model, architecture
---
# threat-model

Model a feature or system with assets, actors, trust boundaries, threats, and concrete mitigations.

## When to use

- A design adds a new trust boundary or data flow
- A team needs to prioritize security work before implementation
- A compliance or incident review needs a threat lens

## Workflow

1. Identify assets, actors, entry points, data stores, and trust boundaries.
2. Enumerate threats by category such as spoofing, tampering, disclosure, denial, and elevation.
3. Score likelihood and impact with explicit assumptions; avoid false precision.
4. Pair each important threat with a preventive, detective, or recovery control and an owner.

## Quality bar

- The model shows what crosses each boundary and what protects it.
- Top threats have testable controls, not vague intentions.
- Accepted risks have a named owner and review date.

## Output

A boundary diagram or table plus ranked threats and mitigations.

## Safety

Do not include sensitive architecture details in public artifacts. Do not claim compliance without evidence.

## Use it

```sh
powerup show threat-model
powerup export skill threat-model --output ./skills/threat-model
```

## References

- `references/stride.md` — STRIDE questions for each boundary.

## Related

- [`security-review`](../security-review/POWERUP.md) — Review a change for real security boundaries, exploit paths, and missing controls.
- [`secrets-hygiene`](../secrets-hygiene/POWERUP.md) — Find secret handling risks and replace them with scoped, rotated, auditable access.
- [`dependency-audit`](../dependency-audit/POWERUP.md) — Assess third-party dependencies for known vulnerabilities, maintenance risk, and supply-chain exposure.
