---
name: ci-debugging
description: Diagnose a failing CI job from logs and environment differences, then produce a reproducible
  fix. Use when a pipeline fails locally green or on only one runner; a flaky test blocks every merge;
  a build works on one platform but not another.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: devops
  tags: ci, devops, debugging
---
# ci-debugging

Diagnose a failing CI job from logs and environment differences, then produce a reproducible fix.

## When to use

- A pipeline fails locally green or on only one runner
- A flaky test blocks every merge
- A build works on one platform but not another

## Workflow

1. Capture the exact job, command, image, lockfile, and environment that failed.
2. Compare local and CI inputs: OS, architecture, env vars, cache, permissions, and tool versions.
3. Reproduce with the closest possible container or runner; reduce to one failing step.
4. Fix the cause, then add a check that fails before and passes after.

## Quality bar

- The failing step is reproduced outside the full pipeline.
- The fix does not depend on a stale cache or hidden secret.
- Runtime and flake behavior are documented.

## Output

A diagnosis, minimal reproduction, fix, and CI validation evidence.

## Safety

Do not print CI secrets. Do not rerun indefinitely; cap retries and explain the flake.

## Use it

```sh
powerup show ci-debugging
powerup export skill ci-debugging --output ./skills/ci-debugging
```

## Related

- [`dockerfile-review`](../dockerfile-review/POWERUP.md) — Review a container image for correctness, size, security, and reproducible builds.
- [`kubernetes-review`](../kubernetes-review/POWERUP.md) — Review Kubernetes manifests for safe rollout, resource limits, probes, security, and operability.
- [`incident-response`](../incident-response/POWERUP.md) — Run a calm incident response that restores service first and preserves evidence for learning.
