---
name: offline-first
description: Design a mobile experience that remains useful when the network is slow or absent. Use when
  users work in transit, in the field, or on unreliable networks; the app loses work on refresh or failed
  requests; you need sync and conflict behavior.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: mobile
  tags: mobile, offline, data
---
# offline-first

Design a mobile experience that remains useful when the network is slow or absent.

## When to use

- Users work in transit, in the field, or on unreliable networks
- The app loses work on refresh or failed requests
- You need sync and conflict behavior

## Workflow

1. Identify the essential read and write paths that must work offline.
2. Design local storage, optimistic updates, retries, and background sync.
3. Define conflict resolution and a user-visible sync state.
4. Test with network loss, duplicate requests, and app restarts.

## Quality bar

- No committed user action is lost silently.
- Pending, synced, and failed states are visible.
- Conflicts have a deterministic, explainable resolution.

## Output

An offline architecture, state model, and test matrix.

## Safety

Protect local data with encryption where appropriate and respect data retention rules.

## Use it

```sh
powerup show offline-first
powerup export skill offline-first --output ./skills/offline-first
```

## Related

- [`mobile-review`](../mobile-review/POWERUP.md) — Review a mobile flow for touch, layout, performance, offline behavior, and platform expectations.
- [`app-store-listing`](../app-store-listing/POWERUP.md) — Write a store listing that is accurate, searchable, and honest about what the app does.
- [`push-notifications`](../push-notifications/POWERUP.md) — Design notifications that are timely, relevant, permission-respectful, and easy to control.
