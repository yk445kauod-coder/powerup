---
name: dockerfile-review
description: Review a container image for correctness, size, security, and reproducible builds. Use when
  a Dockerfile is new or changing; an image is slow, huge, or runs as root; a build depends on mutable
  tags or network downloads.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: devops
  tags: docker, containers, security
---
# dockerfile-review

Review a container image for correctness, size, security, and reproducible builds.

## When to use

- A dockerfile is new or changing
- An image is slow, huge, or runs as root
- A build depends on mutable tags or network downloads

## Workflow

1. Pin base images and package versions; prefer a small trusted runtime.
2. Use multi-stage builds, cache-friendly layer order, and a non-root user.
3. Exclude secrets and build junk with a .dockerignore; set health and resource expectations.
4. Check entrypoint behavior, signals, writable paths, and reproducibility.

## Quality bar

- The final image runs as non-root with no secrets or compilers.
- Dependencies are pinned and the build is repeatable.
- The image has a health check or documented liveness expectation.

## Output

A reviewed Dockerfile with prioritized fixes and an example final stage.

## Safety

Do not publish or push images without explicit authorization.

## Use it

```sh
powerup show dockerfile-review
powerup export skill dockerfile-review --output ./skills/dockerfile-review
```

## Related

- [`ci-debugging`](../ci-debugging/POWERUP.md) — Diagnose a failing CI job from logs and environment differences, then produce a reproducible fix.
- [`kubernetes-review`](../kubernetes-review/POWERUP.md) — Review Kubernetes manifests for safe rollout, resource limits, probes, security, and operability.
- [`incident-response`](../incident-response/POWERUP.md) — Run a calm incident response that restores service first and preserves evidence for learning.
