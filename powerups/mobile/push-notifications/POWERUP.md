---
name: push-notifications
description: Design notifications that are timely, relevant, permission-respectful, and easy to control.
  Use when an app wants to improve retention with notifications; users disable notifications or report
  spam; you need to design triggers and frequency caps.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: mobile
  tags: mobile, notifications, growth
---
# push-notifications

Design notifications that are timely, relevant, permission-respectful, and easy to control.

## When to use

- An app wants to improve retention with notifications
- Users disable notifications or report spam
- You need to design triggers and frequency caps

## Workflow

1. Define the user value and the event that makes a notification timely.
2. Ask for permission in context; explain the benefit before the OS prompt.
3. Set frequency caps, quiet hours, and preference controls.
4. Measure delivery, action, opt-out, and complaint rates; stop harmful campaigns.

## Quality bar

- Each notification has a user-relevant trigger.
- The user can control type and frequency.
- Sensitive content is not shown on a lock screen by default.

## Output

A notification matrix with triggers, copy, limits, and metrics.

## Safety

Do not use dark patterns, fake urgency, or sensitive health/financial data on lock screens.

## Use it

```sh
powerup show push-notifications
powerup export skill push-notifications --output ./skills/push-notifications
```

## Related

- [`mobile-review`](../mobile-review/POWERUP.md) — Review a mobile flow for touch, layout, performance, offline behavior, and platform expectations.
- [`app-store-listing`](../app-store-listing/POWERUP.md) — Write a store listing that is accurate, searchable, and honest about what the app does.
- [`offline-first`](../offline-first/POWERUP.md) — Design a mobile experience that remains useful when the network is slow or absent.
