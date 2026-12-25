# Collections

These YAML files group powerups for a role or workflow. They are curated context,
not an installation lock: read the list, inspect each powerup, and install what fits.

```sh
# Example: read the ship-it collection and install each entry
for name in code-review debugging testing-strategy ci-debugging security-review release-notes postmortem incident-response; do
  powerup install "powerups/$(find powerups -type d -name "$name" | head -1 | cut -d/ -f2-)" || true
done
```

A collection has `name`, `title`, `description`, and a `powerups` array. The repository
catalog test checks that every referenced name exists.
