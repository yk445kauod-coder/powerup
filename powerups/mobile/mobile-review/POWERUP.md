---
name: mobile-review
description: Review a mobile flow for touch, layout, performance, offline behavior, and platform expectations.
  Use when a mobile screen or app is ready for review; users report taps, keyboard, or safe-area problems;
  you need to check low-end device behavior.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: mobile
  tags: mobile, ux, quality
---
# mobile-review

Review a mobile flow for touch, layout, performance, offline behavior, and platform expectations.

## When to use

- A mobile screen or app is ready for review
- Users report taps, keyboard, or safe-area problems
- You need to check low-end device behavior

## Workflow

1. Test on a small screen, a large phone, and with the keyboard open.
2. Check touch targets, safe areas, scrolling, gestures, and back behavior.
3. Measure startup, list scrolling, image loading, and battery-heavy work.
4. Review offline, permission denial, and poor-network states.

## Quality bar

- Primary actions are reachable with one hand and a thumb.
- The app remains usable on a slow network and in dark mode.
- Permissions are requested in context with a fallback.

## Output

A mobile review with device evidence and prioritized fixes.

## Safety

Do not test with real customer accounts or irreversible purchases.

## Use it

```sh
powerup show mobile-review
powerup export skill mobile-review --output ./skills/mobile-review
```

## Related

- [`app-store-listing`](../app-store-listing/POWERUP.md) — Write a store listing that is accurate, searchable, and honest about what the app does.
- [`push-notifications`](../push-notifications/POWERUP.md) — Design notifications that are timely, relevant, permission-respectful, and easy to control.
- [`offline-first`](../offline-first/POWERUP.md) — Design a mobile experience that remains useful when the network is slow or absent.
