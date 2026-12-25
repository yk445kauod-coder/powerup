---
name: app-store-listing
description: Write a store listing that is accurate, searchable, and honest about what the app does. Use
  when an app is launching or changing positioning; conversion is low or reviews mention confusion; you
  need screenshots, copy, and keyword options.
license: MIT
compatibility: Works with any Agent Skills compatible client. No network access is required by the instructions.
metadata:
  version: 0.1.0
  author: Powerup Library
  category: mobile
  tags: mobile, marketing, app-store
---
# app-store-listing

Write a store listing that is accurate, searchable, and honest about what the app does.

## When to use

- An app is launching or changing positioning
- Conversion is low or reviews mention confusion
- You need screenshots, copy, and keyword options

## Workflow

1. Research the category, buyer language, and competitor claims.
2. Write a clear title, subtitle, and first three lines of description.
3. Show real screenshots that match the current build.
4. Check policy, privacy disclosures, and claims before submission.

## Quality bar

- The listing explains the core value in the first scan.
- Screenshots and copy match the actual product.
- Privacy and pricing disclosures are complete.

## Output

A listing draft with title options, screenshots, keywords, and disclosure checklist.

## Safety

Do not use misleading screenshots, fake reviews, or unapproved health/financial claims.

## Use it

```sh
powerup show app-store-listing
powerup export skill app-store-listing --output ./skills/app-store-listing
```

## Related

- [`mobile-review`](../mobile-review/POWERUP.md) — Review a mobile flow for touch, layout, performance, offline behavior, and platform expectations.
- [`push-notifications`](../push-notifications/POWERUP.md) — Design notifications that are timely, relevant, permission-respectful, and easy to control.
- [`offline-first`](../offline-first/POWERUP.md) — Design a mobile experience that remains useful when the network is slow or absent.
